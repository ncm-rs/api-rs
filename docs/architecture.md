# 架构

项目把"接口定义"和"协议实现"分开：`docs/api/` 里的 Markdown 是接口的事实来源，`ncm-gen` 把它变成 Rust 类型、OpenAPI 和本站的接口参考；运行时行为则分布在几个职责单一的 crate 里。

## 生成链路

```mermaid
flowchart LR
    spec["docs/api/&lt;category&gt;.md"] --> gen["ncm-gen"]
    gen --> rust["crates/ncm-api/src/generated/*.rs"]
    gen --> routes["crates/ncm-http/src/routes.rs"]
    gen --> openapi["openapi/openapi.json"]
    gen --> site["本站的 /api/ 与 /docs/"]
```

- 参数、返回类型、信封和平台等机器可读信息来自每个 `##` 小节里的 TOML 元数据；可见的 bullet 和正文进入文档。
- 生成物提交进仓库，CI 用 `cargo run -p ncm-gen -- --check` 检查是否过期。
- 同一个 spec 同时决定 Rust builder、OpenAPI 和站点，三者不会各自漂移。

## 项目结构

```
crates/
├── ncm-core                pipeline、信封、session、transport trait
├── ncm-crypto              weapi / eapi / xeapi 算法
├── ncm-transport-reqwest   HTTPS transport 的兼容入口
├── ncm-api                 从接口文档生成的单请求 builder 和响应类型
├── ncm-flows               校验业务结果、编排请求和更新端点专属状态
├── ncm-ffi                 UniFFI facade
├── ncm-http                HTTP 路由与参数解析
└── ncm-gen                 文档 -> Rust + OpenAPI + 站点数据
web/                        Astro 文档站点
docs/api/                   API 参考（事实来源）
openapi/openapi.json        生成的 OpenAPI 3.1
```

迁移接口时，crate 的分工、响应处理和 feature 依赖以[贡献指南的 crate 职责](CONTRIBUTING.md#crate-职责)为准。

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
| `ncm-http` | 按生成的路由表解析 HTTP 参数，组装 `CallSpec`，不复制协议逻辑 |

`Transport` 的边界是字节：cookie 合并、重定向、协议解压和重试都由协议层决定，换 transport 不会改变这些语义。

## 文档即源

`docs/api/` 是 API 面的事实来源：

```
docs/api/
├── song.md                 一个 category 一页，每个接口一个 `##` 小节
├── search.md
├── ...
├── enums/                  一个枚举一页
└── structs/                一个响应结构一页
```

可见部分是 Electron 风格的 Markdown（标题、参数 bullet、Returns）。prose 表达不了的协议元数据放在紧跟标题的隐藏 TOML 块里：

````markdown
## `song.url.v1()`

<!--
```TOML ncm
path = "/api/song/enhance/player/url/v1"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `level` `string` - 音质等级。

**Returns** `Promise<SongUrlItem[]>`
````

`cargo run -p ncm-gen` 会重新生成 Rust crate、OpenAPI 与站点数据。写法和元数据规则见 [API 文档格式](styleguide.md)。

## 会话模型

`Client` 是不可变配置，不持有会话。调用方拥有 `Session`，并显式传给每次请求：

- 单请求：`&mut Session` 串行执行；
- 并发：把 `Session` 包进 `SessionStore`，使用 `execute_store` / `send_store`。store 读快照，响应后只提交差异，同一 store 可以同时有多个在途请求；
- `replace` 递增 epoch，旧响应晚到时写入会被丢弃；旧请求在回写前会得到 `Error::SessionChanged`，已发送的写操作仍可能在上游完成；
- 导出的会话 JSON 含有 device id、cookie 和 xeapi 会话，请按凭证保存。

FFI 的 `NcmClient` / `NcmSession` 对应这两层，方法显式接收 session。

## 新增一个接口

1. 在 `docs/api/<category>.md` 增加一个 `## \`id()\`` 小节，按 [API 文档格式](styleguide.md) 写元数据、参数 bullet 和正文。
2. 运行 `cargo run -p ncm-gen`，提交生成的 Rust 与 OpenAPI。
3. 需要多步编排或会话派生时，把流程加到 `ncm-flows`，不要在 builder 里做。
4. 运行 `cargo test --locked --workspace` 和 `cargo clippy --locked --workspace --all-targets -- -D warnings`。

接口需要登录时在元数据里标 `auth = "authenticated"`；写操作标 `idempotent = false`，生成器只对幂等调用做一次重试。
