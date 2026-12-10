use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug)]
pub struct Spec {
    pub enums: BTreeMap<String, EnumDef>,
    pub model: Vec<Model>,
    pub api: Vec<Api>,
}

/// Load the split spec:
///
/// ```text
/// docs/api/<category>.md   hand-written API pages (one `## ` section per API)
/// docs/api/enums.md        enums
/// docs/api/structs.md      response structs
/// ```
///
/// Files are read in filename order; APIs keep their in-file order so generated
/// output is deterministic regardless of directory iteration order.
pub fn load(root: &Path) -> Result<Spec, String> {
    let dir = root.join("docs/api");
    let (enums, model) = crate::docs::load_types(&dir)?;
    let api = crate::docs::load(&dir)?;
    Ok(Spec { enums, model, api })
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub doc: Option<String>,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub wire: String,
    pub name: String,
    pub doc: Option<String>,
}

#[derive(Debug)]
pub struct Model {
    pub name: String,
    pub doc: Option<String>,
    pub fields: Vec<ModelField>,
}

#[derive(Debug, Clone)]
pub struct ModelField {
    pub name: String,
    pub wire: Option<String>,
    pub ty: Ty,
    pub optional: bool,
    pub doc: Option<String>,
}

impl ModelField {
    pub fn wire_name(&self) -> &str {
        self.wire.as_deref().unwrap_or(&self.name)
    }

    pub fn rust_type(&self) -> String {
        if self.optional {
            format!("Option<{}>", self.ty.rust_type())
        } else {
            self.ty.rust_type()
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Api {
    pub id: String,
    pub path: String,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    pub envelope: String,
    #[serde(default)]
    pub auth: Option<String>,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub doc: Option<String>,

    #[serde(default)]
    pub anti_cheat: Option<String>,
    /// Whether the call is safe to retry. Defaults to true.
    #[serde(default)]
    pub idempotent: Option<bool>,
    #[serde(default)]
    pub param: Vec<Param>,
    #[serde(default)]
    pub response: Option<Response>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    /// Our name; becomes the Rust field/setter (snake_cased).
    pub name: String,
    /// NCM's name on the wire. Defaults to `name` when omitted.
    #[serde(default)]
    pub wire: Option<String>,
    pub ty: String,
    /// How the value is serialized: `scalar` / `csv` / `json_array`.
    #[serde(default)]
    pub encoding: Option<String>,
    #[serde(default)]
    pub required: bool,
    /// Literal value sent when an optional parameter is not set.
    #[serde(default)]
    pub default: Option<String>,
    #[serde(default)]
    pub doc: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub list: bool,
}

impl Param {
    pub fn wire_name(&self) -> &str {
        self.wire.as_deref().unwrap_or(&self.name)
    }
}

impl Api {
    pub fn category(&self) -> &str {
        self.category
            .as_deref()
            .unwrap_or_else(|| self.id.split('.').next().unwrap_or("misc"))
    }

    pub fn module(&self) -> String {
        self.id.replace('.', "_")
    }

    pub fn type_name(&self) -> String {
        to_pascal(&self.id)
    }

    pub fn method(&self) -> &str {
        self.method.as_deref().unwrap_or("POST")
    }

    pub fn kind(&self) -> &str {
        self.kind.as_deref().unwrap_or("json")
    }

    pub fn auth(&self) -> &str {
        self.auth.as_deref().unwrap_or("unknown")
    }

    pub fn response_type(&self) -> String {
        if self.kind() == "redirect" {
            return "String".to_string();
        }
        match &self.response {
            Some(response) => {
                let model = response
                    .model
                    .clone()
                    .unwrap_or_else(|| "serde_json::Value".to_string());
                if response.list {
                    format!("Vec<{model}>")
                } else {
                    model
                }
            }
            None => "serde_json::Value".to_string(),
        }
    }

    pub fn typed_params(&self) -> Result<Vec<(Param, Encoding, Ty)>, String> {
        self.param
            .iter()
            .map(|param| {
                let ty = Ty::parse(&param.ty)?;
                let encoding = Encoding::parse(param.encoding.as_deref(), &ty)?;
                Ok((clone_param(param), encoding, ty))
            })
            .collect()
    }
}

fn clone_param(param: &Param) -> Param {
    Param {
        name: param.name.clone(),
        wire: param.wire.clone(),
        ty: param.ty.clone(),
        encoding: param.encoding.clone(),
        required: param.required,
        default: param.default.clone(),
        doc: param.doc.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ty {
    U64,
    String,
    Bool,
    Json,
    U64List,
    StringList,
    Enum(String),
}

impl Ty {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "u64" => Ok(Ty::U64),
            "string" => Ok(Ty::String),
            "bool" => Ok(Ty::Bool),
            "json" => Ok(Ty::Json),
            "u64_list" => Ok(Ty::U64List),
            "string_list" => Ok(Ty::StringList),
            other => match other.strip_prefix("enum:") {
                Some(name) => Ok(Ty::Enum(name.to_string())),
                None => Err(format!("unknown param type {other:?}")),
            },
        }
    }

    pub fn rust_type(&self) -> String {
        match self {
            Ty::U64 => "u64".into(),
            Ty::String => "String".into(),
            Ty::Bool => "bool".into(),
            Ty::Json => "serde_json::Value".into(),
            Ty::U64List => "Vec<u64>".into(),
            Ty::StringList => "Vec<String>".into(),
            Ty::Enum(name) => name.clone(),
        }
    }

    pub fn is_list(&self) -> bool {
        matches!(self, Ty::U64List | Ty::StringList)
    }

    pub fn element_type(&self) -> Option<&'static str> {
        match self {
            Ty::U64List => Some("u64"),
            Ty::StringList => Some("String"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Scalar,
    Csv,
    JsonArray,
}

impl Encoding {
    pub fn parse(raw: Option<&str>, ty: &Ty) -> Result<Self, String> {
        let default = if ty.is_list() {
            Encoding::Csv
        } else {
            Encoding::Scalar
        };
        match raw {
            None => Ok(default),
            Some("scalar") => Ok(Encoding::Scalar),
            Some("csv") => Ok(Encoding::Csv),
            Some("json_array") => Ok(Encoding::JsonArray),
            Some(other) => Err(format!("unknown encoding {other:?}")),
        }
    }
}

impl Spec {
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = std::collections::BTreeSet::new();
        for api in &self.api {
            if !ids.insert(api.id.as_str()) {
                return Err(format!("duplicate api id: {}", api.id));
            }
        }
        for api in &self.api {
            if !api.path.starts_with("/api/") {
                return Err(format!(
                    "{}: path must start with /api/, got {:?}",
                    api.id, api.path
                ));
            }
            match api.kind() {
                "json" | "redirect" => {}
                other => {
                    return Err(format!(
                        "{}: unsupported kind {other:?} (expected json or redirect)",
                        api.id
                    ));
                }
            }
            if let Some(auth) = &api.auth {
                if !["anonymous", "authenticated", "unknown"].contains(&auth.as_str()) {
                    return Err(format!(
                        "{}: unknown auth {auth:?} (expected anonymous, authenticated or unknown)",
                        api.id
                    ));
                }
            }
            if let Some(version) = &api.anti_cheat {
                if !["none", "v2", "v3"].contains(&version.as_str()) {
                    return Err(format!(
                        "{}: unknown anti_cheat {version:?} (expected none, v2 or v3)",
                        api.id
                    ));
                }
            }
            if api.platforms.is_empty() {
                return Err(format!("{}: platforms must not be empty", api.id));
            }
            for platform in &api.platforms {
                if !["pc", "android", "web"].contains(&platform.as_str()) {
                    return Err(format!("{}: unknown platform {platform}", api.id));
                }
            }
            api.typed_params()?;
            let mut seen = std::collections::BTreeSet::new();
            for param in &api.param {
                let ty = Ty::parse(&param.ty)?;
                if let Ty::Enum(name) = &ty {
                    if !self.enums.contains_key(name) {
                        return Err(format!("{}: unknown enum {name}", api.id));
                    }
                }
                if param.wire.as_deref() == Some("") {
                    return Err(format!(
                        "{}: param {} has empty wire name",
                        api.id, param.name
                    ));
                }
                let rust_name = to_snake(&param.name);
                if !seen.insert(rust_name.clone()) {
                    return Err(format!(
                        "{}: duplicate param name after snake_case: {rust_name}",
                        api.id
                    ));
                }
            }
        }
        for model in &self.model {
            for field in &model.fields {
                if let Ty::Enum(name) = &field.ty {
                    if !self.enums.contains_key(name) {
                        return Err(format!(
                            "model {}: field {} references unknown enum {name}",
                            model.name, field.name
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn to_snake(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    for (index, ch) in input.chars().enumerate() {
        if ch.is_uppercase() {
            if index != 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else if ch == '-' || ch == '.' || ch == ' ' {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if is_keyword(&out) {
        out.push('_');
    }
    out
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "async"
            | "await"
            | "dyn"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "try"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
    )
}

pub fn to_pascal(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for part in input.split(['.', '_', '-', ' ']) {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}
