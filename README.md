# ncm-api-rs

一个非官方、类型化的 Rust 网易云音乐（NCM）私有 API 客户端。

- **类型化 builder**，由手写 Markdown 文档生成
- **`weapi` / `eapi` / `xeapi`** 信封，包含 xeapi 的 X25519 握手
- **可替换 transport**，默认由 `reqwest` + rustls 收发 HTTP 字节
- **身份与会话**：匿名注册、cookie/device 持久化、NMTID 处理
- **业务流程**由 `ncm-flows` 编排，包括听歌打卡、匿名身份写回与下载地址提取
- **实验性 UniFFI 绑定**与生成的 OpenAPI

> **非官方，且尚不稳定。** 本项目与网易无关联，使用的是无公开承诺的私有接口，
> 上游随时可能变更。请在所在司法辖区确认合规后再使用。

## 状态

Pre-1.0。目前实现了 35 个单请求接口，其中 eapi、xeapi、匿名注册与下载地址已对真实上游验证；公开的 Rust API 仍可能在 minor 版本中变化。工作区的最低支持版本为 Rust 1.88。接口列表、参数和返回类型见 [API 参考](docs/api/)。

| 领域 | 状态 |
| --- | --- |
| 信封 | `weapi`、`eapi`、`xeapi`、明文 `api`、桌面日志上传 `ncbl` |
| xeapi 握手 | `/api/bsr/sk/get` 已实现并验证 |
| Transport | 默认使用 `reqwest` + rustls，重定向、cookie、解压与重试由协议层处理 |
| 身份 | 匿名注册、`MUSIC_A` / `MUSIC_U`、`NMTID` |
| 会话 | JSON 导出/导入（device id、cookie、xeapi 会话） |
| FFI | 类型化 UniFFI facade，Python 冒烟测试，实验性 |
| OpenAPI | 与 Rust 代码由同一份文档生成 |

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

`Client` 不持有会话；串行调用传 `&mut Session`，并发时使用 `SessionStore`。会话语义、并发与凭证注意事项见[会话模型](docs/architecture.md#会话模型)。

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
