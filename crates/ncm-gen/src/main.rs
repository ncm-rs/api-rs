mod docs;
mod generate;
mod ir;
mod site;

use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("ncm-gen: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|error| format!("cannot locate workspace root: {error}"))?;

    if args.first().map(String::as_str) == Some("site-data") {
        return site::run_data(&root, &args[1..]);
    }

    let check = args.iter().any(|arg| arg == "--check");

    let spec = ir::load(&root)?;
    spec.validate()
        .map_err(|error| format!("spec validation failed: {error}"))?;

    let files = generate::generate(&root, &spec)?;

    let expected: std::collections::BTreeSet<std::path::PathBuf> =
        files.iter().map(|file| file.path.clone()).collect();

    let mut written = 0usize;
    let mut stale = Vec::new();
    for file in files {
        let relative = file.path.strip_prefix(&root).unwrap_or(&file.path);
        let existing = std::fs::read_to_string(&file.path).ok();
        let changed = existing.as_deref() != Some(file.content.as_str());
        if check {
            if changed {
                stale.push(relative.display().to_string());
            }
            continue;
        }
        if changed {
            if let Some(parent) = file.path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("mkdir {}: {error}", parent.display()))?;
            }
            std::fs::write(&file.path, &file.content)
                .map_err(|error| format!("write {}: {error}", file.path.display()))?;
            written += 1;
        }
    }

    if check {
        if stale.is_empty() {
            println!("ncm-gen: generated files are up to date");
            Ok(())
        } else {
            for path in &stale {
                eprintln!("stale: {path}");
            }
            Err(format!(
                "{} generated file(s) out of date; run `cargo run -p ncm-gen`",
                stale.len()
            ))
        }
    } else {
        let pruned = prune_generated(&root, &expected)?;
        println!(
            "ncm-gen: {} file(s) written, {} stale file(s) removed, {} api(s)",
            written,
            pruned,
            spec.api.len()
        );
        Ok(())
    }
}

/// Remove generated modules that no longer exist in the spec.
///
/// Only touches `crates/ncm-api/src/generated/*.rs`; the set of expected paths
/// comes from the generator, so this cannot delete hand-written files.
fn prune_generated(
    root: &std::path::Path,
    expected: &std::collections::BTreeSet<std::path::PathBuf>,
) -> Result<usize, String> {
    let dir = root.join("crates/ncm-api/src/generated");
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(format!("read {}: {error}", dir.display())),
    };

    let mut removed = 0usize;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("read {}: {error}", dir.display()))?
            .path();
        if path.extension().is_some_and(|ext| ext == "rs") && !expected.contains(&path) {
            std::fs::remove_file(&path)
                .map_err(|error| format!("remove {}: {error}", path.display()))?;
            removed += 1;
        }
    }
    Ok(removed)
}
