# AGENTS.md

面向在本仓库工作的编码代理与贡献者。用户指令优先于本文件；本文件与代码冲突时，以代码和 CI 为准。

工作流、提交信息、PR 和文档撰写约定见 [贡献指南](CONTRIBUTING.md)。

## 注释规范

注释的目标是让下一个人能安全地改这段代码。它解释**契约、约束和原因**，不记录过程。

### 该写什么

- **契约**：前置条件、后置条件、错误语义。例如「`None` 表示上游没有返回 URL」。
- **约束与不变量**：例如 `Transport` 不允许管理 cookie、跟随重定向、自动解压。
- **非显然的原因**：为什么这里必须用 raw 字节、为什么先解密再 gunzip、为什么 key 不能 base64 解码。
- **带有明确待办内容的 `TODO`**：写清要做什么、在什么条件下做。

### 不要写什么

- 日期、版本号、实验记录、调试过程（「实测 2026-12-10 …」「我试了两次…」）。
- 对代码的复述（`// increment i`、`// return the value`）。
- 变更历史（git 已经记录）。
- 被注释掉的代码；不需要就删。
- 在公共文档注释里写内部研究结论；这类内容放 `README.md`、设计文档或测试名里。

### 形式

- `///` 用于公共 API，`//` 用于实现内部，`//!` 用于模块顶部。
- 首行一句话说明「做什么」，空行后再写约束、错误、细节。
- 错误语义值得写时用 `# Errors`；只有真的会 panic 才写 `# Panics`。
- 示例只在用法不明显时写，并且必须能编译（doctest 或 `examples/`）。
- 手写 Rust 的注释与文档用英文；`docs/api/*.md` 的正文用中文（会进入 rustdoc 与 OpenAPI）。
- 协议名、字段保留原始拼写：`weapi` / `eapi` / `xeapi`、`MUSIC_U`、`encodeType`。

### 示例

不好的注释——记录了研究过程，且会过期：

```rust
/// 文档把它记为 302 流程的第一步；实测（2026-12-10）它直接返回 JSON，
/// 真正的 302 行为没有复现出来。
pub async fn download_url(client: &Client, song_id: u64) -> Result<String, Error> {
    todo!()
}
```

好的注释——描述行为与调用方需要知道的语义：

```rust
/// Resolve a download URL for one track.
///
/// # Errors
///
/// Returns `Error::Decode` when the upstream omits the URL.
pub async fn download_url(client: &Client, song_id: u64) -> Result<String, Error> {
    todo!()
}
```

`TODO` 只写待办，不写背景故事：

```rust
// TODO(single-flight): coalesce concurrent first xeapi calls.
```

而不是：

```rust
// TODO: 之前发现并发时会重复握手，2026-12-10 测过，先这样吧。
```

### 安全注释

项目目前没有 `unsafe`。今后若出现，每个 `unsafe` 块必须有 `// SAFETY:`，说明它依赖的不变量，而不是复述代码。

### 生成代码的注释

`crates/ncm-api/Cargo.toml`、`crates/ncm-api/src/lib.rs`、`crates/ncm-api/src/types.rs`、
`crates/ncm-api/src/generated/` 和 `openapi/openapi.json` 由生成器维护。
修改 `docs/api/` 的源文档或 `crates/ncm-gen` 的模板后运行以下命令。

```bash
cargo run -p ncm-gen
```

## spec 与生成物

- `docs/api/<category>.md` 是 API 的事实来源：一页一个 category，每个 API 一个 `##` 小节；参数写成 Electron 风格 bullet，协议元数据放在 HTML 注释里的 TOML fence。模板见 `docs/styleguide.md`。
- `docs/api/enums/<name>.md` 与 `docs/api/structs/<name>.md` 保存共享枚举与响应结构，一个类型一页。
- 写操作在元数据里标 `idempotent = false`。生成的调用默认 `true`，raw 调用默认 `false`。
- 参数名分两层：`name` 是本项目名字（生成 Rust 字段/setter），`wire` 是 NCM 实际参数名，省略时相同；`encoding` 是 `scalar` / `csv` / `json_array`。
- 生成物提交进仓库，带 `@generated` 头；生成器会调用 `rustfmt`，因此 `cargo fmt --all` 不应改动它们。
- 从文档删除 API 后，生成器会清理 `crates/ncm-api/src/generated/` 下多余的文件。

## 常用命令

```bash
cargo test --locked --workspace
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked -p ncm-gen -- --check
python3 tests/python/smoke_test.py          # 需要先生成 bindings/python
```

CI 还会运行最低 Rust 版本检查、Windows 测试、feature 矩阵和 Python FFI 冒烟测试。具体命令见 [CI 工作流](.github/workflows/ci.yml)。

真实上游示例（会发网络请求；境外/机房 IP 可能返回 `460`）：

```bash
cargo run -p ncm-api --example real_search -- 海阔天空
cargo run -p ncm-api --example real_song_url_v1 -- 33894312
cargo run -p ncm-flows --example real_download_url -- 33894312
cargo run -p ncm-flows --example real_register
```

## 设计约束

只为已有调用方或运行时消费者引入抽象、元数据和 registry。

### Crate 职责

- **`ncm-core`** 负责通用协议管线，包括信封、协议握手、会话与 cookie、重试和错误归一化。业务端点的路径、字段和专属状态更新由 API spec 和 flow 定义。未知 API 走 `Client::raw`，与 typed API 共用这条管线。
- **`ncm-api`** 提供由 `docs/api/` 生成的单请求 builder 和响应类型。pc/android/web 是同一 crate 的 API 元数据。
- **`ncm-flows`** 编排多步操作，负责端点专属的会话参数派生和响应状态更新。需要这些步骤的操作即使只发一次请求，也归此 crate。
- **`ncm-crypto`** 实现编解码、加解密和凭据派生算法。调用方负责提供输入、发起请求和持久化状态。
- **`ncm-transport-reqwest`** 提供 reqwest/rustls 适配器入口。`Transport` 收发 HTTP 字节，返回状态码、响应头和原始正文。cookie 合并、重定向、协议解压和重试由协议层决定。
- **`ncm-gen`** 从 spec 生成 Rust 与 OpenAPI。
- **`ncm-ffi`** 负责 UniFFI 和宿主类型转换，业务操作复用已有 builder 和 flow。

### 会话流程

`Client` 是不可变配置，不持有会话。单请求可以用 `&mut Session` 串行执行；需要并发时
把 `Session` 包进 `SessionStore`，用 `execute_store` / `send_store`。store 读快照、
响应后只提交差异，同一 store 可以有多个在途请求；`replace` 递增 epoch，旧响应的写入
会被丢弃。FFI 的 `NcmClient` 和 `NcmSession` 对应这两层，方法显式接收 session。

匿名注册的 `register_anonimous()` builder 接收调用方传入的 `username`，返回响应中的 `token`。
`ncm_flows::identity::register_anonymous` 从 `session.device_id` 派生用户名，使用生成的
builder 发请求，并把 `MUSIC_A` 写回同一个 session。响应中的 `Set-Cookie` 由 core 按通用
规则合并。

## Git

提交范围、commit 格式和暂存区核对步骤见 [贡献指南的提交与 PR](CONTRIBUTING.md#提交与-pr)。
