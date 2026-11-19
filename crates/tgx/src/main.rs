// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appearance;
mod core;
mod model;
mod phone;
mod updater;

use std::collections::HashMap;
use std::path::PathBuf;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use tokio::sync::mpsc;

use crate::appearance::{ACCENTS, Mode, PRESETS, Settings};
use crate::core::{Cmd, Config, UiMsg};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let chats = Rc::new(VecModel::<ChatRow>::default());
    let messages = Rc::new(VecModel::<Msg>::default());
    app.set_chats(ModelRc::from(chats.clone()));
    app.set_messages(ModelRc::from(messages.clone()));

    app.set_version(env!("CARGO_PKG_VERSION").into());

    let (tx, rx) = mpsc::unbounded_channel::<Cmd>();
    let mut settings_file = None;
    match config() {
        Ok(cfg) => {
            settings_file = Some(appearance::settings_path(&cfg.data_dir));
            start_core(&app, cfg, rx);
        }
        Err(e) => {
            app.set_fatal_error(e.into());
            app.set_screen("fatal".into());
        }
    }
    let auto_update = wire_appearance(&app, settings_file);

    {
        let tx = tx.clone();
        app.on_submit_login(move |step, value| {
            let value = if step == "phone" {
                format!("+{}", phone::digits(&value))
            } else {
                value.into()
            };
            let _ = tx.send(Cmd::Login {
                step: step.into(),
                value,
            });
        });
    }
    {
        let tx = tx.clone();
        app.global::<Phone>().on_resend_code(move || {
            let _ = tx.send(Cmd::ResendCode);
        });
    }
    // Going back from the code screen is local: TDLib accepts a new phone
    // number while it waits for the code.
    let weak = app.as_weak();
    app.on_change_number(move || {
        if let Some(app) = weak.upgrade() {
            app.set_login_error(SharedString::new());
            app.set_screen("phone".into());
        }
    });
    wire_phone(&app);
    {
        let tx = tx.clone();
        app.on_open_chat(move |key| {
            if let Ok(id) = key.parse() {
                let _ = tx.send(Cmd::OpenChat(id));
            }
        });
    }
    {
        let tx = tx.clone();
        app.on_send(move |text| {
            let _ = tx.send(Cmd::Send(text.into()));
        });
    }

    {
        let tx = tx.clone();
        app.on_log_out(move || {
            let _ = tx.send(Cmd::LogOut);
        });
    }
    {
        let weak = app.as_weak();
        app.on_search_chats(move |q| {
            if let Some(app) = weak.upgrade() {
                show_chats(&app, &q);
            }
        });
    }
    // Only the project page is opened; the UI never passes other links here.
    app.on_open_url(|url| {
        if url.starts_with("https://github.com/denfry/tgx") {
            let _ = std::process::Command::new("explorer").arg(url.as_str()).spawn();
        }
    });

    app.on_restart_for_update(|| {
        if let Err(e) = updater::restart() {
            eprintln!("restart after update: {e}");
            return;
        }
        let _ = slint::quit_event_loop();
    });
    start_updater(&app, auto_update);

    app.run()?;

    // Let TDLib close its database cleanly before the process exits.
    let (done_tx, done_rx) = tokio::sync::oneshot::channel();
    if tx.send(Cmd::Quit(done_tx)).is_ok() {
        let _ = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_time().build();
            if let Ok(rt) = rt {
                rt.block_on(async {
                    let _ = tokio::time::timeout(Duration::from_secs(4), done_rx).await;
                });
            }
        })
        .join();
    }
    Ok(())
}

fn config() -> Result<Config, String> {
    let api_id = option_env!("TGX_API_ID")
        .map(str::to_string)
        .or_else(|| std::env::var("TGX_API_ID").ok())
        .ok_or("В этой сборке нет api_id. Задайте TGX_API_ID и TGX_API_HASH (my.telegram.org).")?
        .trim()
        .parse::<i32>()
        .map_err(|_| "TGX_API_ID должен быть числом.")?;
    let api_hash = option_env!("TGX_API_HASH")
        .map(str::to_string)
        .or_else(|| std::env::var("TGX_API_HASH").ok())
        .ok_or("В этой сборке нет api_hash. Задайте TGX_API_HASH.")?;
    // TGX_DATA_DIR keeps development and test sessions apart from the real one.
    let data_dir = match std::env::var_os("TGX_DATA_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => {
            let base = std::env::var_os("LOCALAPPDATA").ok_or("Не задана переменная LOCALAPPDATA.")?;
            PathBuf::from(base).join("tgx").join("td")
        }
    };
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| format!("Не удалось создать {}: {e}", data_dir.display()))?;
    Ok(Config {
        api_id,
        api_hash,
        data_dir,
    })
}

fn start_core(app: &AppWindow, cfg: Config, rx: mpsc::UnboundedReceiver<Cmd>) {
    let weak = app.as_weak();
    let sink: core::UiSink = Arc::new(move |msg: UiMsg| {
        let _ = weak.upgrade_in_event_loop(move |app| apply(&app, msg));
    });
    std::thread::Builder::new()
        .name("tgx-core".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime");
            rt.block_on(core::run(cfg, rx, sink));
        })
        .expect("spawn core thread");
}

const UPDATE_FIRST_CHECK: Duration = Duration::from_secs(20);
const UPDATE_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// Checks GitHub Releases in the background and installs a newer signed
/// release; the user restarts from the status bar. Release builds only;
/// `TGX_NO_UPDATE=1` turns it off.
fn start_updater(app: &AppWindow, enabled: Arc<AtomicBool>) {
    if cfg!(debug_assertions) || std::env::var_os("TGX_NO_UPDATE").is_some() {
        return;
    }
    if let Ok(dir) = updater::install_dir() {
        updater::cleanup_old(&dir);
    }
    let weak = app.as_weak();
    let note = move |text: String| {
        let _ = weak.upgrade_in_event_loop(move |app| app.set_update_note(text.into()));
    };
    let _ = std::thread::Builder::new()
        .name("tgx-updater".into())
        .spawn(move || {
            std::thread::sleep(UPDATE_FIRST_CHECK);
            loop {
                // Turning updates off in Settings takes effect at the next check.
                if !enabled.load(Ordering::Relaxed) {
                    std::thread::sleep(UPDATE_EVERY);
                    continue;
                }
                match updater::check() {
                    Ok(Some(a)) => {
                        note(format!("загрузка обновления {}…", a.version));
                        match updater::install(&a) {
                            Ok(()) => {
                                note(format!("обновление {} готово · перезапустить", a.version));
                                return;
                            }
                            Err(e) => {
                                eprintln!("update {}: {e}", a.version);
                                note(String::new());
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(e) => eprintln!("update check: {e}"),
                }
                std::thread::sleep(UPDATE_EVERY);
            }
        });
}

/// Phone entry: Rust owns code matching and number formatting (phone.rs);
/// the Slint fields only display what is set here.
fn wire_phone(app: &AppWindow) {
    #[derive(Default)]
    struct State {
        /// Formatted number as last set, to tell a deleted separator apart.
        number: String,
        /// Country picked from the list, kept while its code stays typed in
        /// (US vs Canada share +1).
        picked: Option<&'static phone::Country>,
    }
    let state = Rc::new(std::cell::RefCell::new(State::default()));
    let p = app.global::<Phone>();

    // Flags are decoded once and shared; the list is rebuilt on every search.
    let flags: Rc<std::cell::RefCell<HashMap<&'static str, slint::Image>>> = Rc::default();
    let flag = move |iso: &'static str| -> slint::Image {
        flags
            .borrow_mut()
            .entry(iso)
            .or_insert_with(|| {
                phone::flag_svg(iso)
                    .and_then(|svg| slint::Image::load_from_svg_data(svg).ok())
                    .unwrap_or_default()
            })
            .clone()
    };

    let countries = Rc::new(VecModel::<CountryRow>::default());
    p.set_countries(ModelRc::from(countries.clone()));
    p.set_flag(flag("RU"));
    let list_flag = flag.clone();
    p.on_search(move |q| {
        let rows: Vec<CountryRow> = phone::search(&q)
            .into_iter()
            .map(|c| CountryRow {
                iso: c.iso.into(),
                name: c.name.into(),
                code: c.code.into(),
                flag: list_flag(c.iso),
            })
            .collect();
        countries.set_vec(rows);
    });
    p.invoke_search(SharedString::new());

    // Sets the code and national digits, then refreshes country and format.
    let update = {
        let weak = app.as_weak();
        let state = state.clone();
        move |code: &str, national: &str, focus: bool| {
            let Some(app) = weak.upgrade() else { return };
            let p = app.global::<Phone>();
            let mut st = state.borrow_mut();
            if st.picked.is_some_and(|c| c.code != code) {
                st.picked = None;
            }
            let country = match st.picked {
                Some(c) if code != "7" => Some(c),
                _ => phone::country_for(code, national),
            };
            let pattern = country.map_or("", |c| c.pattern);
            let number = phone::format_national(pattern, national);
            p.set_code(code.into());
            p.set_number(number.as_str().into());
            p.set_country(country.map_or("", |c| c.name).into());
            if let Some(c) = country {
                p.set_flag(flag(c.iso));
            }
            p.set_placeholder(phone::placeholder(pattern).into());
            st.number = number;
            if focus {
                p.set_focus_number(p.get_focus_number() + 1);
            }
        }
    };

    {
        let update = update.clone();
        let state = state.clone();
        p.on_code_edited(move |text| {
            let split = phone::split_code(&text);
            let national = format!("{}{}", split.rest, phone::digits(&state.borrow().number));
            update(&split.code, &national, split.complete);
        });
    }
    {
        let update = update.clone();
        let state = state.clone();
        let weak = app.as_weak();
        p.on_number_edited(move |text| {
            // A full international number pasted into the number field.
            if text.trim_start().starts_with('+') {
                let split = phone::split_code(&text);
                update(&split.code, &split.rest, false);
                return;
            }
            let Some(app) = weak.upgrade() else { return };
            let code = app.global::<Phone>().get_code();
            let national = phone::edited_national(&state.borrow().number, &text);
            update(&code, &national, false);
        });
    }
    {
        let state = state.clone();
        p.on_pick(move |iso| {
            let Some(c) = phone::by_iso(&iso) else { return };
            state.borrow_mut().picked = Some(c);
            let national = phone::digits(&state.borrow().number);
            update(c.code, &national, true);
        });
    }
}

thread_local! {
    /// Every chat row from the core; the visible list is this, filtered by the
    /// search field.
    static ALL_CHATS: RefCell<Vec<ChatRow>> = const { RefCell::new(Vec::new()) };
}

fn show_chats(app: &AppWindow, query: &str) {
    let q = query.trim().to_lowercase();
    let rows: Vec<ChatRow> = ALL_CHATS.with_borrow(|all| {
        all.iter()
            .filter(|c| q.is_empty() || c.title.to_lowercase().contains(&q))
            .cloned()
            .collect()
    });
    set_rows(&app.get_chats(), rows);
}

fn rgb(c: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xff00_0000 | c)
}

/// Appearance: loads settings.json, keeps the `Prefs` global in sync with it,
/// writes the resolved theme tokens, and saves on every change. Returns the
/// auto-update switch shared with the updater thread.
fn wire_appearance(app: &AppWindow, file: Option<PathBuf>) -> Arc<AtomicBool> {
    let settings = file.as_deref().map(Settings::load).unwrap_or_default();
    let auto_update = Arc::new(AtomicBool::new(settings.auto_update));
    let prefs = app.global::<Prefs>();

    let cards = |dark: bool| -> ModelRc<PresetCard> {
        let v: Vec<PresetCard> = PRESETS
            .iter()
            .filter(|p| p.dark == dark)
            .map(|p| PresetCard {
                key: p.key.into(),
                name: p.name.into(),
                wall: rgb(p.wall[1]),
                inb: rgb(p.in_bubble),
                outb: rgb(p.out_bubble),
                accent: rgb(p.accent),
            })
            .collect();
        ModelRc::new(VecModel::from(v))
    };
    prefs.set_light_presets(cards(false));
    prefs.set_dark_presets(cards(true));

    prefs.set_mode(settings.mode.index());
    prefs.set_light_preset(settings.light_preset.as_str().into());
    prefs.set_dark_preset(settings.dark_preset.as_str().into());
    prefs.set_accent(settings.accent as i32);
    prefs.set_radius(settings.radius as i32);
    prefs.set_font(settings.font as i32);
    prefs.set_tails(settings.tails);
    prefs.set_auto_update(settings.auto_update);

    let state = Rc::new(RefCell::new(settings));
    apply_theme(app, &state.borrow());

    {
        let weak = app.as_weak();
        let state = state.clone();
        let auto_update = auto_update.clone();
        prefs.on_changed(move || {
            let Some(app) = weak.upgrade() else { return };
            let p = app.global::<Prefs>();
            let next = Settings {
                mode: Mode::from_index(p.get_mode()),
                light_preset: p.get_light_preset().into(),
                dark_preset: p.get_dark_preset().into(),
                accent: p.get_accent().max(0) as usize,
                radius: p.get_radius().max(0) as u32,
                font: p.get_font().max(0) as u32,
                tails: p.get_tails(),
                auto_update: p.get_auto_update(),
            }
            .sanitized();
            auto_update.store(next.auto_update, Ordering::Relaxed);
            apply_theme(&app, &next);
            if let Some(path) = &file
                && let Err(e) = next.save(path)
            {
                eprintln!("save settings: {e}");
            }
            *state.borrow_mut() = next;
        });
    }
    {
        let weak = app.as_weak();
        app.on_system_theme_changed(move || {
            if let Some(app) = weak.upgrade() {
                apply_theme(&app, &state.borrow());
            }
        });
    }
    auto_update
}

/// Writes every theme token for the settings and the OS colour scheme.
fn apply_theme(app: &AppWindow, s: &Settings) {
    let t = app.global::<Theme>();
    let p = s.palette(t.get_system_dark());
    let accent = rgb(s.accent_for(p));
    t.set_dark(p.dark);
    t.set_win(rgb(p.win));
    t.set_pane(rgb(p.pane));
    t.set_chat(rgb(p.chat));
    t.set_wall_a(rgb(p.wall[0]));
    t.set_wall_b(rgb(p.wall[1]));
    t.set_wall_c(rgb(p.wall[2]));
    t.set_wall_angle(p.wall_angle);
    t.set_line(rgb(p.line));
    t.set_text(rgb(p.text));
    t.set_muted(rgb(p.muted));
    t.set_faint(rgb(p.faint));
    t.set_sel(rgb(p.sel));
    t.set_accent(accent);
    t.set_sel_on(p.sel_on.filter(|_| s.accent == 0).map_or(accent, rgb));
    t.set_in_bubble(rgb(p.in_bubble));
    t.set_out_bubble(rgb(p.out_bubble));
    t.set_in_meta(rgb(p.in_meta));
    t.set_out_meta(rgb(p.out_meta));
    t.set_chip_bg(slint::Color::from_argb_encoded(p.chip_bg));
    t.set_chip_ink(rgb(p.chip_ink));
    t.set_ok(rgb(p.ok));
    t.set_warn(rgb(p.warn));
    t.set_bad(rgb(p.bad));
    t.set_r_bubble(s.radius as f32);
    t.set_msg_font(s.font as f32);
    t.set_tails(s.tails);

    // Swatches for the current mode; the first one is the preset's own accent.
    let mut swatches = vec![rgb(p.accent)];
    swatches.extend(ACCENTS.iter().map(|&(l, d)| rgb(if p.dark { d } else { l })));
    app.global::<Prefs>().set_accents(ModelRc::new(VecModel::from(swatches)));
}

fn apply(app: &AppWindow, msg: UiMsg) {
    match msg {
        UiMsg::Screen {
            screen,
            error,
            busy,
            hint,
            resend,
        } => {
            app.set_screen(screen.into());
            app.set_login_error(error.into());
            app.set_login_busy(busy);
            app.set_password_hint(hint.into());
            app.global::<Phone>().set_resend(resend.into());
        }
        UiMsg::Fatal(e) => {
            app.set_fatal_error(e.into());
            app.set_screen("fatal".into());
        }
        UiMsg::Conn { state, level } => {
            app.set_conn_state(state.into());
            app.set_conn_level(level);
        }
        UiMsg::RouteNote(n) => app.set_route_note(n.into()),
        UiMsg::Chats(rows) => {
            let rows: Vec<ChatRow> = rows
                .into_iter()
                .map(|r| ChatRow {
                    key: r.key.into(),
                    title: r.title.into(),
                    prefix: r.prefix.into(),
                    preview: r.preview.into(),
                    time: r.time.into(),
                    unread: r.unread,
                    muted: r.muted,
                    pinned: r.pinned,
                    ini: r.ini.into(),
                    ava: r.ava,
                    saved: r.saved,
                })
                .collect();
            ALL_CHATS.set(rows);
            show_chats(app, &app.get_chat_query());
        }
        UiMsg::Me {
            name,
            phone,
            ini,
            ava,
        } => {
            app.set_me_name(name.into());
            app.set_me_phone(phone.into());
            app.set_me_ini(ini.into());
            app.set_me_ava(ava);
        }
        UiMsg::Restart => {
            if let Err(e) = updater::restart() {
                eprintln!("restart after log out: {e}");
            }
            let _ = slint::quit_event_loop();
        }
        UiMsg::OpenChat(h) => {
            app.set_chat_title(h.title.into());
            app.set_chat_subtitle(h.subtitle.into());
            app.set_chat_ini(h.ini.into());
            app.set_chat_ava(h.ava);
            app.set_chat_saved(h.saved);
            app.set_chat_group(h.group);
        }
        UiMsg::Messages { rows, jump } => {
            let rows: Vec<Msg> = rows
                .into_iter()
                .map(|r| Msg {
                    kind: r.kind,
                    out: r.out,
                    text: r.text.into(),
                    time: r.time.into(),
                    sender: SharedString::from(r.sender),
                    sender_ini: r.sender_ini.into(),
                    sender_ava: r.sender_ava,
                    first: r.first,
                    last: r.last,
                    state: r.state,
                })
                .collect();
            set_rows(&app.get_messages(), rows);
            if jump {
                app.set_scroll_token(app.get_scroll_token().wrapping_add(1));
            }
        }
    }
}

/// Replaces the rows of a `VecModel` in place, so Slint reuses item instances.
fn set_rows<T: Clone + 'static>(model: &ModelRc<T>, rows: Vec<T>) {
    if let Some(vm) = model.as_any().downcast_ref::<VecModel<T>>() {
        vm.set_vec(rows);
    }
}
