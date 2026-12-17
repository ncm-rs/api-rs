//! Minimal HTTP server exposing [`docs/api`](../../docs/api) routes.
//!
//! Route names come from `http.route`, falling back to the upstream `path`
//! when the metadata omits it. Parameter names and types come from the
//! generated route table in this crate.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::{Json, Router};
use ncm_api::Client;
mod response;
mod routes;

use ncm_core::{
    AntiCheat, CallSpec, CheckTokenPolicy, DecodeKind, EnvelopeId, EnvelopeRef, ParamsMap,
    Platform, RequestHost, Session, SessionStore,
};
use routes::{HttpParam, HttpRoute, ROUTES};
use serde_json::{Value, json};

#[derive(Clone)]
struct AppState {
    client: Arc<Client>,
    default_session: Arc<SessionStore>,
    sessions: Arc<RwLock<HashMap<String, Arc<SessionStore>>>>,
    web_d: Arc<tokio::sync::Mutex<Option<(String, Instant)>>>,
    android_dt: Arc<tokio::sync::Mutex<Option<(String, Instant)>>>,
}

const CHECK_TOKEN_TTL: Duration = Duration::from_secs(20 * 3600);

impl AppState {
    fn store_for(&self, identity: Option<&Identity>) -> Arc<SessionStore> {
        let Some(identity) = identity else {
            return self.default_session.clone();
        };
        let key = identity.key();
        if let Some(store) = self.sessions.read().expect("session cache").get(&key) {
            return store.clone();
        }

        let mut session = self.default_session.snapshot().state;
        identity.apply(&mut session);
        let store = Arc::new(SessionStore::new(session));
        self.sessions
            .write()
            .expect("session cache")
            .entry(key)
            .or_insert(store)
            .clone()
    }
}

#[derive(Clone, Debug, Default)]
struct Identity {
    music_u: Option<String>,
    music_a: Option<String>,
}

impl Identity {
    fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let mut identity = Self::default();
        if let Some(cookie) = headers
            .get(http::header::COOKIE)
            .and_then(|value| value.to_str().ok())
        {
            for part in cookie.split(';') {
                let Some((name, value)) = part.trim().split_once('=') else {
                    continue;
                };
                match name.trim() {
                    "MUSIC_U" => identity.music_u = Some(value.trim().to_owned()),
                    "MUSIC_A" => identity.music_a = Some(value.trim().to_owned()),
                    _ => {}
                }
            }
        }
        for (name, slot) in [
            ("music_u", &mut identity.music_u),
            ("music_a", &mut identity.music_a),
        ] {
            if let Some(value) = headers.get(name).and_then(|value| value.to_str().ok()) {
                *slot = Some(value.to_owned());
            }
        }
        if identity.music_u.is_none() && identity.music_a.is_none() {
            None
        } else {
            Some(identity)
        }
    }

    fn key(&self) -> String {
        format!(
            "u={};a={}",
            self.music_u.as_deref().unwrap_or(""),
            self.music_a.as_deref().unwrap_or("")
        )
    }

    fn apply(&self, session: &mut Session) {
        session.cookies.remove("MUSIC_U");
        session.cookies.remove("MUSIC_A");
        session.cookies.remove("__csrf");
        session.csrf = None;
        if let Some(music_u) = &self.music_u
            && !music_u.is_empty()
        {
            session.set_cookie("MUSIC_U", music_u);
        }
        if let Some(music_a) = &self.music_a
            && !music_a.is_empty()
        {
            session.set_cookie("MUSIC_A", music_a);
        }
    }
}

fn forward_ip_headers(source: &HeaderMap, target: &mut HeaderMap) {
    for name in ["x-forwarded-for", "x-real-ip"] {
        let Ok(name) = http::HeaderName::from_bytes(name.as_bytes()) else {
            continue;
        };
        for value in source.get_all(&name) {
            target.append(name.clone(), value.clone());
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RequestTokenMode {
    None,
    Web,
    Android,
    Random,
    Fixed,
}

#[derive(Debug, Default)]
struct RequestControls {
    requested: Option<String>,
    check_token: Option<String>,
}

fn parse_token_mode(raw: &str) -> Option<RequestTokenMode> {
    match raw {
        "none" => Some(RequestTokenMode::None),
        "web" => Some(RequestTokenMode::Web),
        "android" => Some(RequestTokenMode::Android),
        "random" => Some(RequestTokenMode::Random),
        "fixed" => Some(RequestTokenMode::Fixed),
        _ => None,
    }
}

fn select_mode(route: &HttpRoute, requested: Option<&str>) -> Result<RequestTokenMode, String> {
    if let Some(raw) = requested {
        return parse_token_mode(raw).ok_or_else(|| format!("unknown anticheat mode: {raw:?}"));
    }
    match route.anti_cheat {
        "none" => Ok(RequestTokenMode::None),
        "web" => Ok(RequestTokenMode::Web),
        "android" => Ok(RequestTokenMode::Android),
        other => Err(format!("unknown endpoint anticheat mode: {other:?}")),
    }
}

fn split_controls(query: Option<&str>) -> (Option<String>, RequestControls) {
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    let mut controls = RequestControls::default();
    if let Some(query) = query {
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            match name.as_ref() {
                "anticheat" => controls.requested = Some(value.into_owned()),
                "checkToken" => controls.check_token = Some(value.into_owned()),
                _ => {
                    serializer.append_pair(&name, &value);
                }
            }
        }
    }
    let query = serializer.finish();
    ((!query.is_empty()).then_some(query), controls)
}

fn query_flag(query: Option<&str>, key: &str) -> bool {
    query.is_some_and(|query| {
        form_urlencoded::parse(query.as_bytes())
            .any(|(name, value)| name == key && matches!(value.as_ref(), "true" | "1"))
    })
}

async fn get_web_d(state: &AppState, refresh: bool) -> Result<String, ncm_core::Error> {
    let mut cache = state.web_d.lock().await;
    if !refresh
        && let Some((d, at)) = cache.as_ref()
        && at.elapsed() < CHECK_TOKEN_TTL
    {
        return Ok(d.clone());
    }
    let d = ncm_flows::mint_web_d().await?;
    *cache = Some((d.clone(), Instant::now()));
    Ok(d)
}

async fn get_android_dt(state: &AppState, refresh: bool) -> Result<String, ncm_core::Error> {
    let mut cache = state.android_dt.lock().await;
    if !refresh
        && let Some((dt, at)) = cache.as_ref()
        && at.elapsed() < CHECK_TOKEN_TTL
    {
        return Ok(dt.clone());
    }
    let dt = state.client.core().mint_android_dt().await?;
    *cache = Some((dt.clone(), Instant::now()));
    Ok(dt)
}

async fn acquire_policy(
    state: &AppState,
    mode: RequestTokenMode,
    controls: &RequestControls,
) -> Result<CheckTokenPolicy, ncm_core::Error> {
    match mode {
        RequestTokenMode::None => Ok(CheckTokenPolicy::None),
        RequestTokenMode::Fixed => Ok(CheckTokenPolicy::Fixed(
            controls.check_token.clone().unwrap_or_default(),
        )),
        RequestTokenMode::Random => Ok(CheckTokenPolicy::Random),
        RequestTokenMode::Web => {
            let d = get_web_d(state, false).await?;
            Ok(CheckTokenPolicy::Fixed(ncm_core::build_web_token(&d)))
        }
        RequestTokenMode::Android => {
            let dt = get_android_dt(state, false).await?;
            Ok(CheckTokenPolicy::Fixed(ncm_core::build_android_token(&dt)))
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_args()?;
    let mut core = ncm_core::Client::builder();
    if let Some(base) = &config.base_url {
        core = core.base_url(base);
    }
    let client = Arc::new(Client::from_core(core.build()));
    let session = match &config.session {
        Some(path) => {
            let text = std::fs::read_to_string(path)?;
            Session::from_json(&text)?
        }
        None => client.new_session(),
    };
    let state = AppState {
        client,
        default_session: Arc::new(SessionStore::new(session)),
        sessions: Arc::new(RwLock::new(HashMap::new())),
        web_d: Arc::new(tokio::sync::Mutex::new(None)),
        android_dt: Arc::new(tokio::sync::Mutex::new(None)),
    };

    let app = Router::new().fallback(any(dispatch)).with_state(state);
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    eprintln!(
        "ncm-http listening on http://{} with {} routes",
        listener.local_addr()?,
        ROUTES.len()
    );
    axum::serve(listener, app).await?;
    Ok(())
}

struct Config {
    bind: SocketAddr,
    session: Option<String>,
    base_url: Option<String>,
}

impl Config {
    fn from_args() -> Result<Self, Box<dyn std::error::Error>> {
        let mut bind = "127.0.0.1:3000".to_owned();
        let mut session = None;
        let mut base_url = None;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--bind" => bind = args.next().ok_or("--bind requires an address")?,
                "--session" => {
                    session = Some(args.next().ok_or("--session requires a path")?);
                }
                "--base-url" => {
                    base_url = Some(args.next().ok_or("--base-url requires an origin")?);
                }
                "--help" | "-h" => {
                    println!("usage: ncm-http [--bind ADDR] [--session PATH] [--base-url ORIGIN]");
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument {other:?}").into()),
            }
        }
        Ok(Self {
            bind: bind.parse()?,
            session,
            base_url,
        })
    }
}

async fn dispatch(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    #[cfg(feature = "dev-ui")]
    if uri.path() == "/api/reference" {
        return axum::response::Html(scalar_reference()).into_response();
    }

    if matches!(uri.path(), "/checktoken/web" | "/checktoken/android") {
        if !matches!(method, Method::GET | Method::POST) {
            return json_error(StatusCode::METHOD_NOT_ALLOWED, 405, "method not allowed");
        }
        return match uri.path() {
            "/checktoken/web" => check_token_web(&state, query_flag(uri.query(), "refresh")).await,
            _ => check_token_android(&state, query_flag(uri.query(), "refresh")).await,
        };
    }

    let Some(route) = ROUTES.iter().find(|route| route.route == uri.path()) else {
        return json_error(StatusCode::NOT_FOUND, 404, "route not found");
    };
    if method.as_str() != route.method {
        return json_error(StatusCode::METHOD_NOT_ALLOWED, 405, "method not allowed");
    }

    let (biz_query, controls) = split_controls(uri.query());
    let inputs = match collect_inputs(biz_query.as_deref(), &headers, &body) {
        Ok(inputs) => inputs,
        Err(message) => return json_error(StatusCode::BAD_REQUEST, 400, &message),
    };
    let params = match build_params(route, &inputs) {
        Ok(params) => params,
        Err(message) => return json_error(StatusCode::BAD_REQUEST, 400, &message),
    };
    let response_sort_ids = match response_sort_ids(route, &inputs) {
        Ok(ids) => ids,
        Err(message) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, 500, &message),
    };
    let mut spec = match call_spec(route, params) {
        Ok(spec) => spec,
        Err(message) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, 500, &message),
    };
    forward_ip_headers(&headers, &mut spec.headers);

    let requested = controls.requested.as_deref();
    let mode = match select_mode(route, requested) {
        Ok(mode) => mode,
        Err(message) => return json_error(StatusCode::BAD_REQUEST, 400, &message),
    };
    if mode == RequestTokenMode::Fixed && controls.check_token.is_none() {
        return json_error(
            StatusCode::BAD_REQUEST,
            400,
            "anticheat=fixed requires checkToken",
        );
    }
    let policy = match acquire_policy(&state, mode, &controls).await {
        Ok(policy) => policy,
        Err(error) => return json_error(StatusCode::BAD_GATEWAY, 502, &error.to_string()),
    };
    spec.strip_app_cookies = mode == RequestTokenMode::Web;
    spec.check_token_policy = Some(Box::new(policy));
    let session = state.store_for(Identity::from_headers(&headers).as_ref());

    match state.client.handle().send_store(&session, spec).await {
        Ok(decoded) => match decoded.json {
            Some(mut json) => {
                if let Some(ids) = response_sort_ids.as_deref() {
                    response::sort_by_requested_ids(&mut json, ids);
                }
                Json(json).into_response()
            }
            None => match decoded.location {
                Some(location) => Json(json!({"code": 200, "url": location})).into_response(),
                None => json_error(StatusCode::BAD_GATEWAY, 502, "upstream returned no JSON"),
            },
        },
        Err(error) => json_error(StatusCode::BAD_GATEWAY, 502, &error.to_string()),
    }
}

async fn check_token_web(state: &AppState, refresh: bool) -> Response {
    match get_web_d(state, refresh).await {
        Ok(d) => {
            let token = ncm_core::build_web_token(&d);
            Json(json!({"code": 200, "r": 1, "d": d, "checkToken": token})).into_response()
        }
        Err(error) => json_error(StatusCode::BAD_GATEWAY, 502, &error.to_string()),
    }
}

async fn check_token_android(state: &AppState, refresh: bool) -> Response {
    match get_android_dt(state, refresh).await {
        Ok(dt) => {
            let token = ncm_core::build_android_token(&dt);
            Json(json!({"code": 200, "r": 5, "dt": dt, "checkToken": token})).into_response()
        }
        Err(error) => json_error(StatusCode::BAD_GATEWAY, 502, &error.to_string()),
    }
}

#[cfg(feature = "dev-ui")]
fn scalar_reference() -> &'static str {
    static HTML: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HTML.get_or_init(|| {
        let spec: serde_json::Value =
            serde_json::from_str(include_str!("../../../openapi/openapi.json"))
                .expect("generated OpenAPI must be valid JSON");
        utoipa_scalar::Scalar::new(spec).to_html()
    })
}

fn json_error(status: StatusCode, code: i32, message: &str) -> Response {
    (status, Json(json!({"code": code, "msg": message}))).into_response()
}

fn collect_inputs(
    query: Option<&str>,
    headers: &HeaderMap,
    body: &[u8],
) -> Result<BTreeMap<String, Value>, String> {
    let mut inputs = BTreeMap::new();
    if let Some(query) = query {
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            insert_text(&mut inputs, name.into_owned(), value.into_owned());
        }
    }
    if body.is_empty() {
        return Ok(inputs);
    }

    let content_type = headers
        .get(http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if content_type.starts_with("application/json") {
        let value: Value =
            serde_json::from_slice(body).map_err(|error| format!("invalid JSON body: {error}"))?;
        let object = value
            .as_object()
            .ok_or_else(|| "JSON body must be an object".to_owned())?;
        for (name, value) in object {
            inputs.insert(name.clone(), value.clone());
        }
    } else if content_type.is_empty()
        || content_type.starts_with("application/x-www-form-urlencoded")
    {
        for (name, value) in form_urlencoded::parse(body) {
            insert_text(&mut inputs, name.into_owned(), value.into_owned());
        }
    } else {
        return Err(format!("unsupported content type {content_type:?}"));
    }
    Ok(inputs)
}

fn insert_text(inputs: &mut BTreeMap<String, Value>, name: String, value: String) {
    match inputs.entry(name) {
        std::collections::btree_map::Entry::Vacant(entry) => {
            entry.insert(Value::String(value));
        }
        std::collections::btree_map::Entry::Occupied(mut entry) => match entry.get_mut() {
            Value::Array(items) => items.push(Value::String(value)),
            current => {
                let previous = current.take();
                *current = Value::Array(vec![previous, Value::String(value)]);
            }
        },
    }
}

fn build_params(route: &HttpRoute, inputs: &BTreeMap<String, Value>) -> Result<ParamsMap, String> {
    for name in inputs.keys() {
        if !route.params.iter().any(|param| param.name == name) {
            return Err(format!("unknown parameter {name:?}"));
        }
    }

    let mut parsed: BTreeMap<&str, Value> = BTreeMap::new();
    for param in route.params {
        let value = match inputs.get(param.name) {
            Some(value) => {
                if param.default_on_falsy && is_falsy_value(value) {
                    parse_default(param)?
                } else {
                    Some(parse_param(param, value)?)
                }
            }
            None if param.required => {
                return Err(format!("missing required parameter {:?}", param.name));
            }
            None => parse_default(param)?,
        };
        if let Some(value) = value {
            parsed.insert(param.name, value);
        }
    }

    let mut params = ParamsMap::new();
    for (name, value) in route.fixed_params {
        let value: Value = serde_json::from_str(value)
            .map_err(|error| format!("invalid fixed parameter {name:?}: {error}"))?;
        params.insert((*name).to_owned(), value);
    }

    for param in route.params {
        if param.is_prefix_selector {
            continue;
        }
        let Some(value) = parsed.get(param.name) else {
            continue;
        };
        if param.trim_nonempty {
            let text = text(value, param)?;
            // ECMAScript trim includes BOM and preserves U+0085 NEXT LINE.
            let trimmed = text.trim_matches(|ch: char| {
                ch == '\u{feff}' || (ch != '\u{0085}' && ch.is_whitespace())
            });
            if trimmed.is_empty() {
                return Err(format!(
                    "{} must contain a non-whitespace character",
                    param.name
                ));
            }
            params.insert(param.wire.to_owned(), Value::from(trimmed));
            continue;
        }
        if let Some(selector_name) = param.prefix_selector {
            let selector = parsed
                .get(selector_name)
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("missing required parameter {selector_name:?}"))?;
            let prefix = usize::try_from(selector)
                .ok()
                .and_then(|index| param.prefixes.get(index))
                .copied()
                .ok_or_else(|| format!("unsupported {selector_name} value {selector}"))?;
            let id = text(value, param)?;
            params.insert(
                param.wire.to_owned(),
                Value::String(format!("{prefix}{id}")),
            );
            continue;
        }
        params.insert(param.wire.to_owned(), encode_param(param, value)?);
    }
    for rule in route.conditional_rules {
        let selected = parsed
            .get(rule.selector)
            .and_then(Value::as_str)
            .is_some_and(|value| value == rule.equals);
        if !selected && rule.remove_on_mismatch {
            params.remove(rule.wire);
        }
        if selected && let Some(value) = rule.override_value {
            let value: Value = serde_json::from_str(value).map_err(|error| {
                format!("invalid conditional value for {:?}: {error}", rule.wire)
            })?;
            params.insert(rule.wire.to_owned(), value);
        }
    }
    Ok(params)
}

fn parse_default(param: &HttpParam) -> Result<Option<Value>, String> {
    let Some(default) = param.default else {
        return Ok(None);
    };
    let value: Value = serde_json::from_str(default)
        .map_err(|error| format!("invalid default for {:?}: {error}", param.name))?;
    parse_param(param, &value).map(Some)
}

fn is_falsy_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(value) => !value,
        Value::Number(value) => value.as_f64() == Some(0.0),
        Value::String(value) => value.is_empty(),
        Value::Array(_) | Value::Object(_) => false,
    }
}

fn parse_param(param: &HttpParam, value: &Value) -> Result<Value, String> {
    match param.ty {
        "u64" => parse_u64(text(value, param)?).map(Value::from),
        "string" => Ok(Value::String(text(value, param)?)),
        "bool" => parse_bool(text(value, param)?).map(Value::Bool),
        "json" => match value {
            Value::String(text) => serde_json::from_str(text)
                .map_err(|error| format!("invalid JSON for {:?}: {error}", param.name)),
            other => Ok(other.clone()),
        },
        "u64_list" => {
            let items = list_items(value, param)?;
            items
                .iter()
                .map(|item| parse_u64(text(item, param)?).map(Value::from))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array)
        }
        "string_list" => Ok(Value::Array(
            list_items(value, param)?
                .iter()
                .map(|item| text(item, param).map(Value::String))
                .collect::<Result<Vec<_>, _>>()?,
        )),
        "enum" => {
            let value = text(value, param)?;
            if param.enum_values.contains(&value.as_str()) {
                Ok(Value::String(value))
            } else {
                Err(format!(
                    "invalid value {value:?} for {:?}; expected one of {:?}",
                    param.name, param.enum_values
                ))
            }
        }
        other => Err(format!("unsupported parameter type {other:?}")),
    }
}

fn response_sort_ids(
    route: &HttpRoute,
    inputs: &BTreeMap<String, Value>,
) -> Result<Option<Vec<u64>>, String> {
    let Some(param_name) = route.sort_by_requested_ids else {
        return Ok(None);
    };
    let param = route
        .params
        .iter()
        .find(|param| param.name == param_name)
        .ok_or_else(|| {
            format!(
                "route {:?} sorts by missing parameter {param_name:?}",
                route.id
            )
        })?;
    let value = inputs
        .get(param_name)
        .ok_or_else(|| format!("missing response sort parameter {param_name:?}"))?;
    let parsed = parse_param(param, value)?;
    let ids = parsed
        .as_array()
        .ok_or_else(|| format!("response sort parameter {param_name:?} must be a list"))?
        .iter()
        .map(|value| {
            value
                .as_u64()
                .ok_or_else(|| format!("response sort parameter {param_name:?} must contain IDs"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(ids))
}

fn encode_param(param: &HttpParam, value: &Value) -> Result<Value, String> {
    match param.wire_type {
        "integer" => match param.ty {
            "u64" => Ok(value.clone()),
            "enum" => {
                let number = text(value, param)?
                    .parse::<u64>()
                    .map_err(|_| format!("enum {:?} must be numeric on this wire", param.name))?;
                Ok(Value::from(number))
            }
            _ => Err(format!(
                "parameter {:?} cannot use integer wire type",
                param.name
            )),
        },
        "boolean" => match value {
            Value::Bool(_) => Ok(value.clone()),
            _ => Err(format!("parameter {:?} must be boolean", param.name)),
        },
        "json" => Ok(value.clone()),
        _ => encode_string(param, value),
    }
}

fn encode_string(param: &HttpParam, value: &Value) -> Result<Value, String> {
    let text = match param.ty {
        "u64" => text(value, param)?,
        "string" | "enum" => text(value, param)?,
        "bool" => match value {
            Value::Bool(value) => value.to_string(),
            _ => return Err(format!("parameter {:?} must be boolean", param.name)),
        },
        "json" => serde_json::to_string(value).map_err(|error| error.to_string())?,
        "u64_list" | "string_list" => {
            let items = value
                .as_array()
                .ok_or_else(|| format!("parameter {:?} must be a list", param.name))?;
            match param.encoding {
                "csv" => items
                    .iter()
                    .map(|item| text(item, param))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(","),
                "json_array" => serde_json::to_string(items).map_err(|error| error.to_string())?,
                "json_object_array" => {
                    let key = param.object_key.ok_or_else(|| {
                        format!("parameter {:?} is missing its object key", param.name)
                    })?;
                    let items: Vec<Value> = items.iter().map(|item| json!({ key: item })).collect();
                    serde_json::to_string(&items).map_err(|error| error.to_string())?
                }
                other => return Err(format!("unsupported list encoding {other:?}")),
            }
        }
        other => return Err(format!("unsupported parameter type {other:?}")),
    };
    Ok(Value::String(text))
}

fn list_items(value: &Value, param: &HttpParam) -> Result<Vec<Value>, String> {
    match value {
        Value::Array(items) => Ok(items.clone()),
        Value::String(text) if param.encoding == "csv" => Ok(if text.is_empty() {
            Vec::new()
        } else {
            text.split(',')
                .map(|item| Value::String(item.to_owned()))
                .collect()
        }),
        Value::String(text) => match serde_json::from_str::<Vec<Value>>(text) {
            Ok(items) => Ok(items),
            Err(_) => Ok(text
                .split(',')
                .map(|item| Value::String(item.to_owned()))
                .collect()),
        },
        _ => Err(format!("parameter {:?} must be a list", param.name)),
    }
}

fn text(value: &Value, param: &HttpParam) -> Result<String, String> {
    match value {
        Value::String(value) => Ok(value.clone()),
        Value::Number(value) => Ok(value.to_string()),
        Value::Bool(value) => Ok(value.to_string()),
        Value::Array(items) if items.len() == 1 => text(&items[0], param),
        _ => Err(format!("parameter {:?} must be a scalar", param.name)),
    }
}

fn parse_u64(value: String) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("expected an unsigned integer, got {value:?}"))
}

fn parse_bool(value: String) -> Result<bool, String> {
    match value.as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(format!("expected a boolean, got {other:?}")),
    }
}

fn call_spec(route: &HttpRoute, params: ParamsMap) -> Result<CallSpec, String> {
    let method = http::Method::from_bytes(route.upstream_method.as_bytes())
        .map_err(|_| format!("invalid method {:?}", route.method))?;
    let envelope = match route.envelope {
        "weapi" => EnvelopeId::Weapi,
        "eapi" => EnvelopeId::Eapi,
        "xeapi" => EnvelopeId::Xeapi,
        "plain" | "api" => EnvelopeId::Plain,
        "ncbl" => EnvelopeId::Ncbl,
        other => return Err(format!("unknown envelope {other:?}")),
    };
    let platform_name = route
        .platform_rules
        .iter()
        .find(|rule| {
            params
                .get(rule.selector)
                .and_then(Value::as_str)
                .is_some_and(|value| value == rule.equals)
        })
        .map_or(route.platform, |rule| rule.value);
    let platform = match platform_name {
        "pc" => Platform::Pc,
        "android" => Platform::Android,
        "web" => Platform::Web,
        "osx" => Platform::Osx,
        other => return Err(format!("unknown platform {other:?}")),
    };
    let host = match route.host {
        "envelope" => RequestHost::Envelope,
        "clientlog" => RequestHost::ClientLog,
        "clientlog3" => RequestHost::ClientLog3,
        other => return Err(format!("unknown host {other:?}")),
    };
    let decode = match route.decode {
        "json" => DecodeKind::Json,
        "redirect" => DecodeKind::Redirect,
        other => return Err(format!("unknown decode kind {other:?}")),
    };
    let anti_cheat = match route.anti_cheat {
        "none" => AntiCheat::None,
        "web" => AntiCheat::Web,
        "android" => AntiCheat::Android,
        other => return Err(format!("unknown anti-cheat {other:?}")),
    };
    let mut headers = HeaderMap::new();
    if let Some(rule) = route.user_agent_rules.iter().find(|rule| {
        params
            .get(rule.selector)
            .and_then(Value::as_str)
            .is_some_and(|value| value == rule.equals)
    }) {
        headers.insert(
            http::header::USER_AGENT,
            http::HeaderValue::from_static(rule.value),
        );
    }
    let mut cookie_overrides = BTreeMap::new();
    for rule in route.cookie_rules.iter().filter(|rule| {
        params
            .get(rule.selector)
            .and_then(Value::as_str)
            .is_some_and(|value| value == rule.equals)
    }) {
        cookie_overrides.extend(
            rule.values
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
        );
    }
    Ok(CallSpec {
        label: Cow::Borrowed(route.id),
        path: Cow::Borrowed(route.path),
        method,
        envelope: Some(EnvelopeRef::Id(envelope)),
        platform: Some(platform),
        host,
        params,
        cookie_overrides,
        strip_app_cookies: false,
        headers,
        decode,
        anti_cheat,
        check_token_policy: None,
        idempotent: route.idempotent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(id: &str) -> &'static HttpRoute {
        ROUTES.iter().find(|route| route.id == id).unwrap()
    }

    #[test]
    fn route_falls_back_to_path() {
        let song = route("song.url");
        assert_eq!(song.route, song.path);
        assert!(song.route.starts_with("/api/"));
        assert_eq!(song.method, "GET");
        assert_eq!(song.upstream_method, "POST");
    }

    #[test]
    fn encodes_search_params() {
        let route = route("search.get");
        let mut inputs = BTreeMap::new();
        inputs.insert("keyword".into(), Value::String("海阔天空".into()));
        inputs.insert("search_type".into(), Value::String("1".into()));
        let params = build_params(route, &inputs).unwrap();
        assert_eq!(params["s"], "海阔天空");
        assert_eq!(params["type"], 1);
        assert_eq!(params["limit"], 30);
        assert_eq!(params["offset"], 0);
    }

    #[test]
    fn encodes_song_url_lists() {
        let route = route("song.url");
        let mut inputs = BTreeMap::new();
        inputs.insert("ids".into(), Value::String("1,2".into()));
        inputs.insert("br".into(), Value::String("320000".into()));
        let params = build_params(route, &inputs).unwrap();
        assert_eq!(params["ids"], "[1,2]");
        assert_eq!(params["br"], 320000);
    }

    #[test]
    fn sorts_song_url_responses_by_requested_ids() {
        let route = route("song.url");
        assert_eq!(route.sort_by_requested_ids, Some("ids"));

        let inputs = BTreeMap::from([("ids".into(), Value::String("3,1,2".into()))]);
        let ids = response_sort_ids(route, &inputs).unwrap().unwrap();
        let mut body = json!({
            "data": [{"id": 2}, {"id": 3}, {"id": 1}],
            "result": [{"id": 1}, {"id": 2}, {"id": 3}]
        });

        response::sort_by_requested_ids(&mut body, &ids);

        assert_eq!(body["data"][0]["id"], 3);
        assert_eq!(body["data"][1]["id"], 1);
        assert_eq!(body["data"][2]["id"], 2);
        assert_eq!(body["result"][0]["id"], 3);
        assert_eq!(body["result"][1]["id"], 1);
        assert_eq!(body["result"][2]["id"], 2);
    }

    #[test]
    fn reads_identity_cookies_and_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            http::header::COOKIE,
            "MUSIC_U=u-token; MUSIC_A=a-token; NMTID=x".parse().unwrap(),
        );
        let identity = Identity::from_headers(&headers).unwrap();
        assert_eq!(identity.music_u.as_deref(), Some("u-token"));
        assert_eq!(identity.music_a.as_deref(), Some("a-token"));
        assert_eq!(identity.key(), "u=u-token;a=a-token");

        let mut headers = HeaderMap::new();
        headers.insert("music_u", "direct".parse().unwrap());
        let identity = Identity::from_headers(&headers).unwrap();
        assert_eq!(identity.music_u.as_deref(), Some("direct"));
        assert!(identity.music_a.is_none());
    }

    #[test]
    fn splits_check_token_controls_from_business_query() {
        let (query, controls) =
            split_controls(Some("ids=1&anticheat=android&checkToken=abc&br=320000"));
        assert_eq!(query.as_deref(), Some("ids=1&br=320000"));
        assert_eq!(controls.requested.as_deref(), Some("android"));
        assert_eq!(controls.check_token.as_deref(), Some("abc"));
    }

    #[test]
    fn selects_endpoint_and_override_modes() {
        let song = route("song.url");
        assert_eq!(select_mode(song, None).unwrap(), RequestTokenMode::None);
        assert_eq!(
            select_mode(song, Some("random")).unwrap(),
            RequestTokenMode::Random
        );
        assert!(select_mode(song, Some("bogus")).is_err());

        let comment = route("comment.add");
        assert_eq!(
            select_mode(comment, None).unwrap(),
            RequestTokenMode::Android
        );
        assert_eq!(
            select_mode(comment, Some("none")).unwrap(),
            RequestTokenMode::None
        );
    }

    #[test]
    fn forwards_only_ip_headers() {
        let mut source = HeaderMap::new();
        source.insert("x-forwarded-for", "203.0.113.1".parse().unwrap());
        source.append("x-forwarded-for", "203.0.113.2".parse().unwrap());
        source.insert("x-real-ip", "203.0.113.3".parse().unwrap());
        source.insert("authorization", "secret".parse().unwrap());
        let mut target = HeaderMap::new();
        forward_ip_headers(&source, &mut target);
        assert_eq!(target.get_all("x-forwarded-for").iter().count(), 2);
        assert_eq!(target["x-real-ip"], "203.0.113.3");
        assert!(target.get("authorization").is_none());
    }

    #[test]
    fn rejects_missing_required() {
        let route = route("song.url");
        let error = build_params(route, &BTreeMap::new()).unwrap_err();
        assert!(error.contains("ids"), "{error}");
    }

    #[test]
    fn encodes_comment_prefix_and_fixed_params() {
        let route = route("comment.add");
        let mut inputs = BTreeMap::new();
        inputs.insert("resource_type".into(), Value::from(2));
        inputs.insert("resource_id".into(), Value::String("00017".into()));
        inputs.insert("content".into(), Value::String("hello".into()));
        let params = build_params(route, &inputs).unwrap();
        assert_eq!(params["threadId"], "A_PL_0_00017");
        assert_eq!(params["content"], "hello");
        assert_eq!(params["resourceType"], "0");
        assert_eq!(params["expressionPicId"], "-1");
        assert_eq!(params["bubbleId"], "-1");
        assert!(!params.contains_key("resource_type"));
    }

    #[test]
    fn applies_song_quality_wire_conditions() {
        let song_route = route("song.url.v1");
        let mut inputs = BTreeMap::from([
            ("ids".into(), json!([9, 4])),
            ("level".into(), json!("sky")),
        ]);
        let params = build_params(song_route, &inputs).unwrap();
        assert_eq!(params["immerseType"], "c51");
        assert_eq!(params["encodeType"], "flac");

        inputs.insert("level".into(), json!("vivid"));
        inputs.insert("encode_type".into(), json!("flac"));
        let params = build_params(song_route, &inputs).unwrap();
        assert_eq!(params["encodeType"], "mp3");
        assert!(!params.contains_key("immerseType"));

        let download = route("song.download.url");
        let inputs = BTreeMap::from([
            ("song_id".into(), json!(9)),
            ("level".into(), json!("vivid")),
        ]);
        let params = build_params(download, &inputs).unwrap();
        assert_eq!(params["immerseType"], "c51");
    }

    #[test]
    fn preserves_truthy_zero_query_strings_for_playlist_defaults() {
        let route = route("playlist.detail");
        let inputs = BTreeMap::from([
            ("playlist_id".into(), json!(17)),
            ("recent_subscriber_count".into(), json!("0")),
        ]);
        let params = build_params(route, &inputs).unwrap();
        assert_eq!(params["n"], 100000);
        assert_eq!(params["s"], "0");
    }

    #[test]
    fn applies_default_on_falsy_and_trim_nonempty() {
        let search = route("search.get");
        let mut inputs = BTreeMap::new();
        inputs.insert("keyword".into(), Value::String("test".into()));
        inputs.insert("search_type".into(), Value::String("1".into()));
        inputs.insert("limit".into(), Value::from(0));
        let params = build_params(search, &inputs).unwrap();
        assert_eq!(params["limit"], 30);

        inputs.insert("limit".into(), Value::String("0".into()));
        let params = build_params(search, &inputs).unwrap();
        assert_eq!(params["limit"], 0);

        let upload = route("device.info.center.upload");
        let mut blank = BTreeMap::new();
        blank.insert(
            "device_name".into(),
            Value::String("\u{feff} \u{2029}".into()),
        );
        assert!(build_params(upload, &blank).is_err());

        let mut trimmed = BTreeMap::new();
        trimmed.insert("device_name".into(), Value::String(" Desk ".into()));
        let params = build_params(upload, &trimmed).unwrap();
        assert_eq!(params["deviceName"], "Desk");
    }

    #[test]
    fn builds_playback_call_specs_with_host_and_ncbl() {
        let weblog = route("playback.weblog");
        let spec = call_spec(weblog, ParamsMap::new()).unwrap();
        assert_eq!(spec.platform, Some(Platform::Osx));
        assert_eq!(spec.host, RequestHost::ClientLog);

        let upload = route("playback.upload");
        let spec = call_spec(upload, ParamsMap::new()).unwrap();
        assert!(matches!(
            spec.envelope,
            Some(EnvelopeRef::Id(EnvelopeId::Ncbl))
        ));
        assert_eq!(spec.host, RequestHost::ClientLog3);
    }

    #[test]
    fn vivid_download_uses_android_profile_and_upstream_user_agent() {
        let route = route("song.download.url");
        let inputs = BTreeMap::from([
            ("song_id".into(), json!(9)),
            ("level".into(), json!("vivid")),
        ]);
        let params = build_params(route, &inputs).unwrap();
        let spec = call_spec(route, params).unwrap();

        assert_eq!(spec.platform, Some(Platform::Android));
        assert_eq!(
            spec.headers[http::header::USER_AGENT],
            "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)"
        );
        assert_eq!(spec.cookie_overrides["os"], "android");
        assert_eq!(spec.cookie_overrides["appver"], "9.5.61");
    }
}
