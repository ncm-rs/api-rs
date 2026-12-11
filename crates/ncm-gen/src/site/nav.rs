//! Discovery and navigation for the hand-written docs tree.
//!
//! Every `.md` under `docs/` is published. `docs/api/` is excluded by contract
//! because the generator renders it structurally under `/api/`.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use super::config::Config;
use super::markdown;

pub struct DocPage {
    /// Repository-relative source path, e.g. `docs/styleguide.md`.
    pub source: String,
    /// Site-relative URL, e.g. `/docs/styleguide/`.
    pub url: String,
    pub title: String,
    pub summary: String,
}

pub struct Docs {
    pub pages: Vec<DocPage>,
    /// `docs/...` source path to site URL.
    pub by_source: HashMap<String, String>,
}

#[derive(Clone)]
pub struct NavItem {
    pub title: String,
    pub href: String,
    pub depth: u8,
    pub group: bool,
    pub active: bool,
}

pub fn scan(root: &Path, config: &Config) -> Result<Docs, String> {
    let docs_dir = root.join("docs");
    let mut files = Vec::new();
    walk(&docs_dir, "", &mut files)?;
    files.sort();

    let mut pages: Vec<DocPage> = Vec::new();
    let mut seen_urls: HashMap<String, String> = HashMap::new();

    for relative in files {
        if is_excluded(&relative, &config.docs.exclude) {
            continue;
        }
        if relative == "index.md" {
            return Err(
                "docs/index.md is not supported: README.md is the docs index (`/docs/`)".into(),
            );
        }
        let source = format!("docs/{relative}");
        let text = std::fs::read_to_string(root.join(&source))
            .map_err(|error| format!("read {source}: {error}"))?;
        let over = config.page_override(&source);
        let title = over
            .and_then(|over| over.title.clone())
            .or_else(|| markdown::first_h1(&text))
            .unwrap_or_else(|| {
                let stem = Path::new(&relative)
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| relative.clone());
                eprintln!("ncm-gen: warning: {source} has no H1; using {stem:?}");
                stem
            });
        let url = doc_url(&relative)?;
        if let Some(previous) = seen_urls.insert(url.clone(), source.clone()) {
            return Err(format!("{source} and {previous} both map to {url}"));
        }
        pages.push(DocPage {
            source,
            url,
            title,
            summary: markdown::summary(&text),
        });
    }

    pages.sort_by(|left, right| {
        let order = |page: &DocPage| {
            config
                .page_override(&page.source)
                .and_then(|over| over.order)
                .unwrap_or(1000)
        };
        order(left)
            .cmp(&order(right))
            .then(left.url.cmp(&right.url))
    });

    let by_source = pages
        .iter()
        .map(|page| (page.source.clone(), page.url.clone()))
        .collect();

    Ok(Docs { pages, by_source })
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<String>) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("read {}: {error}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("read {}: {error}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            if prefix.is_empty() && name == "api" {
                continue;
            }
            walk(&path, &format!("{prefix}{name}/"), files)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            files.push(format!("{prefix}{name}"));
        }
    }
    Ok(())
}

fn is_excluded(relative: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| {
        let pattern = pattern
            .trim()
            .trim_start_matches("./")
            .trim_end_matches('/');
        if pattern.is_empty() {
            return false;
        }
        if let Some(prefix) = pattern.strip_suffix("/**") {
            relative == prefix || relative.starts_with(&format!("{prefix}/"))
        } else {
            relative == pattern || relative.starts_with(&format!("{pattern}/"))
        }
    })
}

fn doc_url(relative: &str) -> Result<String, String> {
    let mut slug = relative.trim_end_matches(".md").to_ascii_lowercase();
    if slug.ends_with("/index") {
        slug.truncate(slug.len() - "/index".len());
    } else if slug == "index" {
        slug.clear();
    }
    if slug.is_empty() {
        Ok("/docs/".into())
    } else {
        Ok(format!("/docs/{slug}/"))
    }
}

/// Join a site path to the deployment prefix without producing `//`.
pub fn join(base: &str, path: &str) -> String {
    if path.starts_with('/') {
        format!("{}{}", base.trim_end_matches('/'), path)
    } else {
        format!("{base}{path}")
    }
}

pub fn nav(
    pages: &[DocPage],
    group_titles: &BTreeMap<String, String>,
    base: &str,
    current: &str,
) -> Vec<NavItem> {
    let overview = format!("{base}docs/");
    let mut items = vec![NavItem {
        title: "总览".into(),
        href: overview.clone(),
        depth: 0,
        group: false,
        active: overview == current,
    }];

    let mut groups: BTreeMap<String, Vec<&DocPage>> = BTreeMap::new();
    for page in pages {
        let group = page
            .source
            .strip_prefix("docs/")
            .and_then(|rest| rest.split_once('/'))
            .map(|(dir, _)| dir.to_owned())
            .unwrap_or_default();
        groups.entry(group).or_default().push(page);
    }

    let mut ordered: Vec<(String, Vec<&DocPage>)> = groups.into_iter().collect();
    ordered.sort_by(|(left_name, _), (right_name, _)| {
        left_name
            .is_empty()
            .cmp(&right_name.is_empty())
            .reverse()
            .then(left_name.cmp(right_name))
    });

    for (name, group_pages) in ordered {
        let depth = if name.is_empty() { 0 } else { 1 };
        if !name.is_empty() {
            items.push(NavItem {
                title: group_titles
                    .get(&name)
                    .cloned()
                    .unwrap_or_else(|| name.clone()),
                href: String::new(),
                depth: 0,
                group: true,
                active: false,
            });
        }
        for page in group_pages {
            let href = join(base, &page.url);
            items.push(NavItem {
                title: page.title.clone(),
                href: href.clone(),
                depth,
                group: false,
                active: href == current,
            });
        }
    }
    items
}

/// Copy non-Markdown assets under `docs/` preserving their relative path.
pub fn assets(root: &Path, config: &Config) -> Result<Vec<String>, String> {
    let docs_dir = root.join("docs");
    let mut assets = Vec::new();
    collect_assets(&docs_dir, "", &config.docs.exclude, &mut assets)?;
    assets.sort();
    Ok(assets)
}

fn collect_assets(
    dir: &Path,
    prefix: &str,
    exclude: &[String],
    assets: &mut Vec<String>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("read {}: {error}", dir.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("read {}: {error}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let relative = format!("{prefix}{name}");
        if path.is_dir() {
            if prefix.is_empty() && name == "api" {
                continue;
            }
            collect_assets(&path, &format!("{relative}/"), exclude, assets)?;
        } else if path.extension().is_none_or(|ext| ext != "md") && !is_excluded(&relative, exclude)
        {
            assets.push(relative);
        }
    }
    Ok(())
}

/// Mirror a repository-relative path below `out`.
pub fn write_path(out: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = out.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("mkdir {}: {error}", parent.display()))?;
    }
    Ok(path)
}
