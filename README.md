# ncm-api-rs

一套协议实现，多语言调用网易云音乐（NCM）私有 API：Rust、Python、Kotlin、Swift 与 HTTP。

签名、信封、会话和重试都在 Rust core 里；Python / Kotlin / Swift 通过 UniFFI 绑定复用，
其他语言直接走 `ncm-http`。多步业务流程（听歌打卡、匿名注册、下载地址提取）由
`ncm-flows` 编排。接口文档、OpenAPI 和 Rust 代码来自同一份 Markdown；没建模的接口走 raw。

- **请求参数有类型**：一个接口一个 builder，必填参数由 typestate 约束，编译期发现漏传；
  响应模型按接口逐步补齐，没建模的保留 JSON
- **协议细节内置**：`weapi`、`eapi`、`xeapi` 与明文 `api`，含 xeapi 的 X25519 握手、
  cookie 合并和 NMTID 重试
- **会话与身份**：匿名注册、`MUSIC_A` / `MUSIC_U`、cookie 与 device 持久化，
  支持并发 store
- **多语言绑定**：UniFFI 导出异步 Python / Kotlin / Swift 绑定，宿主自己管理 session
- **HTTP 服务**：`ncm-http` 把同一套接口暴露为普通路由，参数使用 API 文档里的名字，
  可直接用 curl 调
- **文档即源**：每个接口一页 Markdown，生成 builder、OpenAPI 与站点接口参考，
  不会各说各话

> **非官方，目前为 pre-1.0，尚不稳定。** 本项目与网易无关联，使用的是无公开承诺的私有接口，
> 上游随时可能变更。请在所在司法辖区确认合规后再使用。

## 状态

Pre-1.0。目前实现了 231 个单请求接口，其中 eapi、xeapi、匿名注册与下载地址已对真实上游验证；公开的 Rust API 仍可能在 minor 版本中变化。工作区的最低支持版本为 Rust 1.88。接口列表、参数和返回类型见 [API 参考](docs/api/)。

| 领域 | 状态 |
| --- | --- |
| 信封 | `weapi`、`eapi`、`xeapi`、明文 `api`、桌面日志上传 `ncbl` |
| xeapi 握手 | `/api/bsr/sk/get` 已实现并验证 |
| Transport | 默认使用 `reqwest` + rustls，重定向、cookie、解压与重试由协议层处理 |
| 身份 | 匿名注册、`MUSIC_A` / `MUSIC_U`、`NMTID` |
| 会话 | JSON 导出/导入（device id、cookie、xeapi 会话） |
| FFI | UniFFI facade 导出 Python / Kotlin / Swift 异步绑定，Python 冒烟测试，实验性 |
| HTTP | `ncm-http` 按生成的路由表暴露接口，含 dev-only Scalar reference |
| OpenAPI | 与 Rust 代码由同一份文档生成 |

## 安装

尚未发布到 crates.io，直接从 GitHub 仓库依赖：

```toml
[dependencies]
ncm-api = { git = "https://github.com/ncm-rs/api-rs" }
ncm-core = { git = "https://github.com/ncm-rs/api-rs" }
ncm-flows = { git = "https://github.com/ncm-rs/api-rs" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

依赖默认跟随 `main`，具体提交记录在 `Cargo.lock` 里。需要固定在某个版本时，加 `rev`
（或 `tag`）：

```toml
ncm-api = { git = "https://github.com/ncm-rs/api-rs", rev = "<commit>" }
```

要改源码或在本地调试，克隆仓库后用 path 依赖：

```bash
git clone https://github.com/ncm-rs/api-rs.git
cd api-rs
cargo build --workspace
```

```toml
[dependencies]
ncm-api = { path = "../api-rs/crates/ncm-api" }
ncm-core = { path = "../api-rs/crates/ncm-core" }
ncm-flows = { path = "../api-rs/crates/ncm-flows" }
```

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

`Client` 不持有会话；串行调用传 `&mut Session`，并发时使用 `SessionStore`。会话语义、并发与凭证注意事项见[会话模型](docs/architecture.md#会话模型)。

非 Rust 宿主可以看 [FFI](docs/ffi.md) 或 [HTTP 服务](docs/http.md)。

## 继续阅读

- [架构与项目结构](docs/architecture.md)
- [进阶用法：听歌打卡、自定义 transport、调用未注册接口](docs/advanced.md)
- [FFI（实验性）](docs/ffi.md)
- [HTTP 服务](docs/http.md)
- [路线图](docs/roadmap.md)
- [贡献指南](docs/CONTRIBUTING.md)
- [API 文档格式](docs/styleguide.md)

## 许可证

MIT，见 [`LICENSE`](LICENSE)。

本项目是独立客户端，不附带任何网易资产或凭证。
