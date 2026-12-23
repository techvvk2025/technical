//! Embeds the group update files `migrations_nhom/<group code>/NNNN_name.sql` into the server binary (Render runs the
//! binary without the source folder). Output: `$OUT_DIR/nhom_migrations.rs` = list of (group code, file name, text),
//! read by `src/server/databases/group_migrations.rs`. Names are checked there (and by its tests), not here.

use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=../../migrations_nhom");
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../migrations_nhom");
    let mut files = Vec::new();
    if let Ok(dirs) = fs::read_dir(&root) {
        for dir in dirs.flatten() {
            let path = dir.path();
            if !path.is_dir() {
                continue;
            }
            let code = dir.file_name().to_string_lossy().to_string();
            for f in fs::read_dir(&path).expect("đọc thư mục migrations_nhom").flatten() {
                let p = f.path();
                if p.extension().is_some_and(|e| e == "sql") {
                    files.push((code.clone(), f.file_name().to_string_lossy().to_string(), p));
                }
            }
        }
    }
    files.sort();
    let mut out = String::from("pub static FILES: &[(&str, &str, &str)] = &[\n");
    for (code, name, path) in files {
        out.push_str(&format!("    ({code:?}, {name:?}, include_str!({:?})),\n", path.to_string_lossy()));
    }
    out.push_str("];\n");
    let dest = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("nhom_migrations.rs");
    fs::write(dest, out).expect("ghi nhom_migrations.rs");
}
