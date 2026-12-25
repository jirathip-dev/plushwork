use std::error::Error;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn named(dir: &Path) -> Result<Vec<(String, PathBuf)>, Box<dyn Error>> {
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if let Some(name) = path.file_stem().and_then(|name| name.to_str()) {
            found.push((name.to_owned(), path.clone()));
        }
    }
    found.sort();
    Ok(found)
}

fn patterns(out: &mut String, dir: &Path, kind: &str) -> Result<(), Box<dyn Error>> {
    let mut list = String::new();
    for (name, folder) in named(dir)? {
        let file = folder.join("pattern.rs");
        if file.exists() {
            println!("cargo::rerun-if-changed={}", file.display());
            let file = file.to_str().ok_or("the folder's name is not plain text")?;
            writeln!(out, "#[path = {file:?}]\nmod {kind}_{name};")?;
            writeln!(list, "    ({name:?}, {kind}_{name}::{}),", if kind == "toy" { "pattern" } else { "outfit" })?;
        }
    }
    let (list_name, made) = if kind == "toy" { ("TOYS", "Pattern") } else { ("OUTFITS", "Outfit") };
    writeln!(out, "pub const {list_name}: Shelf<{made}> = &[\n{list}];")?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let cast = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../cast").canonicalize()?;
    let mut out = String::new();
    patterns(&mut out, &cast.join("toys"), "toy")?;
    patterns(&mut out, &cast.join("outfits"), "outfit")?;
    writeln!(out, "pub const FABRICS: &[(&str, Fabric)] = &[")?;
    for (name, _) in named(&cast.join("fabrics"))? {
        writeln!(out, "    ({name:?}, Fabric::{}),", name.to_uppercase())?;
    }
    writeln!(out, "];")?;
    fs::write(PathBuf::from(env::var("OUT_DIR")?).join("stock.rs"), out)?;
    Ok(())
}
