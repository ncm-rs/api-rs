# ncm-api-rs

一个非官方、类型化的 Rust 网易云音乐（NCM）私有 API 客户端。

- **类型化 builder**，由手写 Markdown 文档生成
- **`weapi` / `eapi` / `xeapi`** 信封，包含 xeapi 的 X25519 握手
- **可替换 transport**，默认由 `reqwest` + rustls 收发 HTTP 字节
- **身份与会话**：匿名注册、cookie/device 持久化、NMTID 处理
- **业务流程**由 `ncm-flows` 编排，包括匿名身份写回与下载地址提取
- **实验性 UniFFI 绑定**与生成的 OpenAPI

> **非官方，且尚不稳定。** 本项目与网易无关联，使用的是无公开承诺的私有接口，
> 上游随时可能变更。请在所在司法辖区确认合规后再使用。

## 状态

Pre-1.0。目前实现了 15 个单请求接口，其中 eapi、xeapi、匿名注册与下载地址已对真实上游验证；
公开的 Rust API 仍可能在 minor 版本中变化。工作区的最低支持版本为 Rust 1.88。

| 领域 | 状态 |
| --- | --- |
| 信封 | `weapi`、`eapi`、`xeapi`、明文 `api` |
| xeapi 握手 | `/api/bsr/sk/get` 已实现并验证 |
| Transport | 默认使用 `reqwest` + rustls，重定向、cookie、解压与重试由协议层处理 |
| 身份 | 匿名注册、`MUSIC_A` / `MUSIC_U`、`NMTID` |
| 会话 | JSON 导出/导入（device id、cookie、xeapi 会话） |
| FFI | 类型化 UniFFI facade，Python 冒烟测试，实验性 |
| OpenAPI | 与 Rust 代码由同一份文档生成 |

| 领域 | 可调用的接口 |
| --- | --- |
| 歌曲 | `song.detail`、`song.url`、`song.url.v1`、`song.download.url`、`song.music.detail`、`song.dynamic.cover`、`song.wiki.summary` |
| 歌单 | `playlist.detail`、`playlist.catlist`、`playlist.hot` |
| 用户与身份 | `user.account`、`user.level`、`register.anonimous` |
| 搜索与评论 | `search.get`、`comment.add` |

例如，`client.song_detail().ids([9, 4]).execute(&mut session).await?.into_result()?`
返回含 `songs` 和 `privileges` 的 JSON 对象。歌曲与歌单接口的参数见[歌曲文档](docs/api/song.md)和[歌单文档](docs/api/playlist.md)。

差分测试记录了与 api-enhanced 的已知差异。例如 `song.url` 保留服务端返回顺序，`search.get` 尚未迁移语音搜索分支，`comment.add` 的资源标识也与 JS 模块构造的 `threadId` 不同。具体请求和返回值见[契约测试](crates/ncm-api/tests/api_enhanced.rs)。

## 安装

尚未发布到 crates.io，先克隆仓库，再用 path 依赖：

```bash
git clone https://github.com/ncm-rs/api-rs.git
cd api-rs
cargo build --workspace
```

在其他 crate 中依赖 workspace 里的各个 crate：

```toml
[dependencies]
ncm-api = { path = "../api-rs/crates/ncm-api" }
ncm-core = { path = "../api-rs/crates/ncm-core" }
ncm-flows = { path = "../api-rs/crates/ncm-flows" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

> 目前不要直接用 `git = "https://github.com/ncm-rs/api-rs"`：这个 GitHub 仓库使用
> SHA-256 object format，当前 Cargo 的 git 客户端会报 `client sha1, server sha256`。
> 等仓库迁移到 SHA-1 或发布到 crates.io 后，才能直接写 git 依赖。

## 快速开始

```rust
use ncm_api::prelude::*;
use ncm_api::{Client, Level};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let mut session = client.new_session();

    // 公开接口用匿名身份即可。
    ncm_flows::identity::ensure_anonymous(&client, &mut session).await?;

    let items = client
        .song_url_v1()
        .ids([33894312])
        .level(Level::Exhigh)
        .execute(&mut session)
        .await?
        .into_result()?;

    println!("{:?}", items.first().and_then(|item| item.url.as_deref()));
    Ok(())
}
```

持久化会话，下一次启动复用同一个设备身份：

```rust
let saved = session.to_json()?;
// ... 下次启动
let mut session = ncm_core::Session::from_json(&saved)?;
```

`Client` 可以复用于多个身份。串行调用传 `&mut Session`。同一身份需要并发时，用
`ncm_core::SessionStore::new(session)` 创建共享会话，调用 builder 的 `execute_store(&store)`。
调用 `store.replace(...)` 后，旧请求在回写前会得到 `Error::SessionChanged`。
已发送的写操作仍可能在上游完成。
导出的 JSON 含有会话凭证，请按凭证保存。

### 自定义 Transport

`ncm-core`、`ncm-api` 和 `ncm-flows` 都通过默认 feature 开启 `reqwest-transport`。关闭它后，可以用
`ncm_core::Client::builder().transport(...)` 注入自己的实现。未注入时使用仅支持本地 IP
明文 HTTP 的 `TcpTransport`。`ncm-transport-reqwest` 继续提供 `ReqwestTransport` 的导入入口。
内置 transport 的响应正文上限为 64 MiB，eapi 和 xeapi 解密与解压后的正文上限为 128 MiB。

### 调用未注册的接口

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

`.param("limit", 30)` 会向 eapi/weapi 发送 JSON 整数，`.param("id", "1")` 会发送字符串。
自定义 `RequestParams` 或信封使用的 `ParamsMap` 现为 `BTreeMap<String, serde_json::Value>`。
旧的 `BTreeMap<String, String>` 仍可直接传给 `RawCall::params`。构造空 map 时可显式使用 `ParamsMap::new()`。
UniFFI 的 `raw_call` 接受字符串字典，类型化的宿主方法通过各自的 builder 编码参数。

## FFI（实验性）

`ncm-ffi` 提供类型化的异步 facade：API 方法导出为 Python `await`、Kotlin `suspend`、
Swift `async`。HTTP 栈仍用 reqwest + Tokio，由 UniFFI 的 `async_runtime = "tokio"`
桥接；`NcmClient` 不再持有 runtime。绑定不提交进仓库，由生成器产出。

```bash
cargo build -p ncm-ffi
cargo run -p ncm-ffi --bin uniffi-bindgen -- generate \
    --library target/debug/libncm_ffi.so --language python --out-dir bindings/python
cp target/debug/libncm_ffi.so bindings/python/
python3 tests/python/smoke_test.py
```

Windows 使用 `target/debug/ncm_ffi.dll`，macOS 使用 `target/debug/libncm_ffi.dylib`。
将对应的库复制到 `bindings/python`，再用本机的 Python 运行测试。

```python
import asyncio
import ncm_ffi

async def main():
    client = ncm_ffi.NcmClient("pc")
    session = client.new_session()
    await client.ensure_anonymous(session)

    items = await client.song_url(
        session, ncm_ffi.SongUrlArgs(id=[33894312], br=None)
    )
    print(items[0].url)

    saved = session.to_json()
    restored = ncm_ffi.NcmSession.from_json(saved)
    items = await client.song_url(
        restored, ncm_ffi.SongUrlArgs(id=[33894312], br=None)
    )

asyncio.run(main())
```

`NcmClient` 只管配置，`NcmSession` 才是身份。一个 client 可以创建任意多个 session，
宿主可以把同一个 session 并发传给多个调用；不同 session 完全独立。`NcmSession` 的
`to_json` / `replace_json` / `from_json` 仍是同步方法。

### 自定义 Transport

宿主可以用 `FfiTransport` 替换内置 reqwest：

```python
class HostTransport(ncm_ffi.FfiTransport):
    async def execute(self, request):
        # request.method / url / headers / body
        # return ncm_ffi.FfiResponse(status=..., headers=..., body=...)
        ...

# 让 async transport 回调能在 asyncio 事件循环上运行
ncm_ffi.uniffi_set_default_event_loop(asyncio.get_running_loop())

client = ncm_ffi.NcmClient.with_transport("pc", HostTransport())
```

实现必须遵守 `ncm_core::Transport` 的契约：

- 原样发送请求，不合并 cookie、不跟随重定向、不自动解压、不重试；
- 返回状态码、响应头和原始 body；
- 用 header 列表而不是 map，保留重复的 `Set-Cookie`；
- 实现必须线程安全，因为同一个 client 可能被并发调用。

`with_base_url_and_transport` 可以在测试或代理场景下同时指定 origin。
FFI 面是精选的，且仍是 pre-1.0，尚未覆盖全部接口。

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

可见部分是 Electron 风格的 Markdown（标题、参数 bullet、Returns）。prose 表达不了的
协议元数据放在紧跟标题的隐藏 TOML 块里：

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

`cargo run -p ncm-gen` 会重新生成 Rust crate 与 `openapi/openapi.json`。
模板和元数据规则见 [`docs/styleguide.md`](docs/styleguide.md)。

## 项目结构

```
crates/
├── ncm-core                pipeline、信封、session、transport trait
├── ncm-crypto              weapi / eapi / xeapi 算法
├── ncm-transport-reqwest   HTTPS transport 的兼容入口
├── ncm-api                 从接口文档生成的单请求 builder 和响应类型
├── ncm-flows               校验业务结果、编排请求和更新端点专属状态
├── ncm-ffi                 UniFFI facade
└── ncm-gen                 文档 -> Rust + OpenAPI 生成器
docs/api/                   API 参考（事实来源）
openapi/openapi.json        生成的 OpenAPI 3.1
```

迁移接口时，crate 的分工、响应处理和 feature 依赖以[贡献指南的 crate 职责](docs/CONTRIBUTING.md#crate-职责)为准。

## 开发

```bash
cargo test --locked --workspace
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked -p ncm-gen -- --check
```

CI 覆盖 Linux 和 Windows 的 Rust 测试与 Python FFI 冒烟测试，还会检查最低 Rust 版本与 feature 矩阵。

生成物提交进仓库，并由 `rustfmt` 格式化；不要手改
`crates/ncm-api/src/generated/**` 或 `openapi/openapi.json`。

真实上游示例（需要网络；`460 cheating` 表示出口 IP 被上游风控）：

```bash
cargo run -p ncm-api --example real_search -- 海阔天空
cargo run -p ncm-api --example real_song_url_v1 -- 33894312
cargo run -p ncm-flows --example real_download_url -- 33894312
cargo run -p ncm-flows --example real_register
```

贡献流程、提交格式与撰写规范见 [贡献指南](docs/CONTRIBUTING.md)。
代理工作约定见 [`AGENTS.md`](AGENTS.md)，API 文档格式见 [`docs/styleguide.md`](docs/styleguide.md)。

## 尚未实现

- 登录流程（二维码、手机号/邮箱）
- 易盾 v3 provider；v2 需要宿主注入
- 上传 / NOS 直传 / NCBL 听歌打卡
- 提供生成 OpenAPI 的 HTTP server
- FFI facade 由文档生成；Kotlin/Swift 绑定的 CI
- 全量接口覆盖。迁移基准是 api-enhanced 固定提交的 459 个 `module/*.js`，包含单请求接口和多步业务模块。[上游模块目录](https://github.com/NeteaseCloudMusicApiEnhanced/api-enhanced/tree/36b89371d093e687a8dd6c7181368b080181ecce/module)

## 许可证

MIT，见 [`LICENSE`](LICENSE)。

本项目是独立客户端，不附带任何网易资产或凭证。
