# 进阶用法

## 登录设备与听歌打卡

登录后可用同一个 `Session` 更新设备在网易云设备管理列表中的显示名称。播放器在一次播放结束后，向 `scrobble_v1` 传入歌曲 ID 和实际播放秒数。下面的函数接收已登录的会话和本次播放的数据。

```rust
use ncm_api::{prelude::RequestBuilder, Client};
use ncm_core::Session;
use ncm_flows::playback::{scrobble_v1, ScrobbleV1Args};

async fn set_device_name(
    client: &Client,
    session: &mut Session,
    name: &str,
) -> Result<(), ncm_core::Error> {
    client
        .device_info_center_upload()
        .device_name(name)
        .execute(session)
        .await?
        .check_code()
}

async fn report_listen(
    client: &Client,
    session: &mut Session,
    song_id: u64,
    played_seconds: f64,
) -> Result<(), ncm_flows::playback::ScrobbleError> {
    let args = ScrobbleV1Args::new(song_id, played_seconds);
    let receipt = scrobble_v1(client, session, &args).await?;
    println!("PLV {} / PLD {}", receipt.plv.file_name, receipt.pld.file_name);
    Ok(())
}
```

`scrobble_v1` 对应上游 `/scrobble/v1`。它用有效的 `MUSIC_U` 和当前设备信息向 `clientlog3.music.163.com` 分两次上传 NCBL v3 文件。每步都要求 `code = 200` 且 `data.successfiles` 包含本次文件名。第二步失败时，错误保留 PLV 的文件名和回执。两步之间切换账号或替换会话会中止后续上传。已发送的文件可能已被接收，整组重试可能重复上报。

`source_id`、`source`、`total_seconds`、`bitrate` 和 `level` 可选。播放时长支持小数秒，有总时长时按总时长封顶。设备标识优先沿用会话 cookie 中的 `deviceId` 或 `sDeviceId`，缺省时使用该会话持久化的 `device_id`。Rust 保留完整的 `u64` 歌曲 ID。回执提供文件名和服务器响应，上游 JS 附带的本地压缩大小可随编码器变化。

上游模块会使用固定的页面点击、播放模式和资源权益模板。这里使用播放器实际观察到的上下文，可通过 `plv_context` 和 `pld_context` 分别传入对应阶段的 JSON 对象，例如 PLD 的 `end`。省略时只发送歌曲、来源、时长、音质和会话字段。启用的压缩格式为现代 Node 使用的 zstd，网络超时沿用所配置的 transport。

经典兼容入口 `playback::scrobble` 依次向 `clientlog.music.163.com` 发送 `startplay` 和 `play`。它沿用结构化会话 cookie 的 `os`，缺省时用 `osx`。上游另支持传入原始 Cookie 字符串，该分支会将已有的 `os` 替换为 `osx`。两个入口均由宿主显式调用。账户的最近播放可用 `client.playback_recent_songs()` 查询，周榜和总榜可用 `client.user_record()` 查询。入榜时间与计数以网易云返回的记录为准。

## CheckToken 策略与 Store

Client 不再固定 token 来源，而是持有一个 `CheckTokenStore`；每次请求通过策略选择 token 行为：

```rust
use ncm_api::prelude::*;
use ncm_api::{CheckTokenPolicy, Client};

let core = ncm_core::Client::builder()
    .check_token_store(store)
    .build();
let client = Client::from_core(core);

client
    .comment_add()
    .resource_type(0u64)
    .resource_id("33894312")
    .content("hello")
    .anticheat(CheckTokenPolicy::Auto)
    .execute(&mut session)
    .await?;
```

不写 `.anticheat(...)` 时等价于 `Auto`。策略是单次调用属性：

```rust
pub enum CheckTokenPolicy {
    Auto,
    None,
    Web,
    Android,
    Random,
    Fixed(String),
}
```

- `Auto`：按端点 `anti_cheat` metadata 选择；metadata 为 `none` 时不带 token；
- `None`：明确不带 token；
- `Web` / `Android`：强制使用对应渠道，即使端点 metadata 不同；
- `Random`：使用稳定的 64 位 hex 占位串，不调用 store；
- `Fixed(token)`：直接使用传入 token，不调用 store。

固定 token 也走同一个策略 enum，不再提供单独的 `.check_token(...)` 或 client 级 mode。

`.anticheat(...)` 返回一个包装后的 builder；端点参数 setter 需要在它之前调用，之后仍可使用 `envelope`、`header_str`、`execute` 等 `RequestBuilder` 方法。

`CheckTokenStore` 由调用方实现，负责提供最终 token，例如缓存 d/dt 或按需注册：

```rust
use ncm_core::{AntiCheat, BoxFuture, CheckTokenStore, Error};

pub trait CheckTokenStore: Send + Sync {
    fn token<'a>(
        &'a self,
        kind: AntiCheat,
    ) -> BoxFuture<'a, Result<Option<String>, Error>>;
}
```

`kind` 只会是 `Web` / `Android`。`Ok(None)` 表示本次不发送 token，`Err` 中止请求。没有 store 且请求确实需要 token 时，请求会返回 `AntiCheatUnavailable`。

Web 策略会去掉请求中的 App 设备类 cookie。Web/Android 的 `d`/`dt` 注册辅助函数仍为 `ncm_flows::mint_web_d()`（需要 `web-checktoken` feature）和 `Client::mint_android_dt()`；是否缓存、何时刷新由 store 实现决定。

## 自定义 Transport


`ncm-core`、`ncm-api` 和 `ncm-flows` 默认通过 `reqwest-transport` feature 使用 reqwest。关闭它后，可以用 `ncm_core::Client::builder().transport(...)` 注入自己的实现。未注入时使用仅支持本地 IP 明文 HTTP 的 `TcpTransport`；`ncm-transport-reqwest` 继续提供 `ReqwestTransport` 的导入入口。

实现要遵守 `Transport` 的契约：收发原始字节，不合并 cookie、不跟随重定向、不自动解压、不重试；返回状态码、响应头和原始正文。内置 transport 的响应正文上限为 64 MiB，eapi 和 xeapi 解密与解压后的正文上限为 128 MiB。

手写 `CallSpec` 结构体字面量时，普通请求填 `host: ncm_core::RequestHost::Envelope`，没有单次策略时 `check_token_policy` 填 `None`。自定义 `Profile` 可在 `Profile::pc()` 等预置值上修改 `clientlog_host` 和 `clientlog3_host`，也可使用 `with_base_url` 统一指定代理。对 `Platform` 或 `EnvelopeId` 做穷举匹配的调用方需分别处理 `Osx` 和启用 `ncbl` feature 后的 `Ncbl`。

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
