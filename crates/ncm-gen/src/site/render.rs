//! Renders the static site: docs tree, API reference, rustdoc landing page.

use std::path::{Path, PathBuf};

use askama::Template;

use super::config::Config;
use super::markdown::{self, Heading, LinkCtx};
use super::nav::{self, NavItem};
use crate::ir::{Api, EnumDef, Model, Spec, Ty};

#[derive(Clone)]
pub struct SiteInfo {
    pub title: String,
    pub lang: String,
    pub repo: String,
}

#[derive(Clone)]
pub struct Page {
    pub site: SiteInfo,
    pub base: String,
    pub title: String,
    pub description: String,
    pub has_description: bool,
    pub nav: Vec<NavItem>,
    pub toc: Vec<Heading>,
    pub crumbs: Vec<Crumb>,
    pub has_nav: bool,
    pub has_toc: bool,
    pub has_crumbs: bool,
    pub layout_class: String,
    pub is_home: bool,
    pub is_docs: bool,
    pub is_api: bool,
    pub is_rustdoc: bool,
    pub rustdoc_href: String,
}

#[derive(Clone)]
pub struct Crumb {
    pub label: String,
    pub href: String,
    pub last: bool,
}

pub struct Card {
    pub title: String,
    pub href: String,
    pub summary: String,
}

pub struct CategoryCard {
    pub name: String,
    pub href: String,
    pub count: usize,
    pub summary: String,
    pub ids: Vec<String>,
}

pub struct ApiView {
    pub id: String,
    pub method: String,
    pub path: String,
    pub envelope: String,
    pub platforms: Vec<String>,
    pub auth_label: String,
    pub not_idempotent: bool,
    pub anti_cheat: String,
    pub has_anti_cheat: bool,
    pub alias: String,
    pub has_alias: bool,
    pub doc_html: String,
    pub has_doc: bool,
    pub params: Vec<ParamView>,
    pub has_params: bool,
    pub returns_label: String,
    pub returns_href: String,
    pub has_returns_href: bool,
    pub rust_href: String,
    pub source_href: String,
}

pub struct ParamView {
    pub name: String,
    pub wire: String,
    pub has_wire: bool,
    pub type_label: String,
    pub type_href: String,
    pub has_type_href: bool,
    pub required_label: String,
    pub default: String,
    pub has_default: bool,
    pub encoding: String,
    pub has_encoding: bool,
    pub doc_html: String,
}

pub struct VariantView {
    pub wire: String,
    pub name: String,
    pub doc: String,
    pub has_doc: bool,
}

pub struct EnumView {
    pub name: String,
    pub doc: String,
    pub has_doc: bool,
    pub variants: Vec<VariantView>,
}

pub struct FieldView {
    pub name: String,
    pub wire: String,
    pub has_wire: bool,
    pub ty: String,
    pub optional_label: String,
    pub doc_html: String,
}

pub struct StructView {
    pub name: String,
    pub doc: String,
    pub has_doc: bool,
    pub fields: Vec<FieldView>,
}

pub struct CrateView {
    pub name: String,
    pub href: String,
    pub description: String,
}

struct SearchEntry {
    kind: &'static str,
    title: String,
    url: String,
    text: String,
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTpl {
    page: Page,
}

#[derive(Template)]
#[template(path = "docs_index.html")]
struct DocsIndexTpl {
    page: Page,
    body: String,
    cards: Vec<Card>,
}

#[derive(Template)]
#[template(path = "docs_page.html")]
struct DocsPageTpl {
    page: Page,
    body: String,
}

#[derive(Template)]
#[template(path = "api_index.html")]
struct ApiIndexTpl {
    page: Page,
    categories: Vec<CategoryCard>,
}

#[derive(Template)]
#[template(path = "api_category.html")]
struct ApiCategoryTpl {
    page: Page,
    category: String,
    category_doc: String,
    has_category_doc: bool,
    apis: Vec<ApiView>,
}

#[derive(Template)]
#[template(path = "enums.html")]
struct EnumsTpl {
    page: Page,
    enums: Vec<EnumView>,
}

#[derive(Template)]
#[template(path = "structs.html")]
struct StructsTpl {
    page: Page,
    structs: Vec<StructView>,
}

#[derive(Template)]
#[template(path = "rustdoc_index.html")]
struct RustdocTpl {
    page: Page,
    crates: Vec<CrateView>,
    external: bool,
}

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundTpl {
    page: Page,
    external: bool,
}

const CRATES: &[(&str, &str, &str)] = &[
    (
        "ncm-api",
        "ncm_api",
        "由 docs/ 生成的类型化 builder 与响应类型",
    ),
    ("ncm-core", "ncm_core", "信封、会话、重试与错误归一化"),
    ("ncm-flows", "ncm_flows", "多步流程与会话参数派生"),
    ("ncm-crypto", "ncm_crypto", "加解密、编解码与凭据派生"),
    (
        "ncm-transport-reqwest",
        "ncm_transport_reqwest",
        "reqwest/rustls 传输适配",
    ),
];

pub struct Build<'a> {
    root: &'a Path,
    config: &'a Config,
    spec: &'a Spec,
    docs: &'a nav::Docs,
    rustdoc_dir: &'a Path,
    out: PathBuf,
    base: String,
    search: Vec<SearchEntry>,
    urls: Vec<String>,
}

impl<'a> Build<'a> {
    pub fn new(
        root: &'a Path,
        config: &'a Config,
        spec: &'a Spec,
        docs: &'a nav::Docs,
        rustdoc_dir: &'a Path,
        out: PathBuf,
        base: String,
    ) -> Self {
        Self {
            root,
            config,
            spec,
            docs,
            rustdoc_dir,
            out,
            base,
            search: Vec::new(),
            urls: Vec::new(),
        }
    }

    pub fn run(mut self) -> Result<usize, String> {
        std::fs::create_dir_all(&self.out)
            .map_err(|error| format!("mkdir {}: {error}", self.out.display()))?;
        self.copy_assets()?;
        self.copy_docs_assets()?;
        self.copy_openapi()?;
        self.docs_pages()?;
        self.docs_index()?;
        self.api_pages()?;
        self.rustdoc()?;
        self.home()?;
        self.not_found()?;
        self.search_index()?;
        self.sitemap()?;
        Ok(self.urls.len())
    }

    fn site_info(&self) -> SiteInfo {
        SiteInfo {
            title: self.config.title.clone(),
            lang: self.config.lang.clone(),
            repo: self.config.repo.clone(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn page(
        &self,
        title: &str,
        description: &str,
        section: &str,
        nav: Vec<NavItem>,
        toc: Vec<Heading>,
        crumbs: Vec<Crumb>,
    ) -> Page {
        Page {
            site: self.site_info(),
            base: self.base.clone(),
            title: title.to_owned(),
            description: description.to_owned(),
            has_description: !description.is_empty(),
            has_nav: !nav.is_empty(),
            has_toc: !toc.is_empty(),
            has_crumbs: !crumbs.is_empty(),
            layout_class: match (!nav.is_empty(), !toc.is_empty()) {
                (true, true) => "layout-3",
                (true, false) => "layout-2-left",
                (false, true) => "layout-2-right",
                (false, false) => "layout-plain",
            }
            .into(),
            nav,
            toc,
            crumbs,
            is_home: section == "home",
            is_docs: section == "docs",
            is_api: section == "api",
            is_rustdoc: section == "rustdoc",
            rustdoc_href: format!("{}rustdoc/", self.base),
        }
    }

    fn write_page(&mut self, url: &str, html: String) -> Result<(), String> {
        let relative = if url == "/" {
            "index.html".to_owned()
        } else {
            format!("{}/index.html", url.trim_matches('/'))
        };
        let path = nav::write_path(&self.out, &relative)?;
        std::fs::write(&path, html)
            .map_err(|error| format!("write {}: {error}", path.display()))?;
        self.urls.push(url.to_owned());
        Ok(())
    }

    fn copy_assets(&self) -> Result<(), String> {
        copy_dir(&self.root.join("site/assets"), &self.out.join("assets"))
    }

    fn copy_docs_assets(&self) -> Result<(), String> {
        for relative in nav::assets(self.root, self.config)? {
            let from = self.root.join("docs").join(&relative);
            let to = self.out.join("docs").join(&relative);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("mkdir {}: {error}", parent.display()))?;
            }
            std::fs::copy(&from, &to)
                .map_err(|error| format!("copy {} to {}: {error}", from.display(), to.display()))?;
        }
        Ok(())
    }

    fn copy_openapi(&self) -> Result<(), String> {
        let from = self.root.join("openapi/openapi.json");
        let to = self.out.join("api/openapi.json");
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("mkdir {}: {error}", parent.display()))?;
        }
        std::fs::copy(&from, &to)
            .map_err(|error| format!("copy {} to {}: {error}", from.display(), to.display()))?;
        Ok(())
    }

    fn docs_pages(&mut self) -> Result<(), String> {
        for doc in &self.docs.pages {
            let text = std::fs::read_to_string(self.root.join(&doc.source))
                .map_err(|error| format!("read {}: {error}", doc.source))?;
            let ctx = LinkCtx {
                base: &self.base,
                repo: &self.config.repo,
                root: self.root,
                source: &doc.source,
                pages: &self.docs.by_source,
            };
            let rendered = markdown::render(&text, &ctx)?;
            let nav = nav::nav(
                &self.docs.pages,
                &self.config.group_titles,
                &self.base,
                &doc.url,
            );
            let page = self.page(
                &doc.title,
                &rendered.summary,
                "docs",
                nav,
                rendered.headings.clone(),
                crumbs(vec![
                    ("首页", self.base.clone()),
                    ("文档", format!("{}docs/", self.base)),
                    (doc.title.as_str(), nav::join(&self.base, &doc.url)),
                ]),
            );
            let html = DocsPageTpl {
                page,
                body: rendered.body,
            }
            .render()
            .map_err(|error| format!("{}: render: {error}", doc.source))?;
            self.write_page(&doc.url, html)?;
            self.search.push(SearchEntry {
                kind: "docs",
                title: doc.title.clone(),
                url: nav::join(&self.base, &doc.url),
                text: format!("{} {}", rendered.summary, headings_text(&rendered.headings)),
            });
        }
        Ok(())
    }

    fn docs_index(&mut self) -> Result<(), String> {
        let source = "README.md";
        let text = std::fs::read_to_string(self.root.join(source))
            .map_err(|error| format!("read {source}: {error}"))?;
        let ctx = LinkCtx {
            base: &self.base,
            repo: &self.config.repo,
            root: self.root,
            source,
            pages: &self.docs.by_source,
        };
        let rendered = markdown::render(&text, &ctx)?;
        let cards = self
            .docs
            .pages
            .iter()
            .map(|doc| Card {
                title: doc.title.clone(),
                href: nav::join(&self.base, &doc.url),
                summary: doc.summary.clone(),
            })
            .collect();
        let nav = nav::nav(
            &self.docs.pages,
            &self.config.group_titles,
            &self.base,
            &format!("{}docs/", self.base),
        );
        let page = self.page(
            "文档",
            "安装、快速开始、协议与贡献指南。",
            "docs",
            nav,
            rendered.headings.clone(),
            crumbs(vec![
                ("首页", self.base.clone()),
                ("文档", format!("{}docs/", self.base)),
            ]),
        );
        let html = DocsIndexTpl {
            page,
            body: rendered.body,
            cards,
        }
        .render()
        .map_err(|error| format!("docs index: render: {error}"))?;
        self.write_page("/docs/", html)?;
        self.search.push(SearchEntry {
            kind: "docs",
            title: "文档总览".into(),
            url: format!("{}docs/", self.base),
            text: format!(
                "安装 快速开始 {} {}",
                rendered.summary,
                headings_text(&rendered.headings)
            ),
        });
        Ok(())
    }

    fn api_nav(&self, current: &str) -> Vec<NavItem> {
        let link = |title: &str, url: String| NavItem {
            title: title.to_owned(),
            active: url == current,
            href: url,
            depth: 0,
            group: false,
        };
        let mut items = vec![link("接口索引", format!("{}api/", self.base))];
        let spec = self.spec;
        for (name, _) in categories(spec) {
            items.push(link(&name, format!("{}api/{name}/", self.base)));
        }
        items.push(link("枚举", format!("{}api/enums/", self.base)));
        items.push(link("结构", format!("{}api/structs/", self.base)));
        items
    }

    fn api_pages(&mut self) -> Result<(), String> {
        let spec = self.spec;
        let categories = categories(spec);

        let mut cards = Vec::new();
        for (name, apis) in &categories {
            let summary = self.category_summary(name);
            cards.push(CategoryCard {
                name: name.clone(),
                href: format!("{}api/{name}/", self.base),
                count: apis.len(),
                summary,
                ids: apis.iter().map(|api| api.id.clone()).collect(),
            });
        }
        let page = self.page(
            "接口参考",
            "每个接口的信封、平台、鉴权、参数与返回类型。",
            "api",
            self.api_nav(&format!("{}api/", self.base)),
            Vec::new(),
            crumbs(vec![
                ("首页", self.base.clone()),
                ("接口参考", format!("{}api/", self.base)),
            ]),
        );
        let html = ApiIndexTpl {
            page,
            categories: cards,
        }
        .render()
        .map_err(|error| format!("api index: render: {error}"))?;
        self.write_page("/api/", html)?;
        self.search.push(SearchEntry {
            kind: "api",
            title: "接口索引".into(),
            url: format!("{}api/", self.base),
            text: self
                .spec
                .api
                .iter()
                .map(|api| api.id.clone())
                .collect::<Vec<_>>()
                .join(" "),
        });

        for (name, apis) in &categories {
            let summary = self.category_summary(name);
            let category_doc = if summary.is_empty() {
                String::new()
            } else {
                markdown::block_html(&summary)
            };
            let views: Vec<ApiView> = apis.iter().map(|api| self.api_view(api)).collect();
            let toc = apis
                .iter()
                .map(|api| Heading {
                    level: 2,
                    id: api.id.clone(),
                    title: api.id.clone(),
                })
                .collect();
            let page = self.page(
                name,
                &summary,
                "api",
                self.api_nav(&format!("{}api/{name}/", self.base)),
                toc,
                crumbs(vec![
                    ("首页", self.base.clone()),
                    ("接口参考", format!("{}api/", self.base)),
                    (name.as_str(), format!("{}api/{name}/", self.base)),
                ]),
            );
            let html = ApiCategoryTpl {
                page,
                category: name.clone(),
                category_doc,
                has_category_doc: !summary.is_empty(),
                apis: views,
            }
            .render()
            .map_err(|error| format!("api {name}: render: {error}"))?;
            self.write_page(&format!("/api/{name}/"), html)?;
            for api in apis {
                self.search.push(SearchEntry {
                    kind: "api",
                    title: api.id.clone(),
                    url: format!("{}api/{name}/#{}", self.base, api.id),
                    text: format!(
                        "{} {} {}",
                        api.doc.clone().unwrap_or_default(),
                        api.method(),
                        api.param
                            .iter()
                            .map(|param| param.name.clone())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                });
            }
        }

        self.enums_page()?;
        self.structs_page()?;
        Ok(())
    }

    fn category_summary(&self, category: &str) -> String {
        let path = self.root.join(format!("docs/api/{category}.md"));
        match std::fs::read_to_string(path) {
            Ok(text) => markdown::summary(&text),
            Err(_) => String::new(),
        }
    }

    fn api_view(&self, api: &Api) -> ApiView {
        let params = api
            .param
            .iter()
            .map(|param| self.param_view(param))
            .collect::<Vec<_>>();
        let (returns_label, returns_href) = self.returns(api);
        let has_returns_href = !returns_href.is_empty();
        let module = api.module();
        let type_name = api.type_name();
        let rust_href = if self.config.rustdoc_external() {
            format!(
                "{}ncm_api/generated/{module}/struct.{type_name}.html",
                self.config.rustdoc.url.replace("{crate}", "ncm-api")
            )
        } else {
            format!(
                "{}rustdoc/ncm_api/generated/{module}/struct.{type_name}.html",
                self.base
            )
        };
        let source_href = format!(
            "{}/blob/main/docs/api/{}.md#L{}",
            self.config.repo,
            api.category(),
            source_line(self.root, api.category(), &api.id)
        );
        ApiView {
            id: api.id.clone(),
            method: api.method().to_owned(),
            path: api.path.clone(),
            envelope: api.envelope.clone(),
            platforms: api.platforms.clone(),
            auth_label: match api.auth() {
                "anonymous" => "匿名",
                "authenticated" => "需登录",
                _ => "未确认",
            }
            .into(),
            not_idempotent: api.idempotent == Some(false),
            anti_cheat: api.anti_cheat.clone().unwrap_or_default(),
            has_anti_cheat: api.anti_cheat.is_some(),
            alias: api.alias.clone().unwrap_or_default(),
            has_alias: api.alias.is_some(),
            doc_html: api
                .doc
                .as_deref()
                .map(markdown::block_html)
                .unwrap_or_default(),
            has_doc: api.doc.is_some(),
            has_params: !params.is_empty(),
            params,
            returns_label,
            returns_href,
            has_returns_href,
            rust_href,
            source_href,
        }
    }

    fn returns(&self, api: &Api) -> (String, String) {
        if api.kind() == "redirect" {
            return ("String".into(), String::new());
        }
        match &api.response {
            Some(response) => {
                let model = response
                    .model
                    .clone()
                    .unwrap_or_else(|| "serde_json::Value".into());
                let label = if response.list {
                    format!("{model}[]")
                } else {
                    model.clone()
                };
                let href = if response.model.is_some() {
                    format!("{}api/structs/#{model}", self.base)
                } else {
                    String::new()
                };
                (label, href)
            }
            None => ("serde_json::Value".into(), String::new()),
        }
    }

    fn param_view(&self, param: &crate::ir::Param) -> ParamView {
        let wire = param.wire_name().to_owned();
        let (type_label, type_href) = type_view(&param.ty, &self.base);
        ParamView {
            name: param.name.clone(),
            has_wire: wire != param.name,
            wire,
            has_type_href: !type_href.is_empty(),
            type_label,
            type_href,
            required_label: if param.required { "必填" } else { "可选" }.into(),
            default: param.default.clone().unwrap_or_default(),
            has_default: param.default.is_some(),
            encoding: match param.encoding.as_deref() {
                Some("csv") => "csv",
                Some("json_array") => "json array",
                _ => "",
            }
            .into(),
            has_encoding: matches!(param.encoding.as_deref(), Some("csv" | "json_array")),
            doc_html: param
                .doc
                .as_deref()
                .map(markdown::inline_html)
                .unwrap_or_default(),
        }
    }

    fn enums_page(&mut self) -> Result<(), String> {
        let enums: Vec<EnumView> = self.spec.enums.values().map(enum_view).collect();
        let toc = self
            .spec
            .enums
            .values()
            .map(|def| Heading {
                level: 2,
                id: def.name.clone(),
                title: def.name.clone(),
            })
            .collect();
        let page = self.page(
            "枚举",
            "共享的字符串枚举与它们的 wire 取值。",
            "api",
            self.api_nav(&format!("{}api/enums/", self.base)),
            toc,
            crumbs(vec![
                ("首页", self.base.clone()),
                ("接口参考", format!("{}api/", self.base)),
                ("枚举", format!("{}api/enums/", self.base)),
            ]),
        );
        let html = EnumsTpl { page, enums }
            .render()
            .map_err(|error| format!("enums: render: {error}"))?;
        self.write_page("/api/enums/", html)?;
        for name in self.spec.enums.keys() {
            self.search.push(SearchEntry {
                kind: "type",
                title: name.clone(),
                url: format!("{}api/enums/#{name}", self.base),
                text: "枚举".into(),
            });
        }
        Ok(())
    }

    fn structs_page(&mut self) -> Result<(), String> {
        let structs: Vec<StructView> = self.spec.model.iter().map(struct_view).collect();
        let toc = self
            .spec
            .model
            .iter()
            .map(|model| Heading {
                level: 2,
                id: model.name.clone(),
                title: model.name.clone(),
            })
            .collect();
        let page = self.page(
            "响应结构",
            "接口返回的共享响应类型。",
            "api",
            self.api_nav(&format!("{}api/structs/", self.base)),
            toc,
            crumbs(vec![
                ("首页", self.base.clone()),
                ("接口参考", format!("{}api/", self.base)),
                ("响应结构", format!("{}api/structs/", self.base)),
            ]),
        );
        let html = StructsTpl { page, structs }
            .render()
            .map_err(|error| format!("structs: render: {error}"))?;
        self.write_page("/api/structs/", html)?;
        for model in &self.spec.model {
            self.search.push(SearchEntry {
                kind: "type",
                title: model.name.clone(),
                url: format!("{}api/structs/#{}", self.base, model.name),
                text: model.doc.clone().unwrap_or_default(),
            });
        }
        Ok(())
    }

    fn rustdoc(&mut self) -> Result<(), String> {
        let external = self.config.rustdoc_external();
        if !external {
            if !self.rustdoc_dir.is_dir() {
                return Err(format!(
                    "{} is missing; run `cargo doc --locked --no-deps --all-features -p ncm-api -p ncm-core -p ncm-flows -p ncm-crypto -p ncm-transport-reqwest` first",
                    self.rustdoc_dir.display()
                ));
            }
            let target = self.out.join("rustdoc");
            copy_dir(self.rustdoc_dir, &target)?;
            prune_rustdoc(&target)?;
        }

        let crates: Vec<CrateView> = CRATES
            .iter()
            .map(|(package, module, description)| CrateView {
                name: (*package).to_owned(),
                href: if external {
                    format!(
                        "{}{module}/",
                        self.config.rustdoc.url.replace("{crate}", package)
                    )
                } else {
                    format!("{}rustdoc/{module}/", self.base)
                },
                description: (*description).to_owned(),
            })
            .collect();
        let page = self.page(
            "Rust API",
            "公开 crate 的 rustdoc 文档。",
            "rustdoc",
            Vec::new(),
            Vec::new(),
            crumbs(vec![
                ("首页", self.base.clone()),
                ("Rust API", format!("{}rustdoc/", self.base)),
            ]),
        );
        let html = RustdocTpl {
            page,
            crates,
            external,
        }
        .render()
        .map_err(|error| format!("rustdoc index: render: {error}"))?;
        self.write_page("/rustdoc/", html)
    }

    fn home(&mut self) -> Result<(), String> {
        let source = self.root.join(&self.config.home.source);
        if self.config.home.mode == "verbatim" {
            let html = std::fs::read_to_string(&source)
                .map_err(|error| format!("read {}: {error}", source.display()))?;
            self.write_page("/", html)?;
            return Ok(());
        }
        let page = self.page(
            "首页",
            "非官方、类型化的网易云音乐 API 客户端。",
            "home",
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        let html = HomeTpl { page }
            .render()
            .map_err(|error| format!("home: render: {error}"))?;
        self.write_page("/", html)
    }

    fn not_found(&mut self) -> Result<(), String> {
        let page = self.page("页面不存在", "", "", Vec::new(), Vec::new(), Vec::new());
        let html = NotFoundTpl {
            page,
            external: self.config.rustdoc_external(),
        }
        .render()
        .map_err(|error| format!("404: render: {error}"))?;
        let path = nav::write_path(&self.out, "404.html")?;
        std::fs::write(&path, html).map_err(|error| format!("write {}: {error}", path.display()))
    }

    fn search_index(&self) -> Result<(), String> {
        let entries: Vec<serde_json::Value> = self
            .search
            .iter()
            .map(|entry| {
                serde_json::json!({
                    "kind": entry.kind,
                    "title": entry.title,
                    "url": entry.url,
                    "text": entry.text,
                })
            })
            .collect();
        let json = serde_json::to_string(&entries)
            .map_err(|error| format!("serialize search index: {error}"))?;
        let path = nav::write_path(&self.out, "search-index.json")?;
        std::fs::write(&path, json).map_err(|error| format!("write {}: {error}", path.display()))
    }

    fn sitemap(&self) -> Result<(), String> {
        if self.config.origin.trim().is_empty() {
            return Ok(());
        }
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for url in &self.urls {
            xml.push_str(&format!("  <url><loc>{}</loc></url>\n", self.absolute(url)));
        }
        xml.push_str("</urlset>\n");
        let path = nav::write_path(&self.out, "sitemap.xml")?;
        std::fs::write(&path, xml).map_err(|error| format!("write {}: {error}", path.display()))?;

        let robots = format!(
            "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
            self.absolute("/").trim_end_matches('/')
        );
        let path = nav::write_path(&self.out, "robots.txt")?;
        std::fs::write(&path, robots).map_err(|error| format!("write {}: {error}", path.display()))
    }

    fn absolute(&self, url: &str) -> String {
        let origin = self.config.origin.trim_end_matches('/');
        let base = self.base.trim_end_matches('/');
        format!("{origin}{base}{url}")
    }
}

fn headings_text(headings: &[Heading]) -> String {
    headings
        .iter()
        .map(|heading| heading.title.clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn crumbs(items: Vec<(&str, String)>) -> Vec<Crumb> {
    let last = items.len().saturating_sub(1);
    items
        .into_iter()
        .enumerate()
        .map(|(index, (label, href))| Crumb {
            label: label.to_owned(),
            href: if index == last { String::new() } else { href },
            last: index == last,
        })
        .collect()
}

fn categories(spec: &Spec) -> Vec<(String, Vec<&Api>)> {
    let mut out: Vec<(String, Vec<&Api>)> = Vec::new();
    for api in &spec.api {
        let name = api.category().to_owned();
        match out.iter_mut().find(|(category, _)| *category == name) {
            Some((_, apis)) => apis.push(api),
            None => out.push((name, vec![api])),
        }
    }
    out
}

fn type_view(raw: &str, base: &str) -> (String, String) {
    match raw {
        "u64" => ("number".into(), String::new()),
        "string" => ("string".into(), String::new()),
        "bool" => ("boolean".into(), String::new()),
        "json" => ("json".into(), String::new()),
        "u64_list" => ("number[]".into(), String::new()),
        "string_list" => ("string[]".into(), String::new()),
        other => match other.strip_prefix("enum:") {
            Some(name) => (name.into(), format!("{base}api/enums/#{name}")),
            None => (other.into(), String::new()),
        },
    }
}

fn ty_label(ty: &Ty) -> String {
    match ty {
        Ty::U64 => "number".into(),
        Ty::String => "string".into(),
        Ty::Bool => "boolean".into(),
        Ty::Json => "json".into(),
        Ty::U64List => "number[]".into(),
        Ty::StringList => "string[]".into(),
        Ty::Enum(name) => name.clone(),
    }
}

fn enum_view(def: &EnumDef) -> EnumView {
    EnumView {
        name: def.name.clone(),
        doc: def.doc.clone().unwrap_or_default(),
        has_doc: def.doc.is_some(),
        variants: def
            .variants
            .iter()
            .map(|variant| VariantView {
                wire: variant.wire.clone(),
                name: variant.name.clone(),
                doc: variant.doc.clone().unwrap_or_default(),
                has_doc: variant.doc.is_some(),
            })
            .collect(),
    }
}

fn struct_view(model: &Model) -> StructView {
    StructView {
        name: model.name.clone(),
        doc: model.doc.clone().unwrap_or_default(),
        has_doc: model.doc.is_some(),
        fields: model
            .fields
            .iter()
            .map(|field| FieldView {
                name: field.name.clone(),
                wire: field.wire.clone().unwrap_or_default(),
                has_wire: field.wire.is_some() && field.wire.as_deref() != Some(&field.name),
                ty: ty_label(&field.ty),
                optional_label: if field.optional { "可选" } else { "必填" }.into(),
                doc_html: field
                    .doc
                    .as_deref()
                    .map(markdown::inline_html)
                    .unwrap_or_default(),
            })
            .collect(),
    }
}

fn source_line(root: &Path, category: &str, id: &str) -> usize {
    let path = root.join(format!("docs/api/{category}.md"));
    let Ok(text) = std::fs::read_to_string(path) else {
        return 1;
    };
    let needle = format!("## `{id}");
    text.lines()
        .position(|line| line.trim_start().starts_with(&needle))
        .map(|index| index + 1)
        .unwrap_or(1)
}

/// Drop crates that `cargo doc` may have staged from an earlier workspace build
/// and rewrite the crate list used by rustdoc's picker.
fn prune_rustdoc(dir: &Path) -> Result<(), String> {
    let allowed: std::collections::BTreeSet<&str> =
        CRATES.iter().map(|(_, module, _)| *module).collect();
    let shared = ["src", "static.files", "trait.impl", "type.impl"];
    let entries =
        std::fs::read_dir(dir).map_err(|error| format!("read {}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("read {}: {error}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.path().is_dir()
            || allowed.contains(name.as_str())
            || shared.contains(&name.as_str())
        {
            continue;
        }
        std::fs::remove_dir_all(entry.path())
            .map_err(|error| format!("remove {}: {error}", entry.path().display()))?;
    }
    let src = dir.join("src");
    if src.is_dir() {
        let entries =
            std::fs::read_dir(&src).map_err(|error| format!("read {}: {error}", src.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("read {}: {error}", src.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() && !allowed.contains(name.as_str()) {
                std::fs::remove_dir_all(entry.path())
                    .map_err(|error| format!("remove {}: {error}", entry.path().display()))?;
            }
        }
    }

    let list = allowed
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(",");
    let crates_js = format!("window.ALL_CRATES = [{list}];\n");
    std::fs::write(dir.join("crates.js"), crates_js)
        .map_err(|error| format!("write crates.js: {error}"))?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    let entries = match std::fs::read_dir(from) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(format!("{} is missing", from.display()));
        }
        Err(error) => return Err(format!("read {}: {error}", from.display())),
    };
    if to.exists() {
        std::fs::remove_dir_all(to).map_err(|error| format!("remove {}: {error}", to.display()))?;
    }
    std::fs::create_dir_all(to).map_err(|error| format!("mkdir {}: {error}", to.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("read {}: {error}", from.display()))?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let source = entry.path();
        let target = to.join(&name);
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            std::fs::copy(&source, &target).map_err(|error| {
                format!("copy {} to {}: {error}", source.display(), target.display())
            })?;
        }
    }
    Ok(())
}
