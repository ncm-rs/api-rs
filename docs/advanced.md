# 进阶用法

## 自定义 Transport

`ncm-core`、`ncm-api` 和 `ncm-flows` 默认通过 `reqwest-transport` feature 使用 reqwest。关闭它后，可以用 `ncm_core::Client::builder().transport(...)` 注入自己的实现。未注入时使用仅支持本地 IP 明文 HTTP 的 `TcpTransport`；`ncm-transport-reqwest` 继续提供 `ReqwestTransport` 的导入入口。

实现要遵守 `Transport` 的契约：收发原始字节，不合并 cookie、不跟随重定向、不自动解压、不重试；返回状态码、响应头和原始正文。内置 transport 的响应正文上限为 64 MiB，eapi 和 xeapi 解密与解压后的正文上限为 128 MiB。

FFI 宿主侧的自定义 transport 见 [FFI 的自定义 Transport](ffi.md#自定义-transport)。

## 调用未注册的接口

```rust
use ncm_core::EnvelopeId;

let response: ncm_core::ApiResponse<serde_json::Value> = client
    .raw("/api/some/new/endpoint")
    .param("id", "1")
    .envelope(EnvelopeId::Eapi)
    .execute(&mut session)
    .await?;
```

`raw` 与 typed API 共用 cookie、device id、CSRF、NMTID、xeapi 会话和错误处理。raw 调用默认只发送一次，确认请求可安全重放时可使用 `.idempotent(true)`。

`.param("limit", 30)` 会向 eapi/weapi 发送 JSON 整数，`.param("id", "1")` 会发送字符串。自定义 `RequestParams` 或信封使用的 `ParamsMap` 现为 `BTreeMap<String, serde_json::Value>`；旧的 `BTreeMap<String, String>` 仍可直接传给 `RawCall::params`，构造空 map 时可显式使用 `ParamsMap::new()`。UniFFI 的 `raw_call` 接受字符串字典，类型化的宿主方法通过各自的 builder 编码参数。
