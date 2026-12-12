//! Parser for the hand-written Markdown API pages under `docs/api/`.
//!
//! Each page is one category. A `## `id()`` section carries an HTML comment
//! with a ```TOML ncm fence for the protocol metadata that the visible prose
//! cannot express, followed by Electron-style parameter bullets.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::ir::{
    Api, ConditionalCookies, ConditionalPlatform, ConditionalValue, EnumDef, EnumVariant, Host,
    Http, Model, ModelField, Param, PrefixBy, Response, Ty, WireCondition, WireType,
};

type Enums = BTreeMap<String, EnumDef>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DocMeta {
    path: String,
    envelope: String,
    platforms: Vec<String>,
    #[serde(default)]
    platform_override_when: Option<ConditionalPlatform>,
    #[serde(default)]
    user_agent_override_when: Option<ConditionalValue>,
    #[serde(default)]
    cookie_overrides_when: Option<ConditionalCookies>,
    #[serde(default)]
    host: Option<Host>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    auth: Option<String>,
    #[serde(default)]
    anti_cheat: Option<String>,
    #[serde(default)]
    idempotent: Option<bool>,
    #[serde(default)]
    http: Option<Http>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    params: BTreeMap<String, ParamMeta>,
    #[serde(default)]
    fixed_params: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    response: Option<ResponseMeta>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParamMeta {
    #[serde(default)]
    wire: Option<String>,
    #[serde(default)]
    wire_type: WireType,
    #[serde(default)]
    prefix_by: Option<PrefixBy>,
    #[serde(default)]
    ty: Option<String>,
    #[serde(default)]
    encoding: Option<String>,
    #[serde(default)]
    default: Option<serde_json::Value>,
    #[serde(default)]
    default_on_falsy: bool,
    #[serde(default)]
    trim_nonempty: bool,
    #[serde(default)]
    only_when: Option<WireCondition>,
    #[serde(default)]
    override_when: Option<ConditionalValue>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResponseMeta {
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    list: bool,
    #[serde(default)]
    payload: crate::ir::Payload,
    #[serde(default)]
    sort_by_requested_ids: Option<String>,
}

struct Bullet {
    name: String,
    ty: String,
    optional: bool,
    doc: String,
}

pub fn load(dir: &Path) -> Result<Vec<Api>, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    let mut paths: Vec<_> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();

    let mut apis = Vec::new();
    for path in paths {
        apis.extend(parse_page(&path)?);
    }
    Ok(apis)
}

fn parse_page(path: &Path) -> Result<Vec<Api>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let lines: Vec<&str> = text.lines().collect();

    let category = lines
        .iter()
        .find_map(|line| line.strip_prefix("# "))
        .map(str::trim)
        .ok_or_else(|| format!("{}: missing `# <category>` heading", path.display()))?
        .to_owned();

    let mut apis = Vec::new();
    let mut index = 0usize;
    while index < lines.len() {
        if let Some(id) = section_id(lines[index]) {
            let start = index + 1;
            let mut end = start;
            while end < lines.len() && section_id(lines[end]).is_none() {
                end += 1;
            }
            apis.push(parse_section(path, &category, &id, &lines[start..end])?);
            index = end;
        } else {
            index += 1;
        }
    }

    if apis.is_empty() {
        return Err(format!("{}: no `## ` sections", path.display()));
    }
    Ok(apis)
}

fn section_id(line: &str) -> Option<String> {
    let rest = line.strip_prefix("## ")?;
    let rest = rest.trim_start().strip_prefix('`')?;
    let end = rest.find('`')?;
    let id = rest[..end].trim_end_matches("()");
    Some(id.trim().to_owned())
}

fn parse_section(path: &Path, category: &str, id: &str, lines: &[&str]) -> Result<Api, String> {
    let where_ = format!("{}: `{id}`", path.display());

    let (meta, body) = extract_meta(lines)
        .ok_or_else(|| format!("{where_}: missing `<!-- ```TOML ncm ... -->` metadata block"))?;
    let meta: DocMeta = toml::from_str(&meta).map_err(|error| format!("{where_}: {error}"))?;

    let mut bullets = Vec::new();
    let mut returns = None;
    let mut prose = Vec::new();
    let mut details_blocks = Vec::new();
    let mut examples = Vec::new();
    let mut details: Option<Vec<&str>> = None;
    for line in body {
        let trimmed = line.trim();
        if details.is_none() && trimmed.starts_with("<details") {
            details = Some(Vec::new());
        }
        if let Some(block) = &mut details {
            block.push(line);
            if trimmed.starts_with("</details>") {
                let (html, value, description) =
                    example_block(block).map_err(|error| format!("{where_}: {error}"))?;
                let mut is_example = false;
                if let (Some(summary), Some(value)) = (summary_text(&html), value)
                    && let Some(name) = example_name(&summary)
                {
                    let name = unique_name(&name, &examples);
                    examples.push(crate::ir::Example {
                        name,
                        description,
                        value,
                    });
                    is_example = true;
                }
                if !is_example {
                    details_blocks.push(strip_example_marker(&html));
                }
                details = None;
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("* ") || trimmed.starts_with("- ") {
            bullets.push(parse_bullet(trimmed).map_err(|error| format!("{where_}: {error}"))?);
        } else if let Some(rest) = trimmed.strip_prefix("**Returns**") {
            returns = parse_returns(rest).map_err(|error| format!("{where_}: {error}"))?;
        } else {
            prose.push(trimmed.to_owned());
        }
    }
    if details.is_some() {
        return Err(format!("{where_}: unterminated `<details>` example block"));
    }

    for name in meta.params.keys() {
        if !bullets.iter().any(|bullet| &bullet.name == name) {
            return Err(format!(
                "{where_}: `[params.{name}]` has no matching parameter bullet"
            ));
        }
    }

    let mut params = Vec::new();
    for bullet in &bullets {
        let over = meta.params.get(&bullet.name);
        let ty = match over.and_then(|over| over.ty.clone()) {
            Some(ty) => ty,
            None => map_type(&bullet.ty).map_err(|error| format!("{where_}: {error}"))?,
        };
        params.push(Param {
            name: bullet.name.clone(),
            wire: over.and_then(|over| over.wire.clone()),
            wire_type: over.map(|over| over.wire_type).unwrap_or_default(),
            prefix_by: over.and_then(|over| over.prefix_by.clone()),
            ty,
            encoding: over.and_then(|over| over.encoding.clone()),
            required: !bullet.optional,
            default: over.and_then(|over| over.default.clone()),
            default_on_falsy: over.is_some_and(|over| over.default_on_falsy),
            trim_nonempty: over.is_some_and(|over| over.trim_nonempty),
            only_when: over.and_then(|over| over.only_when.clone()),
            override_when: over.and_then(|over| over.override_when.clone()),
            doc: Some(bullet.doc.clone()).filter(|doc| !doc.is_empty()),
        });
    }

    let response = match meta.response {
        Some(response) => Some(Response {
            model: response.model,
            list: response.list,
            payload: response.payload,
            sort_by_requested_ids: response.sort_by_requested_ids,
        }),
        None => returns,
    };

    Ok(Api {
        id: id.to_owned(),
        path: meta.path,
        method: Some(meta.method.unwrap_or_else(|| "POST".into())),
        kind: Some(meta.kind.unwrap_or_else(|| "json".into())),
        category: Some(category.to_owned()),
        platforms: meta.platforms,
        platform_override_when: meta.platform_override_when,
        user_agent_override_when: meta.user_agent_override_when,
        cookie_overrides_when: meta.cookie_overrides_when,
        host: meta.host,
        envelope: meta.envelope,
        auth: meta.auth,
        http: meta.http,
        summary: meta.summary,
        doc: Some(prose.join("\n")).filter(|text| !text.is_empty()),
        anti_cheat: meta.anti_cheat,
        idempotent: meta.idempotent,
        param: params,
        fixed_params: meta.fixed_params,
        response,
        examples,
        details_html: if details_blocks.is_empty() {
            None
        } else {
            Some(details_blocks.join("\n\n"))
        },
    })
}

/// Split the HTML comment metadata out of the body.
fn extract_meta<'a>(lines: &'a [&'a str]) -> Option<(String, Vec<&'a str>)> {
    let start = lines.iter().position(|line| line.trim() == "<!--")?;
    let mut index = start + 1;
    while index < lines.len() && lines[index].trim() != "-->" {
        index += 1;
    }
    if index >= lines.len() {
        return None;
    }

    let mut toml = String::new();
    let mut in_fence = false;
    for line in &lines[start + 1..index] {
        let trimmed = line.trim();
        if !in_fence {
            if trimmed.starts_with("```") && trimmed.to_ascii_lowercase().contains("toml") {
                in_fence = true;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            in_fence = false;
            continue;
        }
        toml.push_str(line);
        toml.push('\n');
    }
    if toml.is_empty() {
        return None;
    }

    let mut body = Vec::new();
    body.extend_from_slice(&lines[..start]);
    body.extend_from_slice(&lines[index + 1..]);
    Some((toml, body))
}

/// `Example:` is an authoring marker; never render it in the page.
fn strip_example_marker(html: &str) -> String {
    let mut out = String::new();
    for line in html.lines() {
        if let Some(start) = line.find("<summary>") {
            let (before, rest) = line.split_at(start);
            let rest = &rest["<summary>".len()..];
            if let Some(end) = rest.find("</summary>") {
                let text = &rest[..end];
                if let Some((prefix, name)) = text.split_once(':')
                    && prefix.trim().eq_ignore_ascii_case("example")
                {
                    out.push_str(before);
                    out.push_str("<summary>");
                    out.push_str(name.trim());
                    out.push_str(&rest[end..]);
                    out.push('\n');
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_owned()
}

fn summary_text(html: &str) -> Option<String> {
    let start = html.find("<summary")?;
    let rest = &html[start..];
    let open = rest.find('>')? + 1;
    let end = rest[open..].find("</summary>")?;
    Some(rest[open..open + end].trim().to_owned())
}

/// `Example: <name>` marks a `<details>` block as an OpenAPI example.
fn example_name(summary: &str) -> Option<String> {
    let (prefix, name) = summary.trim().split_once(':')?;
    if !prefix.trim().eq_ignore_ascii_case("example") {
        return None;
    }
    let name = name.trim();
    Some(if name.is_empty() {
        "example".to_owned()
    } else {
        name.to_owned()
    })
}

fn unique_name(summary: &str, examples: &[crate::ir::Example]) -> String {
    let base = if summary.is_empty() {
        "example"
    } else {
        summary
    };
    if !examples.iter().any(|example| example.name == base) {
        return base.to_owned();
    }
    let mut index = 2;
    loop {
        let candidate = format!("{base} ({index})");
        if !examples.iter().any(|example| example.name == candidate) {
            return candidate;
        }
        index += 1;
    }
}

type ExampleBlock = (String, Option<serde_json::Value>, Option<String>);

fn example_block(lines: &[&str]) -> Result<ExampleBlock, String> {
    let mut rendered = Vec::new();
    let mut description = Vec::new();
    let mut value = None;
    let mut in_json = false;
    let mut text = String::new();
    for line in lines {
        let trimmed = line.trim();
        if !in_json && trimmed.starts_with("```json") {
            in_json = true;
            continue;
        }
        if in_json {
            if trimmed == "```" {
                let parsed: serde_json::Value = serde_json::from_str(&text)
                    .map_err(|error| format!("invalid example JSON: {error}"))?;
                let pretty =
                    serde_json::to_string_pretty(&parsed).map_err(|error| error.to_string())?;
                rendered.push(format!(
                    "<pre><code class=\"language-json\">{}</code></pre>",
                    escape_html(&pretty)
                ));
                value = Some(parsed);
                in_json = false;
                text.clear();
                continue;
            }
            text.push_str(line);
            text.push('\n');
            continue;
        }
        if !is_details_tag(trimmed) {
            description.push(*line);
        }
        rendered.push((*line).to_owned());
    }
    if in_json {
        return Err("unterminated JSON fence in `<details>`".into());
    }
    let description = description.join("\n");
    let description = description.trim();
    Ok((
        rendered.join("\n"),
        value,
        Some(description.to_owned()).filter(|text| !text.is_empty()),
    ))
}

fn is_details_tag(line: &str) -> bool {
    line.starts_with("<details")
        || line.starts_with("</details")
        || line.starts_with("<summary")
        || line.starts_with("</summary")
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn parse_bullet(line: &str) -> Result<Bullet, String> {
    let rest = line
        .strip_prefix("* ")
        .or_else(|| line.strip_prefix("- "))
        .ok_or_else(|| format!("not a bullet: {line:?}"))?;

    let (name, rest) = take_code(rest)
        .ok_or_else(|| format!("parameter bullet must start with `name` in backticks: {line:?}"))?;
    let (ty, rest) = take_code(rest)
        .ok_or_else(|| format!("parameter `{name}` must have a `type` in backticks"))?;

    let mut rest = rest.trim_start();
    let optional = if let Some(tail) = rest.strip_prefix("(optional)") {
        rest = tail.trim_start();
        true
    } else {
        false
    };
    let doc = rest.strip_prefix("- ").unwrap_or(rest).trim().to_owned();

    Ok(Bullet {
        name: name.to_owned(),
        ty: ty.to_owned(),
        optional,
        doc,
    })
}

/// Parse `* `Variant` = `wire` - description`.
fn parse_enum_bullet(line: &str) -> Result<(String, String, String), String> {
    let rest = line
        .strip_prefix("* ")
        .or_else(|| line.strip_prefix("- "))
        .ok_or_else(|| format!("not a bullet: {line:?}"))?;
    let (variant, rest) = take_code(rest)
        .ok_or_else(|| format!("enum bullet must start with `Variant` in backticks: {line:?}"))?;
    let rest = rest
        .trim_start()
        .strip_prefix('=')
        .ok_or_else(|| format!("enum variant `{variant}` must be followed by `= `wire``"))?;
    let (wire, rest) = take_code(rest)
        .ok_or_else(|| format!("enum variant `{variant}` must have a `wire` value in backticks"))?;
    let doc = rest.trim_start().strip_prefix("- ").unwrap_or(rest).trim();
    Ok((variant.to_owned(), wire.to_owned(), doc.to_owned()))
}

fn take_code(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    let rest = input.strip_prefix('`')?;
    let end = rest.find('`')?;
    Some((&rest[..end], &rest[end + 1..]))
}

fn map_type(raw: &str) -> Result<String, String> {
    Ok(match raw {
        "number" => "u64",
        "string" => "string",
        "boolean" => "bool",
        "number[]" => "u64_list",
        "string[]" => "string_list",
        "object" | "json" => "json",
        other => return Err(format!("unsupported parameter type {other:?}")),
    }
    .to_owned())
}

fn parse_returns(rest: &str) -> Result<Option<Response>, String> {
    let inner = rest
        .trim()
        .strip_prefix("`Promise<")
        .and_then(|rest| rest.split('>').next())
        .ok_or_else(|| format!("Returns must look like `**Returns** `Promise<T>``: {rest:?}"))?;
    if matches!(inner, "void" | "unknown" | "any") {
        return Ok(None);
    }
    let (model, list) = match inner.strip_suffix("[]") {
        Some(model) => (model, true),
        None => (inner, false),
    };
    Ok(Some(Response {
        model: Some(model.to_owned()),
        list,
        payload: crate::ir::Payload::default(),
        sort_by_requested_ids: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_wire_constants_and_falsy_defaults_are_read_from_the_section() {
        let section = r#"<!--
```TOML ncm
path = "/api/search/example"
envelope = "eapi"
platforms = ["pc"]
[fixed_params]
type = 1111
total = true
resourceType = "0"
[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true
```
-->
* `limit` `number` (optional) - 页大小
* `query` `string` - 关键词"#;
        let lines: Vec<_> = section.lines().collect();
        let api =
            parse_section(Path::new("search.md"), "search", "search.example", &lines).unwrap();
        assert_eq!(
            serde_json::json!(api.fixed_params),
            serde_json::json!({"type": 1111, "total": true, "resourceType": "0"})
        );
        assert_eq!(api.param.len(), 2);
        assert_eq!(api.param[0].default, Some(serde_json::json!(30)));
        assert!(api.param[0].default_on_falsy);
        assert!(!api.param[1].default_on_falsy);
    }

    #[test]
    fn unknown_meta_field_is_rejected() {
        let error = toml::from_str::<DocMeta>(
            r#"
path = "/api/x"
envelope = "eapi"
platforms = ["pc"]
typo = 1
"#,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("typo"), "{error}");
    }

    #[test]
    fn bullet_requires_name_and_type() {
        let bullet = parse_bullet("* `ids` `number[]` (optional) - 音乐 id").unwrap();
        assert_eq!(bullet.name, "ids");
        assert_eq!(bullet.ty, "number[]");
        assert!(bullet.optional);
        assert_eq!(bullet.doc, "音乐 id");

        assert!(parse_bullet("* ids number[]").is_err());
    }

    #[test]
    fn details_examples_are_selected_by_summary() {
        let block = [
            "<details>",
            "<summary>Example: 成功响应</summary>",
            "",
            "```json",
            r#"{"code":200}"#,
            "```",
            "</details>",
        ];
        let (html, value, description) = example_block(&block).unwrap();
        assert!(html.contains("<pre><code class=\"language-json\">"));
        assert!(description.is_none());
        assert_eq!(summary_text(&html).as_deref(), Some("Example: 成功响应"));
        assert_eq!(
            example_name("Example: 成功响应").as_deref(),
            Some("成功响应")
        );
        assert_eq!(example_name("说明"), None);
        assert!(strip_example_marker(&html).contains("<summary>成功响应</summary>"));
        assert!(!strip_example_marker(&html).contains("Example:"));
        assert_eq!(value.unwrap()["code"], 200);

        let block = ["<details>", "<summary>说明</summary>", "</details>"];
        let (_, value, _) = example_block(&block).unwrap();
        assert!(value.is_none());
    }

    #[test]
    fn example_text_around_the_fence_becomes_the_description() {
        let block = [
            "<details>",
            "<summary>Example: 失败响应</summary>",
            "",
            "上游返回业务错误，暂时无法确定成功响应的结构。",
            "",
            "```json",
            r#"{"code":400,"message":"no result"}"#,
            "```",
            "</details>",
        ];
        let (_, value, description) = example_block(&block).unwrap();
        assert_eq!(value.unwrap()["code"], 400);
        assert_eq!(
            description.as_deref(),
            Some("上游返回业务错误，暂时无法确定成功响应的结构。")
        );
    }

    #[test]
    fn returns_parses_arrays() {
        let response = parse_returns(" `Promise<SongUrlItem[]>`").unwrap().unwrap();
        assert_eq!(response.model.as_deref(), Some("SongUrlItem"));
        assert!(response.list);
    }
}

// region: Types: docs/api/enums/<name>.md and docs/api/structs/<name>.md

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct StructMeta {
    #[serde(default)]
    fields: BTreeMap<String, FieldMeta>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FieldMeta {
    #[serde(default)]
    wire: Option<String>,
    #[serde(default)]
    ty: Option<String>,
    #[serde(default)]
    required: Option<bool>,
    #[serde(default)]
    doc: Option<String>,
}

pub fn load_types(dir: &Path) -> Result<(Enums, Vec<Model>), String> {
    let enums = load_enums(&dir.join("enums"))?;
    let models = load_structs(&dir.join("structs"))?;
    Ok((enums, models))
}

fn load_enums(dir: &Path) -> Result<Enums, String> {
    let mut enums = BTreeMap::new();
    for path in markdown_files(dir)? {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let lines: Vec<&str> = text.lines().collect();
        let name = page_title(&lines)
            .ok_or_else(|| format!("{}: missing `# `Type`` heading", path.display()))?;

        let body = match extract_meta(&lines) {
            Some((_, body)) => body,
            None => lines.clone(),
        };

        let mut variants = Vec::new();
        let mut prose = Vec::new();
        for line in &body {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("# ") {
                continue;
            }
            if trimmed.starts_with("* ") || trimmed.starts_with("- ") {
                let (variant, wire, doc) = parse_enum_bullet(trimmed)
                    .map_err(|error| format!("{}: `{name}`: {error}", path.display()))?;
                variants.push(EnumVariant {
                    wire,
                    name: variant,
                    doc: Some(doc).filter(|doc| !doc.is_empty()),
                });
            } else {
                prose.push(trimmed.to_owned());
            }
        }

        if variants.is_empty() {
            return Err(format!("{}: enum `{name}` has no values", path.display()));
        }
        enums.insert(
            name.clone(),
            EnumDef {
                name,
                doc: Some(prose.join("\n")).filter(|text| !text.is_empty()),
                variants,
            },
        );
    }
    Ok(enums)
}

fn load_structs(dir: &Path) -> Result<Vec<Model>, String> {
    let mut models = Vec::new();
    for path in markdown_files(dir)? {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let lines: Vec<&str> = text.lines().collect();
        let name = page_title(&lines)
            .ok_or_else(|| format!("{}: missing `# `Type`` heading", path.display()))?;

        let (meta, body) = match extract_meta(&lines) {
            Some((toml, body)) => {
                let meta: StructMeta = toml::from_str(&toml)
                    .map_err(|error| format!("{}: `{name}`: {error}", path.display()))?;
                (meta, body)
            }
            None => (StructMeta::default(), lines.clone()),
        };

        let mut bullets = Vec::new();
        let mut prose = Vec::new();
        for line in &body {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("# ") {
                continue;
            }
            if trimmed.starts_with("* ") || trimmed.starts_with("- ") {
                bullets.push(
                    parse_bullet(trimmed)
                        .map_err(|error| format!("{}: `{name}`: {error}", path.display()))?,
                );
            } else {
                prose.push(trimmed.to_owned());
            }
        }

        for override_name in meta.fields.keys() {
            if !bullets.iter().any(|bullet| &bullet.name == override_name) {
                return Err(format!(
                    "{}: `{name}` has `[fields.{override_name}]` but no matching bullet",
                    path.display()
                ));
            }
        }

        let mut fields = Vec::new();
        for bullet in &bullets {
            let over = meta.fields.get(&bullet.name);
            let ty = match over.and_then(|over| over.ty.clone()) {
                Some(ty) => {
                    Ty::parse_field(&ty).map_err(|error| format!("{}: {error}", path.display()))?
                }
                None => Ty::parse_field(&bullet.ty)
                    .map_err(|error| format!("{}: {error}", path.display()))?,
            };
            let optional = over
                .and_then(|over| over.required)
                .map(|required| !required)
                .unwrap_or(bullet.optional);
            let doc = over
                .and_then(|over| over.doc.clone())
                .or_else(|| Some(bullet.doc.clone()).filter(|doc| !doc.is_empty()));

            fields.push(ModelField {
                name: bullet.name.clone(),
                wire: over.and_then(|over| over.wire.clone()),
                ty,
                optional,
                doc,
            });
        }

        models.push(Model {
            name,
            doc: Some(prose.join("\n")).filter(|text| !text.is_empty()),
            fields,
        });
    }
    Ok(models)
}

fn markdown_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    Ok(paths)
}

fn page_title(lines: &[&str]) -> Option<String> {
    lines.iter().find_map(|line| {
        let rest = line.strip_prefix("# ")?.trim();
        Some(rest.trim_matches('`').to_owned())
    })
}

// endregion
