use std::fmt::Write as _;
use std::path::Path;

fn main() {
    tdlib_rs::build::build(None);
    slint_build::compile("ui/app.slint").expect("compile ui/app.slint");
    embed_flags();
    // api_id/api_hash are baked in at build time when set (release CI); a dev
    // build falls back to the same variables at run time.
    println!("cargo:rerun-if-env-changed=TGX_API_ID");
    println!("cargo:rerun-if-env-changed=TGX_API_HASH");
}

/// Generates `flag_svg(iso)` over assets/flags/*.svg (flag-icons, MIT).
/// Windows fonts have no flag emoji, so the country list draws these.
fn embed_flags() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("flags");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("read assets/flags")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".svg"))
        .collect();
    names.sort();
    let mut out = String::from(
        "/// SVG of a country flag by upper-case ISO code.\npub fn flag_svg(iso: &str) -> Option<&'static [u8]> {\n    Some(match iso {\n",
    );
    for n in names {
        let iso = n.trim_end_matches(".svg").to_ascii_uppercase();
        let path = dir.join(&n);
        writeln!(out, "        {iso:?} => include_bytes!({:?}),", path.display().to_string()).unwrap();
    }
    out.push_str("        _ => return None,\n    })\n}\n");
    let dest = Path::new(&std::env::var("OUT_DIR").unwrap()).join("flags.rs");
    std::fs::write(dest, out).expect("write flags.rs");
}
