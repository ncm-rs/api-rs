use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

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

/// Metadata for the local HTTP server that will expose the API.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Http {
    /// Route served by the local HTTP server; defaults to the upstream path.
    #[serde(default)]
    pub route: Option<String>,
    /// Method served by the local HTTP server; defaults to the upstream method.
    #[serde(default)]
    pub method: Option<String>,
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
    /// Official client platforms that call this endpoint, in priority order.
    /// The first entry is the client fingerprint the generated request emulates.
    /// Empty means unknown; the request then falls back to the `pc` fingerprint.
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub platform_override_when: Option<ConditionalPlatform>,
    #[serde(default)]
    pub user_agent_override_when: Option<ConditionalValue>,
    #[serde(default)]
    pub cookie_overrides_when: Option<ConditionalCookies>,
    #[serde(default)]
    pub host: Option<Host>,
    pub envelope: String,
    #[serde(default)]
    pub auth: Option<String>,
    /// Omitted when the API has no dedicated HTTP route.
    #[serde(default)]
    pub http: Option<Http>,
    #[serde(default)]
    pub summary: Option<String>,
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
    pub fixed_params: BTreeMap<String, Value>,
    #[serde(default)]
    pub response: Option<Response>,
    /// Examples extracted from `<details>` blocks whose summary mentions
    /// `Example` or `示例`.
    #[serde(default)]
    pub examples: Vec<Example>,
    /// Raw `<details>` blocks authored in the API page, in document order.
    #[serde(default)]
    pub details_html: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalPlatform {
    pub param: String,
    pub equals: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalCookies {
    pub param: String,
    pub equals: String,
    pub values: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Example {
    pub name: String,
    /// Markdown authored around the JSON fence inside the example block.
    #[serde(default)]
    pub description: Option<String>,
    pub value: Value,
}

#[derive(Debug, Clone, Copy, serde::Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Host {
    ClientLog,
    ClientLog3,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Param {
    /// Our name; becomes the Rust field/setter (snake_cased).
    pub name: String,
    /// NCM's name on the wire. Defaults to `name` when omitted.
    #[serde(default)]
    pub wire: Option<String>,
    #[serde(default)]
    pub wire_type: WireType,
    #[serde(default)]
    pub prefix_by: Option<PrefixBy>,
    pub ty: String,
    /// Wire encoding, including the item key for `json_object_array:<key>`.
    #[serde(default)]
    pub encoding: Option<String>,
    #[serde(default)]
    pub required: bool,
    /// Literal value sent when an optional parameter is not set.
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub default_on_falsy: bool,
    #[serde(default)]
    pub trim_nonempty: bool,
    /// Emit this wire parameter only when another input has the selected value.
    #[serde(default)]
    pub only_when: Option<WireCondition>,
    /// Force a wire value when another input has the selected value.
    #[serde(default)]
    pub override_when: Option<ConditionalValue>,
    #[serde(default)]
    pub doc: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireCondition {
    pub param: String,
    pub equals: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalValue {
    pub param: String,
    pub equals: String,
    pub value: Value,
}

impl WireCondition {
    fn validate(&self, api: &Api, enums: &BTreeMap<String, EnumDef>) -> Result<(), String> {
        let selector = api
            .param
            .iter()
            .find(|param| param.name == self.param)
            .ok_or_else(|| format!("unknown condition parameter {:?}", self.param))?;
        if !selector.required {
            return Err(format!(
                "condition parameter {:?} must be required",
                self.param
            ));
        }
        match Ty::parse(&selector.ty)? {
            Ty::String => Ok(()),
            Ty::Enum(name) => {
                let definition = enums
                    .get(&name)
                    .ok_or_else(|| format!("unknown enum {name}"))?;
                if definition
                    .variants
                    .iter()
                    .any(|variant| variant.wire == self.equals)
                {
                    Ok(())
                } else {
                    Err(format!(
                        "condition value {:?} is not a value of {name}",
                        self.equals
                    ))
                }
            }
            _ => Err("condition parameters must be required strings or enums".into()),
        }
    }
}

impl ConditionalPlatform {
    fn validate(&self, api: &Api, enums: &BTreeMap<String, EnumDef>) -> Result<(), String> {
        WireCondition {
            param: self.param.clone(),
            equals: self.equals.clone(),
        }
        .validate(api, enums)?;
        if !matches!(self.value.as_str(), "pc" | "android" | "web" | "osx") {
            return Err(format!("unknown platform override {:?}", self.value));
        }
        Ok(())
    }
}

impl ConditionalValue {
    fn validate(&self, api: &Api, enums: &BTreeMap<String, EnumDef>) -> Result<(), String> {
        WireCondition {
            param: self.param.clone(),
            equals: self.equals.clone(),
        }
        .validate(api, enums)?;
        if !self.value.is_string() {
            return Err("conditional user-agent override must be a string".into());
        }
        let value = self.value.as_str().unwrap();
        if value.is_empty() || value.contains(['\r', '\n']) {
            return Err("conditional user-agent override must be a non-empty header value".into());
        }
        Ok(())
    }
}

impl ConditionalCookies {
    fn validate(&self, api: &Api, enums: &BTreeMap<String, EnumDef>) -> Result<(), String> {
        WireCondition {
            param: self.param.clone(),
            equals: self.equals.clone(),
        }
        .validate(api, enums)?;
        if self.values.is_empty()
            || self.values.iter().any(|(name, value)| {
                name.is_empty()
                    || !name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
                    || value.contains([';', '\r', '\n'])
            })
        {
            return Err("conditional cookie overrides must contain valid names and values".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefixBy {
    pub selector: String,
    pub prefixes: Vec<String>,
}

impl PrefixBy {
    fn validate(&self, api: &Api, target: &Param, ty: &Ty) -> Result<(), String> {
        if !target.required
            || !matches!(ty, Ty::U64 | Ty::String)
            || target.wire_type != WireType::String
        {
            return Err(
                "prefix_by requires a required string or u64 ID encoded as a string".into(),
            );
        }
        if self.prefixes.is_empty() {
            return Err("prefix_by requires a nonempty prefix table".into());
        }
        let selector = api
            .param
            .iter()
            .find(|param| param.name == self.selector)
            .ok_or_else(|| format!("unknown prefix_by selector {:?}", self.selector))?;
        if !selector.required || Ty::parse(&selector.ty)? != Ty::U64 || selector.prefix_by.is_some()
        {
            return Err(format!(
                "prefix_by selector {:?} must be a separate required u64 input",
                self.selector
            ));
        }
        if selector.wire.is_some() || selector.wire_type != WireType::String {
            return Err(format!(
                "prefix_by selector {:?} has no wire field",
                self.selector
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WireType {
    #[default]
    String,
    Integer,
    Boolean,
    Json,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub list: bool,
    /// Where the documented payload lives in the upstream body. The Rust
    /// decoder accepts `data` and `result` either way; this only decides the
    /// OpenAPI shape and must match the endpoint being documented.
    #[serde(default)]
    pub payload: Payload,
    /// Sort list items by the order of the requested numeric IDs.
    #[serde(default)]
    pub sort_by_requested_ids: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Payload {
    /// Payload under `data`, or `result` when the endpoint uses that key.
    #[default]
    Data,
    /// Payload merged into the top-level response object next to `code`.
    Top,
}

impl Param {
    pub fn wire_name(&self) -> &str {
        self.wire.as_deref().unwrap_or(&self.name)
    }

    /// Decode the wire default into the type accepted by the public API.
    pub fn input_default(&self, ty: &Ty, encoding: &Encoding) -> Result<Option<Value>, String> {
        let Some(default) = &self.default else {
            return Ok(None);
        };
        let text = || default.as_str().ok_or("expected a string default");
        let value = match (ty, self.wire_type) {
            (Ty::U64List | Ty::StringList, _) => encoding.list_default(text()?, ty)?,
            (_, WireType::Integer) => {
                let number = default
                    .as_u64()
                    .ok_or("expected an unsigned integer default")?;
                if matches!(ty, Ty::Enum(_)) {
                    Value::String(number.to_string())
                } else {
                    Value::from(number)
                }
            }
            (_, WireType::Boolean) => {
                Value::Bool(default.as_bool().ok_or("expected a boolean default")?)
            }
            (_, WireType::Json) => default.clone(),
            (Ty::U64, WireType::String) => match default.as_u64() {
                Some(number) => Value::from(number),
                None => Value::from(text()?.parse::<u64>().map_err(|err| err.to_string())?),
            },
            (Ty::Enum(_), WireType::String) if default.is_u64() => Value::String(
                default
                    .as_u64()
                    .ok_or("expected an unsigned integer default")?
                    .to_string(),
            ),
            (Ty::Bool, WireType::String) => {
                Value::Bool(text()?.parse::<bool>().map_err(|err| err.to_string())?)
            }
            (Ty::Json, WireType::String) => {
                serde_json::from_str(text()?).map_err(|err| err.to_string())?
            }
            (Ty::String | Ty::Enum(_), WireType::String) => Value::from(text()?),
            // `Ty::parse` never yields these for parameters; struct types are
            // only valid in response-struct pages.
            (Ty::Model(_) | Ty::ModelList(_), _) => {
                return Err("response structs cannot be used as parameters".into());
            }
        };
        Ok(Some(value))
    }

    fn validate_wire(
        &self,
        ty: &Ty,
        encoding: &Encoding,
        def: Option<&EnumDef>,
    ) -> Result<(), String> {
        match (self.wire_type, ty, encoding) {
            (WireType::String, _, _)
            | (WireType::Integer, Ty::U64 | Ty::Enum(_), Encoding::Scalar)
            | (WireType::Boolean, Ty::Bool, Encoding::Scalar)
            | (WireType::Json, Ty::Json, Encoding::Scalar) => {}
            _ => {
                return Err(format!(
                    "wire_type {:?} cannot encode {ty:?} with {encoding:?}",
                    self.wire_type
                ));
            }
        }
        if self.required && self.default.is_some() {
            return Err("only optional parameters can have a default".into());
        }
        if self.trim_nonempty
            && !(self.required
                && *ty == Ty::String
                && *encoding == Encoding::Scalar
                && self.wire_type == WireType::String)
        {
            return Err("trim_nonempty requires a required string scalar on the wire".into());
        }
        if self.default_on_falsy {
            if self.default.is_none() {
                return Err("default_on_falsy requires a default".into());
            }
            if !matches!(ty, Ty::U64 | Ty::String | Ty::Json)
                && !matches!((ty, self.wire_type), (Ty::Enum(_), WireType::Integer))
            {
                return Err(
                    "default_on_falsy requires a number, string, JSON value or integer-wire enum"
                        .into(),
                );
            }
        }
        let default = self.input_default(ty, encoding)?;
        if let Some(def) = def {
            for variant in &def.variants {
                if self.wire_type == WireType::Integer
                    && serde_json::from_str::<u64>(&variant.wire).is_err()
                {
                    return Err(format!(
                        "{}::{} has a non-integer wire value {:?}",
                        def.name, variant.name, variant.wire
                    ));
                }
            }
            if let Some(Value::String(default)) = default
                && !def.variants.iter().any(|variant| variant.wire == default)
            {
                return Err(format!(
                    "default {default:?} is not a value of {}",
                    def.name
                ));
            }
        }
        Ok(())
    }
}

impl Api {
    /// Largest selector value accepted by every prefix table that reads this input.
    pub fn prefix_selector_max(&self, name: &str) -> Option<usize> {
        self.param
            .iter()
            .filter_map(|param| param.prefix_by.as_ref())
            .filter(|rule| rule.selector == name)
            .map(|rule| rule.prefixes.len())
            .min()?
            .checked_sub(1)
    }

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

    /// Route exposed by the local HTTP server.
    ///
    /// Falls back to the upstream path when `http.route` is omitted.
    pub fn route(&self) -> &str {
        self.http
            .as_ref()
            .and_then(|http| http.route.as_deref())
            .unwrap_or(&self.path)
    }

    /// Method served by the local HTTP server.
    pub fn http_method(&self) -> &str {
        self.http
            .as_ref()
            .and_then(|http| http.method.as_deref())
            .unwrap_or_else(|| self.method())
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
                Ok((param.clone(), encoding, ty))
            })
            .collect()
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
    /// A documented response struct, referenced by name.
    Model(String),
    /// An array of documented response structs.
    ModelList(String),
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

    /// Parse a type written in a response-struct bullet, which may name
    /// another documented struct.
    pub fn parse_field(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        match raw {
            "number" => Ok(Ty::U64),
            "string" => Ok(Ty::String),
            "boolean" => Ok(Ty::Bool),
            "object" | "json" => Ok(Ty::Json),
            "number[]" => Ok(Ty::U64List),
            "string[]" => Ok(Ty::StringList),
            other => match other.strip_suffix("[]") {
                Some(name) if is_struct_name(name) => Ok(Ty::ModelList(name.to_owned())),
                Some(name) => Err(format!("unsupported struct field type {name:?}")),
                None if is_struct_name(other) => Ok(Ty::Model(other.to_owned())),
                None => {
                    Ty::parse(other).map_err(|_| format!("unsupported struct field type {other:?}"))
                }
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
            Ty::Model(name) => name.clone(),
            Ty::ModelList(name) => format!("Vec<{name}>"),
        }
    }

    /// Name of the referenced struct, if any.
    pub fn model_name(&self) -> Option<&str> {
        match self {
            Ty::Model(name) | Ty::ModelList(name) => Some(name),
            _ => None,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Encoding {
    Scalar,
    Csv,
    JsonArray,
    JsonObjectArray(String),
}

impl Encoding {
    fn list_default(&self, text: &str, ty: &Ty) -> Result<Value, String> {
        let mut items: Vec<Value> = match self {
            Encoding::Csv if text.is_empty() => return Ok(Value::Array(Vec::new())),
            Encoding::Csv => {
                let mut items = Vec::new();
                for (index, field) in text.split(',').enumerate() {
                    let item = if *ty == Ty::U64List {
                        let number = field.trim().parse::<u64>().map_err(|_| {
                            format!("list default item {index} must be an unsigned integer")
                        })?;
                        Value::from(number)
                    } else {
                        Value::from(field)
                    };
                    items.push(item);
                }
                return Ok(Value::Array(items));
            }
            Encoding::JsonArray | Encoding::JsonObjectArray(_) => serde_json::from_str(text)
                .map_err(|err| format!("invalid JSON array default: {err}"))?,
            Encoding::Scalar => return Err("scalar encoding cannot decode a list default".into()),
        };
        for (index, item) in items.iter_mut().enumerate() {
            if let Encoding::JsonObjectArray(key) = self {
                *item = item.as_object_mut()
                    .filter(|object| object.len() == 1)
                    .and_then(|object| object.remove(key))
                    .ok_or_else(|| format!("list default item {index} must be an object with the single key {key:?}"))?;
            }
            let valid = match ty {
                Ty::U64List => item.is_u64(),
                Ty::StringList => item.is_string(),
                _ => false,
            };
            if !valid {
                return Err(format!(
                    "list default item {index} has the wrong type for {ty:?}"
                ));
            }
        }
        Ok(Value::Array(items))
    }

    pub fn parse(raw: Option<&str>, ty: &Ty) -> Result<Self, String> {
        let default = if ty.is_list() {
            Encoding::Csv
        } else {
            Encoding::Scalar
        };
        match raw {
            None => Ok(default),
            Some("scalar") if ty.is_list() => {
                Err("scalar encoding requires a scalar parameter".into())
            }
            Some("scalar") => Ok(Encoding::Scalar),
            Some(encoding @ ("csv" | "json_array")) if !ty.is_list() => {
                Err(format!("{encoding} encoding requires a list"))
            }
            Some("csv") => Ok(Encoding::Csv),
            Some("json_array") => Ok(Encoding::JsonArray),
            Some(other) => {
                let Some(key) = other.strip_prefix("json_object_array:") else {
                    return Err(format!("unknown encoding {other:?}"));
                };
                if !ty.is_list() || key.trim().is_empty() {
                    return Err("json_object_array requires a list and a non-empty item key".into());
                }
                Ok(Encoding::JsonObjectArray(key.to_owned()))
            }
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
            if let Some(auth) = &api.auth
                && !["anonymous", "authenticated", "unknown"].contains(&auth.as_str())
            {
                return Err(format!(
                    "{}: unknown auth {auth:?} (expected anonymous, authenticated or unknown)",
                    api.id
                ));
            }
            if let Some(platform) = &api.platform_override_when {
                platform
                    .validate(api, &self.enums)
                    .map_err(|error| format!("{}: {error}", api.id))?;
            }
            if let Some(user_agent) = &api.user_agent_override_when {
                user_agent
                    .validate(api, &self.enums)
                    .map_err(|error| format!("{}: {error}", api.id))?;
            }
            if let Some(cookies) = &api.cookie_overrides_when {
                cookies
                    .validate(api, &self.enums)
                    .map_err(|error| format!("{}: {error}", api.id))?;
            }
            if let Some(version) = &api.anti_cheat
                && !["none", "web", "android"].contains(&version.as_str())
            {
                return Err(format!(
                    "{}: unknown anti_cheat {version:?} (expected none, web or android)",
                    api.id
                ));
            }
            if let Some(response) = &api.response
                && response.payload == Payload::Top
            {
                if response.model.is_none() {
                    return Err(format!(
                        "{}: payload = \"top\" requires a response model",
                        api.id
                    ));
                }
                if response.list {
                    return Err(format!(
                        "{}: payload = \"top\" cannot describe a list payload",
                        api.id
                    ));
                }
            }
            if let Some(response) = &api.response
                && let Some(param_name) = &response.sort_by_requested_ids
            {
                let Some((param, _, param_ty)) = api
                    .typed_params()?
                    .into_iter()
                    .find(|(param, _, _)| &param.name == param_name)
                else {
                    return Err(format!(
                        "{}: response sort parameter {:?} does not exist",
                        api.id, param_name
                    ));
                };
                if !param.required || param_ty != Ty::U64List {
                    return Err(format!(
                        "{}: response sorting requires a required u64 list parameter",
                        api.id
                    ));
                }
                if !response.list || response.payload == Payload::Top {
                    return Err(format!(
                        "{}: response sorting requires a list payload under data or result",
                        api.id
                    ));
                }
                if response.model.is_none() {
                    return Err(format!(
                        "{}: response sorting requires a response model",
                        api.id
                    ));
                }
            }
            for platform in &api.platforms {
                if !["pc", "android", "web", "osx"].contains(&platform.as_str()) {
                    return Err(format!("{}: unknown platform {platform}", api.id));
                }
            }
            let mut seen = std::collections::BTreeSet::new();
            let mut wire_names = std::collections::BTreeSet::new();
            for (name, value) in &api.fixed_params {
                if name.trim().is_empty() {
                    return Err(format!("{}: empty fixed parameter name", api.id));
                }
                if !(value.is_i64() || value.is_u64() || value.is_string() || value.is_boolean()) {
                    return Err(format!(
                        "{}: fixed parameter {name} must be an integer, string or boolean",
                        api.id
                    ));
                }
                wire_names.insert(name.clone());
            }
            for (param, encoding, ty) in api.typed_params()? {
                if param.only_when.is_some() && param.override_when.is_some() {
                    return Err(format!(
                        "{}: param {} cannot combine only_when and override_when",
                        api.id, param.name
                    ));
                }
                if let Some(rule) = &param.prefix_by {
                    rule.validate(api, &param, &ty)
                        .map_err(|error| format!("{}: param {}: {error}", api.id, param.name))?;
                }
                if let Some(condition) = &param.only_when {
                    condition
                        .validate(api, &self.enums)
                        .map_err(|error| format!("{}: param {}: {error}", api.id, param.name))?;
                }
                if let Some(rule) = &param.override_when {
                    WireCondition {
                        param: rule.param.clone(),
                        equals: rule.equals.clone(),
                    }
                    .validate(api, &self.enums)
                    .map_err(|error| format!("{}: param {}: {error}", api.id, param.name))?;
                    let matches_wire = match param.wire_type {
                        WireType::String => rule.value.is_string(),
                        WireType::Integer => rule.value.as_u64().is_some(),
                        WireType::Boolean => rule.value.is_boolean(),
                        WireType::Json => {
                            rule.value.is_string()
                                || rule.value.is_number()
                                || rule.value.is_boolean()
                        }
                    };
                    if !matches_wire {
                        return Err(format!(
                            "{}: param {} conditional value must match its wire type",
                            api.id, param.name
                        ));
                    }
                    if let Ty::Enum(name) = &ty {
                        let wire = if param.wire_type == WireType::Integer {
                            rule.value.as_u64().unwrap().to_string()
                        } else {
                            rule.value.as_str().unwrap_or_default().to_owned()
                        };
                        let definition = self
                            .enums
                            .get(name)
                            .ok_or_else(|| format!("{}: unknown enum {name}", api.id))?;
                        if !definition
                            .variants
                            .iter()
                            .any(|variant| variant.wire == wire)
                        {
                            return Err(format!(
                                "{}: param {} conditional value {:?} is not a value of {name}",
                                api.id, param.name, rule.value
                            ));
                        }
                    }
                }
                let def = match &ty {
                    Ty::Enum(name) => Some(
                        self.enums
                            .get(name)
                            .ok_or_else(|| format!("{}: unknown enum {name}", api.id))?,
                    ),
                    _ => None,
                };
                param
                    .validate_wire(&ty, &encoding, def)
                    .map_err(|error| format!("{}: param {}: {error}", api.id, param.name))?;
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
                if api.prefix_selector_max(&param.name).is_none()
                    && !wire_names.insert(param.wire_name().to_owned())
                {
                    return Err(format!(
                        "{}: duplicate wire parameter {:?}",
                        api.id,
                        param.wire_name()
                    ));
                }
            }
        }
        let mut model_names = std::collections::BTreeSet::new();
        for model in &self.model {
            if !model_names.insert(model.name.as_str()) {
                return Err(format!("duplicate model name: {}", model.name));
            }
        }
        for model in &self.model {
            for field in &model.fields {
                match &field.ty {
                    Ty::Enum(name) if !self.enums.contains_key(name) => {
                        return Err(format!(
                            "model {}: field {} references unknown enum {name}",
                            model.name, field.name
                        ));
                    }
                    Ty::Model(name) | Ty::ModelList(name)
                        if !model_names.contains(name.as_str()) =>
                    {
                        return Err(format!(
                            "model {}: field {} references unknown struct {name}",
                            model.name, field.name
                        ));
                    }
                    _ => {}
                }
            }
        }
        for api in &self.api {
            if let Some(model) = api.response.as_ref().and_then(|r| r.model.as_deref())
                && !model_names.contains(model)
            {
                return Err(format!(
                    "{}: response references unknown struct {model}",
                    api.id
                ));
            }
        }
        for api in &self.api {
            if api
                .response
                .as_ref()
                .and_then(|response| response.sort_by_requested_ids.as_ref())
                .is_some()
            {
                let response = api.response.as_ref().expect("response metadata");
                let model = self
                    .model
                    .iter()
                    .find(|model| Some(model.name.as_str()) == response.model.as_deref())
                    .expect("response model was validated above");
                if !model
                    .fields
                    .iter()
                    .any(|field| field.name == "id" && field.ty == Ty::U64 && !field.optional)
                {
                    return Err(format!(
                        "{}: response sorting requires a numeric id field",
                        api.id
                    ));
                }
            }
        }
        for api in &self.api {
            if model_names.contains(api.type_name().as_str()) {
                return Err(format!(
                    "{}: response struct {} collides with the generated builder type; \
                     rename the struct page",
                    api.id,
                    api.type_name()
                ));
            }
        }
        self.validate_acyclic()?;
        Ok(())
    }

    /// Reject struct cycles: the generated Rust type would be infinite-sized
    /// and the JSON shape it describes cannot terminate.
    fn validate_acyclic(&self) -> Result<(), String> {
        let models: BTreeMap<&str, &Model> = self
            .model
            .iter()
            .map(|model| (model.name.as_str(), model))
            .collect();
        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        for model in &self.model {
            Self::visit(model, &models, &mut state)?;
        }
        Ok(())
    }

    fn visit<'a>(
        model: &'a Model,
        models: &BTreeMap<&'a str, &'a Model>,
        state: &mut BTreeMap<&'a str, u8>,
    ) -> Result<(), String> {
        match state.get(model.name.as_str()) {
            Some(2) => return Ok(()),
            Some(_) => {
                return Err(format!(
                    "model {} has a cyclic struct reference; response models must form a DAG",
                    model.name
                ));
            }
            None => {}
        }
        state.insert(model.name.as_str(), 1);
        for field in &model.fields {
            if let Some(name) = field.ty.model_name()
                && let Some(target) = models.get(name)
            {
                Self::visit(target, models, state)?;
            }
        }
        state.insert(model.name.as_str(), 2);
        Ok(())
    }
}

fn is_struct_name(raw: &str) -> bool {
    let mut chars = raw.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase()) && chars.all(|c| c.is_ascii_alphanumeric())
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn prefixed_ids_require_a_valid_selector_and_a_nonempty_table() {
        let mut api: Api = toml::from_str(
            r#"
id = "comment.add"
path = "/api/resource/comments/add"
envelope = "xeapi"
platforms = ["android"]
[[param]]
name = "kind"
ty = "u64"
required = true
[[param]]
name = "id"
ty = "u64"
required = true
[param.prefix_by]
selector = "kind"
prefixes = ["first_", "second_"]
"#,
        )
        .unwrap();
        let target = api.param[1].clone();
        let mut rule = target.prefix_by.clone().unwrap();
        rule.validate(&api, &target, &Ty::U64).unwrap();
        api.param[1].ty = "string".into();
        let string_target = api.param[1].clone();
        rule.validate(&api, &string_target, &Ty::String).unwrap();
        api.param[1].ty = "u64".into();
        assert_eq!(api.prefix_selector_max("kind"), Some(1));
        assert!(rule.validate(&api, &target, &Ty::Bool).is_err());
        api.param[0].required = false;
        assert!(rule.validate(&api, &target, &Ty::U64).is_err());
        api.param[0].required = true;
        api.param[0].ty = "string".into();
        assert!(rule.validate(&api, &target, &Ty::U64).is_err());
        api.param[0].ty = "u64".into();
        for invalid in ["missing", "id"] {
            rule.selector = invalid.into();
            assert!(rule.validate(&api, &target, &Ty::U64).is_err());
        }
        rule.selector = "kind".into();
        rule.prefixes.clear();
        assert!(rule.validate(&api, &target, &Ty::U64).is_err());
    }

    #[test]
    fn fixed_wire_parameters_require_unique_names_and_scalar_values() {
        let api = toml::from_str(
            r#"
id = "search.example"
path = "/api/search/example"
envelope = "eapi"
platforms = ["pc"]
[fixed_params]
type = -1
[[param]]
name = "search_type"
ty = "u64"
wire = "type"
"#,
        )
        .unwrap();
        let mut spec = Spec {
            api: vec![api],
            enums: BTreeMap::new(),
            model: vec![],
        };
        assert_eq!(
            spec.validate().unwrap_err(),
            "search.example: duplicate wire parameter \"type\""
        );
        spec.api[0].param[0].wire = None;
        spec.validate().unwrap();
        for invalid in [json!([]), json!({"id": 1}), json!(1.5), Value::Null] {
            spec.api[0].fixed_params.insert("type".to_owned(), invalid);
            assert!(
                spec.validate()
                    .unwrap_err()
                    .contains("fixed parameter type must be an integer, string or boolean")
            );
        }
        spec.api[0].fixed_params.clear();
        spec.api[0].fixed_params.insert(String::new(), json!(true));
        assert_eq!(
            spec.validate().unwrap_err(),
            "search.example: empty fixed parameter name"
        );
    }

    #[test]
    fn trimming_requires_a_required_string_parameter_encoded_as_a_scalar() {
        for (ty, wire, required, valid) in [
            ("string", "string", true, true),
            ("string", "string", false, false),
            ("u64", "string", true, false),
            ("string_list", "string", true, false),
            ("string", "integer", true, false),
        ] {
            let input = format!(
                "name = 'p'\nty = '{ty}'\nwire_type = '{wire}'\nrequired = {required}\ntrim_nonempty = true"
            );
            let param: Param = toml::from_str(&input).unwrap();
            let ty = Ty::parse(&param.ty).unwrap();
            let encoding = Encoding::parse(None, &ty).unwrap();
            assert_eq!(
                param.validate_wire(&ty, &encoding, None).is_ok(),
                valid,
                "{input}"
            );
        }
    }

    #[test]
    fn falsy_defaults_require_supported_optional_scalar_types() {
        for (ty, wire, default, valid) in [
            ("u64", "integer", "default = 2", true),
            ("u64", "string", "default = '2'", true),
            ("string", "string", "default = 'normal'", true),
            ("enum:Kind", "integer", "default = 1", true),
            ("u64", "integer", "", false),
            ("u64", "integer", "required = true\ndefault = 2", false),
            ("bool", "boolean", "default = true", false),
            ("enum:Kind", "string", "default = '1'", false),
            ("json", "json", "default = 0", true),
            ("string_list", "string", "default = 'a,b'", false),
        ] {
            let input = format!(
                "name = 'p'\nty = '{ty}'\nwire_type = '{wire}'\ndefault_on_falsy = true\n{default}"
            );
            let param: Param = toml::from_str(&input).unwrap();
            let ty = Ty::parse(&param.ty).unwrap();
            let encoding = Encoding::parse(None, &ty).unwrap();
            assert_eq!(
                param.validate_wire(&ty, &encoding, None).is_ok(),
                valid,
                "{input}"
            );
        }
    }

    #[test]
    fn native_wire_types_require_matching_setter_types_and_defaults() {
        for (ty, wire_type, default, expected) in [
            ("u64", "integer", "0", json!(0)),
            ("u64", "string", "8", json!(8)),
            ("bool", "boolean", "false", json!(false)),
            (
                "json",
                "json",
                "{ flags = [true, false] }",
                json!({ "flags": [true, false] }),
            ),
            ("u64", "string", "'37'", json!(37)),
        ] {
            let input =
                format!("name = 'p'\nty = '{ty}'\nwire_type = '{wire_type}'\ndefault = {default}");
            let param: Param = toml::from_str(&input).unwrap();
            let ty = Ty::parse(&param.ty).unwrap();
            param.validate_wire(&ty, &Encoding::Scalar, None).unwrap();
            assert_eq!(
                param.input_default(&ty, &Encoding::Scalar).unwrap(),
                Some(expected)
            );
        }

        let mut number: Param =
            toml::from_str("name = 'limit'\nty = 'u64'\nwire_type = 'integer'").unwrap();
        assert!(
            number
                .validate_wire(&Ty::Bool, &Encoding::Scalar, None)
                .is_err()
        );
        assert!(
            number
                .validate_wire(&Ty::U64List, &Encoding::JsonArray, None)
                .is_err()
        );
        number.default = Some(json!("30"));
        assert!(
            number
                .validate_wire(&Ty::U64, &Encoding::Scalar, None)
                .is_err()
        );
        number.default = Some(json!(30));
        number.required = true;
        assert!(
            number
                .validate_wire(&Ty::U64, &Encoding::Scalar, None)
                .is_err()
        );
    }

    #[test]
    fn list_defaults_preserve_order_types_and_empty_csv() {
        for (ty, encoding, wire, expected) in [
            (Ty::U64List, Encoding::Csv, "", json!([])),
            (Ty::StringList, Encoding::Csv, "", json!([])),
            (Ty::U64List, Encoding::Csv, "9, 4,9", json!([9, 4, 9])),
            (
                Ty::StringList,
                Encoding::Csv,
                "a,, b",
                json!(["a", "", " b"]),
            ),
            (
                Ty::U64List,
                Encoding::JsonArray,
                "[18446744073709551615,0]",
                json!([u64::MAX, 0]),
            ),
            (
                Ty::StringList,
                Encoding::JsonArray,
                r#"["a,b","9"]"#,
                json!(["a,b", "9"]),
            ),
            (
                Ty::U64List,
                Encoding::JsonObjectArray("id".into()),
                r#"[{"id":9},{"id":9}]"#,
                json!([9, 9]),
            ),
            (
                Ty::StringList,
                Encoding::JsonObjectArray("key".into()),
                r#"[{"key":"9"}]"#,
                json!(["9"]),
            ),
        ] {
            assert_eq!(encoding.list_default(wire, &ty).unwrap(), expected);
        }
        for (ty, encoding, invalid) in [
            (Ty::U64List, Encoding::Csv, "1,-2"),
            (Ty::U64List, Encoding::JsonArray, "["),
            (Ty::U64List, Encoding::JsonArray, r#"["1"]"#),
            (Ty::StringList, Encoding::JsonArray, "[1]"),
            (
                Ty::StringList,
                Encoding::JsonObjectArray("k".into()),
                r#"[{"k":"ok","extra":1}]"#,
            ),
            (
                Ty::U64List,
                Encoding::JsonObjectArray("id".into()),
                r#"[{"id":false}]"#,
            ),
        ] {
            assert!(encoding.list_default(invalid, &ty).is_err(), "{invalid}");
        }
    }

    #[test]
    fn invalid_list_defaults_report_the_endpoint_and_parameter() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut spec = load(&root).unwrap();
        let detail = spec
            .api
            .iter_mut()
            .find(|api| api.id == "song.detail")
            .unwrap();
        let ids = detail
            .param
            .iter_mut()
            .find(|param| param.name == "ids")
            .unwrap();
        ids.required = false;
        ids.default = Some(json!(r#"[{"wrong":9}]"#));
        assert_eq!(
            spec.validate().unwrap_err(),
            "song.detail: param ids: list default item 0 must be an object with the single key \"id\""
        );
    }

    #[test]
    fn integer_wire_enums_require_numeric_codes_and_declared_defaults() {
        let mut param: Param =
            toml::from_str("name = 'kind'\nty = 'enum:Kind'\nwire_type = 'integer'\ndefault = 1")
                .unwrap();
        let ty = Ty::parse(&param.ty).unwrap();
        let mut def = EnumDef {
            name: "Kind".into(),
            doc: None,
            variants: vec![EnumVariant {
                name: "First".into(),
                wire: "1".into(),
                doc: None,
            }],
        };
        param
            .validate_wire(&ty, &Encoding::Scalar, Some(&def))
            .unwrap();
        assert_eq!(
            param.input_default(&ty, &Encoding::Scalar).unwrap(),
            Some(json!("1"))
        );
        param.default = Some(json!(2));
        assert!(
            param
                .validate_wire(&ty, &Encoding::Scalar, Some(&def))
                .is_err()
        );
        param.default = None;
        def.variants[0].wire = "first".into();
        assert!(
            param
                .validate_wire(&ty, &Encoding::Scalar, Some(&def))
                .is_err()
        );

        let string_wire: Param =
            toml::from_str("name = 'period'\nty = 'enum:Kind'\nwire_type = 'string'\ndefault = 0")
                .unwrap();
        let mut string_def = def;
        string_def.variants[0].wire = "0".into();
        string_wire
            .validate_wire(&ty, &Encoding::Scalar, Some(&string_def))
            .unwrap();
        assert_eq!(
            string_wire.input_default(&ty, &Encoding::Scalar).unwrap(),
            Some(json!("0"))
        );
    }

    #[test]
    fn object_array_encoding_requires_a_list_and_an_item_key() {
        for ty in [Ty::U64List, Ty::StringList] {
            assert_eq!(
                Encoding::parse(Some("json_object_array:trackId"), &ty).unwrap(),
                Encoding::JsonObjectArray("trackId".into())
            );
        }
        assert!(Encoding::parse(Some("json_object_array:"), &Ty::U64List).is_err());
        assert!(Encoding::parse(Some("json_object_array:id"), &Ty::U64).is_err());
        assert!(Encoding::parse(Some("json_array"), &Ty::Bool).is_err());
        assert!(Encoding::parse(Some("csv"), &Ty::String).is_err());
        assert!(Encoding::parse(Some("scalar"), &Ty::U64List).is_err());
    }

    #[test]
    fn struct_fields_accept_named_structs_and_struct_arrays() {
        assert_eq!(
            Ty::parse_field("Song[]").unwrap(),
            Ty::ModelList("Song".into())
        );
        assert_eq!(Ty::parse_field("Album").unwrap(), Ty::Model("Album".into()));
        assert_eq!(Ty::parse_field("number[]").unwrap(), Ty::U64List);
        assert_eq!(Ty::parse_field("object").unwrap(), Ty::Json);
        assert_eq!(
            Ty::parse_field("enum:Level").unwrap(),
            Ty::Enum("Level".into())
        );
        for invalid in ["song", "song[]", "Song[", "Song{}"] {
            assert!(Ty::parse_field(invalid).is_err(), "{invalid}");
        }
        assert_eq!(Ty::ModelList("Song".into()).rust_type(), "Vec<Song>");
    }

    fn field(name: &str, ty: Ty) -> ModelField {
        ModelField {
            name: name.into(),
            wire: None,
            ty,
            optional: false,
            doc: None,
        }
    }

    fn response_api(id: &str, model: &str, list: bool, payload: Payload) -> Api {
        let mut api: Api = toml::from_str(&format!(
            r#"
id = "{id}"
path = "/api/example"
envelope = "weapi"
platforms = ["pc"]
"#
        ))
        .unwrap();
        api.response = Some(Response {
            model: Some(model.into()),
            list,
            payload,
            sort_by_requested_ids: None,
        });
        api
    }

    fn empty_spec(api: Vec<Api>, model: Vec<Model>) -> Spec {
        Spec {
            enums: BTreeMap::new(),
            model,
            api,
        }
    }

    #[test]
    fn empty_platforms_mean_unknown() {
        let api: Api = toml::from_str(
            r#"
id = "song.example"
path = "/api/example"
envelope = "weapi"
"#,
        )
        .unwrap();
        assert!(api.platforms.is_empty());
        empty_spec(vec![api], vec![]).validate().unwrap();
    }

    #[test]
    fn response_structs_must_exist_and_stay_acyclic() {
        let song = Model {
            name: "Song".into(),
            doc: None,
            fields: vec![field("album", Ty::Model("Album".into()))],
        };
        let album = Model {
            name: "Album".into(),
            doc: None,
            fields: vec![field("song", Ty::Model("Song".into()))],
        };
        let spec = empty_spec(
            vec![response_api("song.example", "Song", false, Payload::Data)],
            vec![song, album],
        );
        assert!(spec.validate().unwrap_err().contains("cyclic"));

        let spec = empty_spec(
            vec![response_api("song.example", "Song", false, Payload::Data)],
            vec![Model {
                name: "Song".into(),
                doc: None,
                fields: vec![field("album", Ty::Model("Album".into()))],
            }],
        );
        assert_eq!(
            spec.validate().unwrap_err(),
            "model Song: field album references unknown struct Album"
        );

        let spec = empty_spec(
            vec![response_api("song.example", "Song", false, Payload::Data)],
            vec![],
        );
        assert_eq!(
            spec.validate().unwrap_err(),
            "song.example: response references unknown struct Song"
        );
    }

    #[test]
    fn response_struct_names_must_not_shadow_builders() {
        let spec = empty_spec(
            vec![response_api(
                "song.detail",
                "SongDetail",
                false,
                Payload::Data,
            )],
            vec![Model {
                name: "SongDetail".into(),
                doc: None,
                fields: vec![],
            }],
        );
        let error = spec.validate().unwrap_err();
        assert!(
            error.contains("collides with the generated builder type"),
            "{error}"
        );
    }

    #[test]
    fn top_level_payloads_require_a_non_list_model() {
        for (model, list, payload) in [
            (None, false, Payload::Top),
            (Some("Song"), true, Payload::Top),
        ] {
            let mut api = response_api("song.example", model.unwrap_or("Song"), list, payload);
            if model.is_none() {
                api.response = Some(Response {
                    model: None,
                    list: false,
                    payload: Payload::Top,
                    sort_by_requested_ids: None,
                });
            }
            let spec = empty_spec(
                vec![api],
                vec![Model {
                    name: "Song".into(),
                    doc: None,
                    fields: vec![],
                }],
            );
            assert!(spec.validate().is_err());
        }
    }
}
