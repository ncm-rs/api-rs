# 架构

项目把"接口定义"和"协议实现"分开：`docs/api/` 里的 Markdown 是接口的事实来源，`ncm-gen` 把它变成 Rust 类型、OpenAPI 和本站的接口参考；运行时行为则分布在几个职责单一的 crate 里。

## 生成链路

```
docs/api/<category>.md ──► ncm-gen ──► crates/ncm-api/src/generated/*.rs
                              │          openapi/openapi.json
                              └────────► 本站的 /api/ 与 /docs/
```

- 参数、返回类型、信封和平台等机器可读信息来自每个 `##` 小节里的 TOML 元数据；可见的 bullet 和正文进入文档。
- 生成物提交进仓库，CI 用 `cargo run -p ncm-gen -- --check` 检查是否过期。
- 同一个 spec 同时决定 Rust builder、OpenAPI 和站点，三者不会各自漂移。

## Crate 职责

| Crate | 职责 |
| --- | --- |
| `ncm-core` | 信封、协议握手、会话与 cookie、重试、错误归一化；不包含业务端点 |
| `ncm-api` | 由 spec 生成的单请求 builder 与响应类型；pc / android / web 记录为元数据 |
| `ncm-flows` | 编排多步操作，负责端点专属的会话参数派生和响应状态更新 |
| `ncm-crypto` | 编解码、加解密与凭据派生；无 I/O，可独立用 golden vector 测试 |
| `ncm-transport-reqwest` | reqwest/rustls 适配器；只收发字节，不管理 cookie、重定向或解压 |
| `ncm-gen` | 从 spec 生成 Rust、OpenAPI 与文档站点 |
| `ncm-ffi` | UniFFI 与宿主类型转换，复用已有 builder 和 flow |

`Transport` 的边界是字节：cookie 合并、重定向、协议解压和重试都由协议层决定，换 transport 不会改变这些语义。

## 会话模型

`Client` 是不可变配置，不持有会话。调用方拥有 `Session`，并显式传给每次请求：

- 单请求：`&mut Session` 串行执行；
- 并发：把 `Session` 包进 `SessionStore`，使用 `execute_store` / `send_store`。store 读快照，响应后只提交差异，同一 store 可以同时有多个在途请求；
- `replace` 递增 epoch，旧响应晚到时写入会被丢弃。

FFI 的 `NcmClient` / `NcmSession` 对应这两层，方法显式接收 session。

## 新增一个接口

1. 在 `docs/api/<category>.md` 增加一个 `## \`id()\`` 小节，按 [API 文档格式](styleguide.md) 写元数据、参数 bullet 和正文。
2. 运行 `cargo run -p ncm-gen`，提交生成的 Rust 与 OpenAPI。
3. 需要多步编排或会话派生时，把流程加到 `ncm-flows`，不要在 builder 里做。
4. 运行 `cargo test --locked --workspace` 和 `cargo clippy --locked --workspace --all-targets -- -D warnings`。

接口需要登录时在元数据里标 `auth = "authenticated"`；写操作标 `idempotent = false`，生成器只对幂等调用做一次重试。
