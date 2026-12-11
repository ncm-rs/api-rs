//! `ncm-gen site-data`: one JSON snapshot for the Astro frontend.
//!
//! The snapshot is printed to stdout; the Astro integration consumes it and
//! turns it into content collection entries and virtual modules.

mod config;
mod data;
mod markdown;
mod nav;

use std::path::Path;

pub fn run_data(root: &Path, args: &[String]) -> Result<(), String> {
    data::run(root, args)
}
