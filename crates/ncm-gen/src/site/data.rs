//! `ncm-gen site-data`: one JSON snapshot for the Astro frontend.
//!
//! The snapshot is written to stdout by default so the site build never needs
//! an intermediate file; `--out` exists for debugging. Markdown bodies are
//! already link-rewritten, but otherwise left as Markdown so Astro renders them
//! and owns syntax highlighting.

use std::path::Path;

use serde::Serialize;

use super::config::{self, Config};
use super::markdown::{self, LinkCtx};
use super::nav;
use crate::ir::{Api, Spec, Ty};

#[derive(Serialize)]
struct Snapshot {
    schema: u32,
    site: SiteData,
    spec: SpecData,
    docs: Vec<DocData>,
}

#[derive(Serialize)]
struct SiteData {
    title: String,
    repo: String,
    lang: String,
    base: String,
    nav: Vec<NavData>,
}

#[derive(Serialize)]
struct NavData {
    title: String,
    href: String,
    depth: u8,
    group: bool,
}

#[derive(Serialize)]
struct DocData {
    id: String,
    url: String,
    title: String,
    order: i64,
    summary: String,
    markdown: String,
}

#[derive(Serialize)]
struct SpecData {
    categories: Vec<CategoryData>,
    enums: Vec<EnumData>,
    structs: Vec<StructData>,
}

#[derive(Serialize)]
struct CategoryData {
    name: String,
    summary: String,
    apis: Vec<ApiData>,
}

#[derive(Serialize)]
struct ApiData {
    id: String,
    summary: Option<String>,
    path: String,
    method: String,
    envelope: String,
    platforms: Vec<String>,
    auth: String,
    idempotent: bool,
    anti_cheat: Option<String>,
    doc_html: String,
    params: Vec<ParamData>,
    response: Option<ResponseData>,
    examples: Vec<ExampleData>,
    details_html: Option<String>,
    rust_url: String,
    source_url: String,
}

#[derive(Serialize)]
struct ParamData {
    name: String,
    ty: String,
    type_label: String,
    type_href: Option<String>,
    required: bool,
    wire: String,
    encoding: Option<String>,
    default: Option<String>,
    doc_html: String,
}

#[derive(Serialize)]
struct ExampleData {
    name: String,
    description_html: Option<String>,
    json: String,
}

#[derive(Serialize)]
struct ResponseData {
    label: String,
    model: Option<String>,
    list: bool,
    href: Option<String>,
}

#[derive(Serialize)]
struct EnumData {
    name: String,
    doc: String,
    variants: Vec<VariantData>,
}

#[derive(Serialize)]
struct VariantData {
    wire: String,
    name: String,
    doc: String,
}

#[derive(Serialize)]
struct StructData {
    name: String,
    doc: String,
    fields: Vec<FieldData>,
}

#[derive(Serialize)]
struct FieldData {
    name: String,
    wire: Option<String>,
    ty: String,
    type_href: Option<String>,
    optional: bool,
    doc_html: String,
}

pub fn run(root: &Path, args: &[String]) -> Result<(), String> {
    let mut base_override: Option<String> = None;
    let mut config_path = root.join("site/site.toml");
    let mut out: Option<std::path::PathBuf> = None;

    let mut index = 0;
    while index < args.len() {
        let value = |index: usize| -> Result<&str, String> {
            args.get(index + 1)
                .map(String::as_str)
                .ok_or_else(|| format!("{} needs a value", args[index]))
        };
        match args[index].as_str() {
            "--base" => {
                base_override = Some(value(index)?.to_owned());
                index += 2;
            }
            "--config" => {
                config_path = root.join(value(index)?);
                index += 2;
            }
            "--out" => {
                out = Some(root.join(value(index)?));
                index += 2;
            }
            other => return Err(format!("unknown argument {other:?}")),
        }
    }

    let config = Config::load(&config_path)?;
    let base = config::normalize_base(base_override.as_deref().unwrap_or(&config.base));
    let spec = crate::ir::load(root)?;
    spec.validate()?;
    let docs = nav::scan(root, &config)?;

    let snapshot = build(root, &config, &spec, &docs, &base)?;
    let json =
        serde_json::to_string(&snapshot).map_err(|error| format!("serialize snapshot: {error}"))?;

    match out {
        Some(path) => std::fs::write(&path, json)
            .map_err(|error| format!("write {}: {error}", path.display())),
        None => {
            println!("{json}");
            Ok(())
        }
    }
}

fn build(
    root: &Path,
    config: &Config,
    spec: &Spec,
    docs: &nav::Docs,
    base: &str,
) -> Result<Snapshot, String> {
    let docs_data = build_docs(root, config, docs, base)?;
    let spec_data = build_spec(root, config, spec, base)?;

    let nav = nav::nav(&docs.pages, &config.group_titles, base)
        .into_iter()
        .map(|item| NavData {
            title: item.title,
            href: item.href,
            depth: item.depth,
            group: item.group,
        })
        .collect();

    Ok(Snapshot {
        schema: 1,
        site: SiteData {
            title: config.title.clone(),
            repo: config.repo.clone(),
            lang: config.lang.clone(),
            base: base.to_owned(),
            nav,
        },
        spec: spec_data,
        docs: docs_data,
    })
}

fn build_docs(
    root: &Path,
    config: &Config,
    docs: &nav::Docs,
    base: &str,
) -> Result<Vec<DocData>, String> {
    let mut out = Vec::new();

    let readme = std::fs::read_to_string(root.join("README.md"))
        .map_err(|error| format!("read README.md: {error}"))?;
    let readme_body = markdown::strip_first_h1(&readme);
    let readme_links = LinkCtx {
        base,
        repo: &config.repo,
        root,
        source: "README.md",
        pages: &docs.by_source,
    };
    let readme_markdown = markdown::rewrite_markdown(&readme_body, &readme_links)?;
    let readme_summary = markdown::summary(&readme);
    out.push(DocData {
        id: "index".into(),
        url: format!("{base}docs/"),
        title: "文档".into(),
        order: 0,
        summary: readme_summary.clone(),
        markdown: readme_markdown,
    });

    for page in &docs.pages {
        let text = std::fs::read_to_string(root.join(&page.source))
            .map_err(|error| format!("read {}: {error}", page.source))?;
        let body = markdown::strip_first_h1(&text);
        let links = LinkCtx {
            base,
            repo: &config.repo,
            root,
            source: &page.source,
            pages: &docs.by_source,
        };
        let markdown = markdown::rewrite_markdown(&body, &links)?;
        let order = config
            .page_override(&page.source)
            .and_then(|over| over.order)
            .unwrap_or(1000);
        out.push(DocData {
            id: doc_id(&page.source),
            url: nav::join(base, &page.url),
            title: page.title.clone(),
            order,
            summary: page.summary.clone(),
            markdown,
        });
    }

    Ok(out)
}

fn doc_id(source: &str) -> String {
    let relative = source
        .strip_prefix("docs/")
        .unwrap_or(source)
        .trim_end_matches(".md")
        .to_ascii_lowercase();
    if relative == "index" {
        String::new()
    } else {
        relative.trim_end_matches("/index").to_owned()
    }
}

fn build_spec(root: &Path, config: &Config, spec: &Spec, base: &str) -> Result<SpecData, String> {
    let mut categories: Vec<CategoryData> = Vec::new();
    for api in &spec.api {
        let name = api.category().to_owned();
        let position = categories.iter().position(|category| category.name == name);
        let index = match position {
            Some(index) => index,
            None => {
                categories.push(CategoryData {
                    name: name.clone(),
                    summary: category_summary(root, &name),
                    apis: Vec::new(),
                });
                categories.len() - 1
            }
        };
        let view = api_data(root, config, api, base);
        categories[index].apis.push(view);
    }

    let enums = spec
        .enums
        .values()
        .map(|def| EnumData {
            name: def.name.clone(),
            doc: def.doc.clone().unwrap_or_default(),
            variants: def
                .variants
                .iter()
                .map(|variant| VariantData {
                    wire: variant.wire.clone(),
                    name: variant.name.clone(),
                    doc: variant.doc.clone().unwrap_or_default(),
                })
                .collect(),
        })
        .collect();

    let structs = spec
        .model
        .iter()
        .map(|model| StructData {
            name: model.name.clone(),
            doc: model.doc.clone().unwrap_or_default(),
            fields: model
                .fields
                .iter()
                .map(|field| {
                    let (ty, type_href) = field_type_view(&field.ty, base);
                    FieldData {
                        name: field.name.clone(),
                        wire: field.wire.clone(),
                        ty,
                        type_href,
                        optional: field.optional,
                        doc_html: field
                            .doc
                            .as_deref()
                            .map(markdown::inline_html)
                            .unwrap_or_default(),
                    }
                })
                .collect(),
        })
        .collect();

    Ok(SpecData {
        categories,
        enums,
        structs,
    })
}

fn category_summary(root: &Path, category: &str) -> String {
    match std::fs::read_to_string(root.join(format!("docs/api/{category}.md"))) {
        Ok(text) => markdown::summary(&text),
        Err(_) => String::new(),
    }
}

fn api_data(root: &Path, config: &Config, api: &Api, base: &str) -> ApiData {
    let params = api
        .param
        .iter()
        .map(|param| {
            let (type_label, type_href) = type_view(&param.ty, base);
            ParamData {
                name: param.name.clone(),
                ty: param.ty.clone(),
                type_label,
                type_href,
                required: param.required,
                wire: param.wire_name().to_owned(),
                encoding: param.encoding.clone(),
                default: default_label(&param.default),
                doc_html: param
                    .doc
                    .as_deref()
                    .map(markdown::inline_html)
                    .unwrap_or_default(),
            }
        })
        .collect();

    ApiData {
        id: api.id.clone(),
        summary: api.summary.clone(),
        path: api.route().to_owned(),
        method: api.http_method().to_owned(),
        envelope: api.envelope.clone(),
        platforms: api.platforms.clone(),
        auth: api.auth().to_owned(),
        idempotent: api.idempotent != Some(false),
        anti_cheat: api.anti_cheat.clone(),
        doc_html: api
            .doc
            .as_deref()
            .map(markdown::block_html)
            .unwrap_or_default(),
        params,
        response: response_data(api, base),
        examples: api
            .examples
            .iter()
            .map(|example| ExampleData {
                name: example.name.clone(),
                description_html: example.description.as_deref().map(markdown::block_html),
                json: serde_json::to_string_pretty(&example.value)
                    .unwrap_or_else(|_| "null".into()),
            })
            .collect(),
        details_html: api.details_html.clone(),
        rust_url: rust_url(config, api, base),
        source_url: source_url(root, config, api),
    }
}

fn response_data(api: &Api, base: &str) -> Option<ResponseData> {
    let response = api.response.as_ref()?;
    let model = response.model.clone();
    let label = match &model {
        Some(model) if response.list => format!("{model}[]"),
        Some(model) => model.clone(),
        None if response.list => "serde_json::Value[]".into(),
        None => "serde_json::Value".into(),
    };
    Some(ResponseData {
        label,
        model: model.clone(),
        list: response.list,
        href: model.map(|model| format!("{base}api/structs/#{model}")),
    })
}

fn rust_url(config: &Config, api: &Api, base: &str) -> String {
    let module = api.module();
    let type_name = api.type_name();
    if config.rustdoc_external() {
        format!(
            "{}ncm_api/generated/{module}/struct.{type_name}.html",
            config.rustdoc.url.replace("{crate}", "ncm-api")
        )
    } else {
        format!("{base}rustdoc/ncm_api/generated/{module}/struct.{type_name}.html")
    }
}

fn source_url(root: &Path, config: &Config, api: &Api) -> String {
    let path = root.join(format!("docs/api/{}.md", api.category()));
    let line = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| {
            let needle = format!("## `{}", api.id);
            text.lines()
                .position(|line| line.trim_start().starts_with(&needle))
                .map(|index| index + 1)
        })
        .unwrap_or(1);
    format!(
        "{}/blob/main/docs/api/{}.md#L{line}",
        config.repo,
        api.category()
    )
}

fn default_label(value: &Option<serde_json::Value>) -> Option<String> {
    value.as_ref().map(|value| match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    })
}

fn type_view(raw: &str, base: &str) -> (String, Option<String>) {
    match raw {
        "u64" => ("number".into(), None),
        "string" => ("string".into(), None),
        "bool" => ("boolean".into(), None),
        "json" => ("json".into(), None),
        "u64_list" => ("number[]".into(), None),
        "string_list" => ("string[]".into(), None),
        other => match other.strip_prefix("enum:") {
            Some(name) => (name.into(), Some(format!("{base}api/enums/#{name}"))),
            None => (other.into(), None),
        },
    }
}

/// Render a struct field type and, for documented types, the page it links to.
fn field_type_view(ty: &Ty, base: &str) -> (String, Option<String>) {
    match ty {
        Ty::U64 => ("number".into(), None),
        Ty::String => ("string".into(), None),
        Ty::Bool => ("boolean".into(), None),
        Ty::Json => ("json".into(), None),
        Ty::U64List => ("number[]".into(), None),
        Ty::StringList => ("string[]".into(), None),
        Ty::Enum(name) => (name.clone(), Some(format!("{base}api/enums/#{name}"))),
        Ty::Model(name) => (name.clone(), Some(format!("{base}api/structs/#{name}"))),
        Ty::ModelList(name) => (
            format!("{name}[]"),
            Some(format!("{base}api/structs/#{name}")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_fields_link_documented_types() {
        assert_eq!(
            field_type_view(&Ty::Model("Album".into()), "/"),
            ("Album".into(), Some("/api/structs/#Album".into()))
        );
        assert_eq!(
            field_type_view(&Ty::ModelList("Song".into()), "/docs/"),
            ("Song[]".into(), Some("/docs/api/structs/#Song".into()))
        );
        assert_eq!(
            field_type_view(&Ty::Enum("Level".into()), "/"),
            ("Level".into(), Some("/api/enums/#Level".into()))
        );
        assert_eq!(field_type_view(&Ty::U64, "/"), ("number".into(), None));
    }
}
