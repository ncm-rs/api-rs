//! Static-site generation: `ncm-gen site`.
//!
//! Sources are the hand-written docs under `docs/` (excluding `docs/api/`, which
//! is rendered structurally under `/api/`) plus the spec itself. Output is a
//! plain directory, ready for GitHub Pages.

mod config;
mod markdown;
mod nav;
mod render;

use std::path::{Path, PathBuf};

use config::Config;

pub fn run(root: &Path, args: &[String]) -> Result<(), String> {
    let mut out = root.join("target/site");
    let mut config_path = root.join("site/site.toml");
    let mut rustdoc_dir = root.join("target/doc");
    let mut base_override: Option<String> = None;

    let mut index = 0;
    while index < args.len() {
        let value = |index: usize| -> Result<&str, String> {
            args.get(index + 1)
                .map(String::as_str)
                .ok_or_else(|| format!("{} needs a value", args[index]))
        };
        match args[index].as_str() {
            "--out" => {
                out = resolve(root, value(index)?);
                index += 2;
            }
            "--config" => {
                config_path = resolve(root, value(index)?);
                index += 2;
            }
            "--rustdoc-dir" => {
                rustdoc_dir = resolve(root, value(index)?);
                index += 2;
            }
            "--base" => {
                base_override = Some(value(index)?.to_owned());
                index += 2;
            }
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            other => return Err(format!("unknown argument {other:?}; try --help")),
        }
    }

    let config = Config::load(&config_path)?;
    let base = config::normalize_base(base_override.as_deref().unwrap_or(&config.base));
    let spec = crate::ir::load(root)?;
    spec.validate()?;
    let docs = nav::scan(root, &config)?;
    let build = render::Build::new(root, &config, &spec, &docs, &rustdoc_dir, out, base);
    let pages = build.run()?;
    println!("ncm-gen: site written ({pages} page(s))");
    Ok(())
}

fn resolve(root: &Path, value: &str) -> PathBuf {
    let path = PathBuf::from(value);
    if path.is_absolute() {
        path
    } else {
        root.join(path)
    }
}

fn print_help() {
    println!(
        "ncm-gen site [--out DIR] [--config FILE] [--rustdoc-dir DIR] [--base PREFIX]\n\
         \n\
         Generate the static documentation site.\n\
         \n\
         --out          output directory (default: target/site)\n\
         --config       site config (default: site/site.toml)\n\
         --rustdoc-dir  cargo doc output (default: target/doc)\n\
         --base         URL prefix override, e.g. /api-rs/"
    );
}
