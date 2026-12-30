use std::{env, fs, path::Path};
// Whitelist the frontend and public catalog snapshot. Never bundle .env or writable caches.
fn bundle(dir: &Path, entries: &mut Vec<String>) {
    for file in fs::read_dir(dir).unwrap() {
        let file = file.unwrap();
        let path = file.path();
        if file.file_type().unwrap().is_dir() {
            bundle(&path, entries);
            continue;
        }
        if !file.file_type().unwrap().is_file() {
            continue;
        }
        let key = path.to_str().unwrap().replace('\\', "/");
        if ![".js", ".css", ".woff2", ".svg", ".png", ".json.gz", ".txt"]
            .iter()
            .any(|suffix| key.ends_with(suffix))
        {
            continue;
        }
        entries.push(format!(
            "{key:?} => Some(include_bytes!({:?})),",
            path.canonicalize().unwrap()
        ));
    }
}

fn main() {
    let mut entries = Vec::new();
    for dir in ["assets", "js", "data/zh-CN"] {
        println!("cargo:rerun-if-changed={dir}");
        bundle(Path::new(dir), &mut entries);
    }
    entries.sort();
    let code = format!(
        "fn bundled(name:&str)->Option<&'static [u8]>{{ match name {{ {} _=>None }} }}",
        entries.join("\n")
    );
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("bundle.rs"),
        code,
    )
    .unwrap();
}
