//! Markdown rendering for the hand-written pages.
//!
//! Headings get stable ids so the right-hand table of contents and the body
//! agree, and relative links are rewritten to site URLs. A link that points
//! into `docs/api/` or at a missing page is an error rather than a 404 later.

use std::collections::HashMap;
use std::path::Path;

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, html};

#[derive(Clone)]
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub title: String,
}

pub struct Rendered {
    pub body: String,
    pub headings: Vec<Heading>,
    pub summary: String,
}

pub struct LinkCtx<'a> {
    pub base: &'a str,
    pub repo: &'a str,
    pub root: &'a Path,
    /// Repository-relative path of the page being rendered.
    pub source: &'a str,
    /// `docs/...` source path to site URL, e.g. `docs/styleguide.md` → `/docs/styleguide/`.
    pub pages: &'a HashMap<String, String>,
}

pub fn render(src: &str, links: &LinkCtx<'_>) -> Result<Rendered, String> {
    let (processed, _title, headings) = process_headings(src);
    let mut errors = Vec::new();
    let events = Parser::new_ext(&processed, options()).map(|event| match event {
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: rewritten(&dest_url, links, &mut errors),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Image {
            link_type,
            dest_url: rewritten(&dest_url, links, &mut errors),
            title,
            id,
        }),
        other => other,
    });
    let mut body = String::new();
    html::push_html(&mut body, events);
    if let Some(error) = errors.into_iter().next() {
        return Err(error);
    }
    Ok(Rendered {
        body,
        headings,
        summary: summary(src),
    })
}

/// Render a short fragment (API prose, parameter docs) as a block.
pub fn block_html(src: &str) -> String {
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(src, options()));
    out
}

/// Render a short fragment without the wrapping paragraph, for table cells.
pub fn inline_html(src: &str) -> String {
    let out = block_html(src);
    let trimmed = out.trim();
    let inner = trimmed
        .strip_prefix("<p>")
        .and_then(|rest| rest.strip_suffix("</p>"))
        .unwrap_or(trimmed)
        .to_owned();
    inner.replace("</p>\n<p>", " ")
}

/// First H1 of a Markdown file, used as the page title before rendering.
pub fn first_h1(src: &str) -> Option<String> {
    let mut fence = false;
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if let Some(text) = heading_text(line, 1) {
            return Some(text);
        }
    }
    None
}

/// First prose paragraph after the H1, truncated for index cards.
pub fn summary(src: &str) -> String {
    let mut fence = false;
    let mut comment = false;
    let mut seen_h1 = false;
    let mut paragraph = String::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if comment {
            if trimmed.contains("-->") {
                comment = false;
            }
            continue;
        }
        if trimmed.starts_with("<!--") {
            comment = !trimmed.contains("-->");
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if !seen_h1 {
            if trimmed.starts_with("# ") {
                seen_h1 = true;
            }
            continue;
        }
        if trimmed.is_empty() {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        if trimmed.starts_with('#')
            || trimmed.starts_with("<!--")
            || trimmed.starts_with('>')
            || trimmed.starts_with("* ")
            || trimmed.starts_with("- ")
            || trimmed.starts_with("|")
            || trimmed.starts_with("**Returns**")
            || trimmed.starts_with("---")
            || is_ordered_item(trimmed)
        {
            if !paragraph.is_empty() {
                break;
            }
            continue;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(trimmed);
    }
    truncate(&strip_inline(&paragraph), 160)
}

fn rewritten(dest: &str, links: &LinkCtx<'_>, errors: &mut Vec<String>) -> CowStr<'static> {
    match rewrite_dest(dest, links) {
        Ok(url) => CowStr::Boxed(url.into_boxed_str()),
        Err(error) => {
            errors.push(format!("{}: {error}", links.source));
            dest.to_owned().into()
        }
    }
}

fn rewrite_dest(dest: &str, links: &LinkCtx<'_>) -> Result<String, String> {
    let dest = dest.trim();
    if dest.is_empty()
        || dest.starts_with('#')
        || dest.starts_with('/')
        || dest.starts_with("//")
        || dest.starts_with("http://")
        || dest.starts_with("https://")
        || dest.starts_with("mailto:")
    {
        return Ok(dest.to_owned());
    }

    let split = dest.find(['#', '?']).unwrap_or(dest.len());
    let (path, suffix) = dest.split_at(split);
    if path.is_empty() {
        return Ok(dest.to_owned());
    }

    let target = resolve(dirname(links.source), path)
        .ok_or_else(|| format!("link escapes the repository: {dest}"))?;

    if target == "docs/api" || target.starts_with("docs/api/") {
        return Err(format!(
            "{dest}: docs/api is rendered under /api/; link to /api/ instead"
        ));
    }

    if let Some(url) = links.pages.get(&target) {
        return Ok(format!("{}{suffix}", join(links.base, url)));
    }

    if target == "README.md" {
        return Ok(format!("{}{suffix}", join(links.base, "/docs/")));
    }

    if is_markdown(path) {
        if target.starts_with("docs/") {
            return Err(format!(
                "{dest}: not a published docs page (missing or excluded)"
            ));
        }
        if links.root.join(&target).exists() {
            return Ok(format!("{}/blob/main/{target}{suffix}", links.repo));
        }
        return Err(format!("{dest}: file does not exist"));
    }

    if target.starts_with("docs/") {
        if links.root.join(&target).exists() {
            let rest = target.trim_start_matches("docs/");
            return Ok(format!(
                "{}{suffix}",
                join(links.base, &format!("/docs/{rest}"))
            ));
        }
        return Err(format!("{dest}: missing docs asset"));
    }

    if links.root.join(&target).exists() {
        return Ok(format!("{}/blob/main/{target}{suffix}", links.repo));
    }
    Err(format!("{dest}: file does not exist"))
}

fn join(base: &str, path: &str) -> String {
    if path.starts_with('/') {
        format!("{}{}", base.trim_end_matches('/'), path)
    } else {
        format!("{base}{path}")
    }
}

fn is_markdown(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".md")
}

fn dirname(path: &str) -> &str {
    match path.rfind('/') {
        Some(index) => &path[..index],
        None => "",
    }
}

fn resolve(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    for segment in rel.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

fn options() -> Options {
    let mut options = Options::empty();
    options.insert(
        Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_HEADING_ATTRIBUTES,
    );
    options
}

/// Rewrite headings as `text {#id}` and drop the first H1.
fn process_headings(src: &str) -> (String, Option<String>, Vec<Heading>) {
    let mut out = String::with_capacity(src.len() + 64);
    let mut fence = false;
    let mut title = None;
    let mut headings = Vec::new();
    let mut used: HashMap<String, usize> = HashMap::new();

    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if fence {
            out.push_str(line);
            out.push('\n');
            continue;
        }

        let Some((level, text)) = split_heading(line) else {
            out.push_str(line);
            out.push('\n');
            continue;
        };
        let plain = strip_inline(&text);
        let id = unique_slug(&slugify(&plain), &mut used);

        if level == 1 && title.is_none() {
            title = Some(plain);
            continue;
        }
        if (2..=3).contains(&level) {
            headings.push(Heading {
                level,
                id: id.clone(),
                title: plain,
            });
        }
        let hashes = "#".repeat(level as usize);
        out.push_str(&hashes);
        out.push(' ');
        out.push_str(&text);
        out.push_str(" {#");
        out.push_str(&id);
        out.push_str("}\n");
    }

    (out, title, headings)
}

fn split_heading(line: &str) -> Option<(u8, String)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|ch| *ch == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = trimmed[level..].strip_prefix(' ')?;
    let text = rest.trim().trim_end_matches('#').trim();
    if text.is_empty() {
        None
    } else {
        Some((level as u8, text.to_owned()))
    }
}

fn heading_text(line: &str, level: u8) -> Option<String> {
    split_heading(line)
        .filter(|(found, _)| *found == level)
        .map(|(_, text)| strip_inline(&text))
}

fn strip_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < bytes.len() {
        let ch = bytes[index];
        match ch {
            '`' => {
                if let Some(close) = bytes[index + 1..].iter().position(|c| *c == '`') {
                    let code: String = bytes[index + 1..index + 1 + close].iter().collect();
                    out.push_str(&code);
                    index = index + 1 + close + 1;
                } else {
                    index += 1;
                }
            }
            '*' => {
                index += 1;
            }
            '[' => {
                // `[label](target)` keeps the label only.
                if let Some(close) = bytes[index + 1..].iter().position(|c| *c == ']') {
                    let label: String = bytes[index + 1..index + 1 + close].iter().collect();
                    let after = index + 1 + close + 1;
                    if bytes.get(after) == Some(&'(') {
                        let mut depth = 0usize;
                        let mut end = after;
                        while end < bytes.len() {
                            match bytes[end] {
                                '(' => depth += 1,
                                ')' => {
                                    depth -= 1;
                                    if depth == 0 {
                                        break;
                                    }
                                }
                                _ => {}
                            }
                            end += 1;
                        }
                        out.push_str(&strip_inline(&label));
                        index = end + 1;
                        continue;
                    }
                }
                out.push(ch);
                index += 1;
            }
            '<' => {
                if let Some(close) = bytes[index..].iter().position(|c| *c == '>') {
                    index += close + 1;
                } else {
                    out.push(ch);
                    index += 1;
                }
            }
            '\\' => {
                if let Some(next) = bytes.get(index + 1) {
                    out.push(*next);
                    index += 2;
                } else {
                    index += 1;
                }
            }
            _ => {
                out.push(ch);
                index += 1;
            }
        }
    }
    out.trim().to_owned()
}

fn slugify(text: &str) -> String {
    let mut raw = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            raw.extend(ch.to_lowercase());
        } else if ch == '-' || ch == '_' {
            raw.push(ch);
        } else if ch.is_whitespace() {
            raw.push('-');
        }
    }
    let mut slug = String::new();
    for ch in raw.chars() {
        if ch == '-' && slug.ends_with('-') {
            continue;
        }
        slug.push(ch);
    }
    let slug = slug.trim_matches('-').to_owned();
    if slug.is_empty() {
        "section".into()
    } else {
        slug
    }
}

fn unique_slug(slug: &str, used: &mut HashMap<String, usize>) -> String {
    let count = used.entry(slug.to_owned()).or_insert(0);
    *count += 1;
    if *count == 1 {
        slug.to_owned()
    } else {
        format!("{slug}-{count}")
    }
}

fn is_ordered_item(line: &str) -> bool {
    let digits = line.chars().take_while(|ch| ch.is_ascii_digit()).count();
    digits > 0 && line.chars().nth(digits) == Some('.') && line.chars().nth(digits + 1) == Some(' ')
}

fn truncate(text: &str, limit: usize) -> String {
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= limit {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_get_ids_and_h1_is_removed() {
        let (out, title, headings) = process_headings("# 标题\n\n## 安装\n\n### 细节\n");
        assert_eq!(title.as_deref(), Some("标题"));
        assert!(!out.contains("# 标题"));
        assert!(out.contains("## 安装 {#安装}"));
        assert_eq!(headings.len(), 2);
        assert_eq!(headings[0].id, "安装");
    }

    #[test]
    fn duplicate_headings_are_numbered() {
        let (_, _, headings) = process_headings("## A\n## A\n");
        assert_eq!(headings[0].id, "a");
        assert_eq!(headings[1].id, "a-2");
    }

    #[test]
    fn code_fences_are_not_headings() {
        let (out, _, headings) = process_headings("```\n## not a heading\n```\n");
        assert!(out.contains("## not a heading"));
        assert!(headings.is_empty());
    }

    #[test]
    fn missing_docs_page_is_an_error() {
        let pages = HashMap::new();
        let ctx = LinkCtx {
            base: "/api-rs/",
            repo: "https://example.invalid/repo",
            root: &std::env::temp_dir(),
            source: "docs/a.md",
            pages: &pages,
        };
        let error = render("[x](missing.md)", &ctx)
            .err()
            .expect("link must fail");
        assert!(error.contains("docs/a.md"));
    }

    #[test]
    fn readme_maps_to_the_docs_index() {
        let pages = HashMap::new();
        let ctx = LinkCtx {
            base: "/api-rs/",
            repo: "https://example.invalid/repo",
            root: &std::env::temp_dir(),
            source: "docs/a.md",
            pages: &pages,
        };
        let body = render("[x](../README.md#install)", &ctx).unwrap().body;
        assert!(body.contains("href=\"/api-rs/docs/#install\""));
    }

    #[test]
    fn inline_markup_is_stripped() {
        assert_eq!(strip_inline("`code` **bold** [x](y)"), "code bold x");
    }
}
