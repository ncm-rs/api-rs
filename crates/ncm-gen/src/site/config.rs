//! `site/site.toml`: presentation settings plus optional page overrides.
//!
//! Every Markdown file under `docs/` is published, so the overrides here only
//! change labels and ordering; they never decide whether a page exists.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub title: String,
    /// Deployment prefix, with leading and trailing slash, e.g. `/api-rs/`.
    pub base: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    pub repo: String,
    /// Site origin for absolute URLs in `sitemap.xml`, e.g. `https://ncm-rs.github.io`.
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub home: Home,
    #[serde(default)]
    pub rustdoc: Rustdoc,
    #[serde(default)]
    pub docs: Docs,
    #[serde(default)]
    pub group_titles: BTreeMap<String, String>,
    #[serde(default, rename = "page")]
    pub pages: Vec<PageOverride>,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Home {
    /// `template` renders `source` with the shared shell; `verbatim` copies the
    /// file to `index.html` unchanged.
    pub mode: String,
    pub source: String,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            mode: "template".into(),
            source: "site/home.html".into(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rustdoc {
    /// `local` copies the `cargo doc` tree; `external` links to docs.rs.
    pub source: String,
    /// `{crate}` is replaced with the hyphenated package name.
    pub url: String,
}

impl Default for Rustdoc {
    fn default() -> Self {
        Self {
            source: "local".into(),
            url: "https://docs.rs/{crate}/latest/".into(),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Docs {
    /// Paths relative to `docs/`, either exact (`internal/notes.md`) or a
    /// directory prefix (`internal`). `api/` is always excluded.
    pub exclude: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageOverride {
    pub source: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub order: Option<i64>,
}

fn default_lang() -> String {
    "zh-CN".into()
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        toml::from_str(&text).map_err(|error| format!("parse {}: {error}", path.display()))
    }

    pub fn rustdoc_external(&self) -> bool {
        self.rustdoc.source != "local"
    }

    pub fn page_override(&self, source: &str) -> Option<&PageOverride> {
        self.pages.iter().find(|page| page.source == source)
    }
}

pub fn normalize_base(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        "/".into()
    } else {
        format!("/{trimmed}/")
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_base;

    #[test]
    fn base_is_normalized() {
        assert_eq!(normalize_base("/api-rs"), "/api-rs/");
        assert_eq!(normalize_base("api-rs/"), "/api-rs/");
        assert_eq!(normalize_base("/"), "/");
        assert_eq!(normalize_base(""), "/");
    }
}
