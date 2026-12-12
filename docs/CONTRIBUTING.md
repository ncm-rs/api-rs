# 贡献指南

## 开始修改

1. 通过 PR 协作时，从最新的 `main` 建立工作分支。提交前确认当前分支、暂存区和工作区，保留无关改动。
2. 在改动涉及的正常入口复现问题。协议问题尽量用本地响应样本或 mock，记录预期行为和实际结果。
3. 在最接近责任边界的 crate 修复问题。确认现有调用、旧会话数据、失败重试和并发操作仍符合契约。
4. 运行对应检查，审阅待提交 diff，再提交并发起 PR。小型修正可以直接发 PR。会影响多端调用的设计变更，先在 issue 或草稿 PR 中说明调用方影响。

## Crate 职责

| Crate | 输入与输出 | 负责的决策 |
| --- | --- | --- |
| `ncm-gen` | 读取 `docs/api/`，生成 `ncm-api` 的 manifest、Rust 源码、OpenAPI、`ncm-http` 的 route 表与 `ncm-ffi` 的绑定类型/方法 | 校验字段映射、默认值和编码组合，使 Rust 与 OpenAPI 描述同一套调用参数 |
| `ncm-api` | builder 接收调用方参数，`prepare()` 生成 `CallSpec`，`execute` / `execute_store` 返回 `ApiResponse<T>` | 端点的路径、平台、信封、wire 字段、幂等性和响应模型来自 spec。每个 builder 表示一个逻辑请求 |
| `ncm-flows` | 接收 client、会话和业务参数，调用生成的 builder，返回业务结果或更新会话 | 编排依赖前一步结果的请求，处理端点专属的参数派生、凭证选择与结果判定。匿名注册和提取下载 URL 都属于此层 |
| `ncm-core` | 接收 typed 或 raw 的 `CallSpec` 和会话，通过 `Transport` 执行，返回解封后的响应或 `ApiResponse<T>` | 选择 profile、构造和打开信封、xeapi 握手、合并 cookie、受幂等性约束的重试、校验会话身份、映射通用业务错误 |
| `ncm-crypto` | 接收字节、密钥或设备标识，返回密文、明文或派生值 | 实现协议算法和凭据派生。发请求与保存派生结果由调用方负责 |
| `ncm-transport-reqwest` | 重导出 `ReqwestTransport`，实现通过 core 的 `reqwest-transport` feature 提供 | HTTP 层负责 TLS、连接和超时。适配器原样发送请求并返回状态、重复响应头和原始正文字节，把 cookie、重定向、协议解压和重试交给 core |
| `ncm-ffi` | 在 UniFFI 的 record、enum、异步回调、宿主错误和 Rust 类型之间转换 | 普通接口委托给 builder，业务流程委托给 flow。宿主传入独立的 `NcmSession`，共享同一身份的调用使用它持有的 `SessionStore` |
| `ncm-http` | 按 `http.route`（缺失时回落到 `path`）注册路由，解析本地参数并组装 `CallSpec` | 只负责 HTTP 边界；参数名、类型、默认值和编码来自生成的 route 表，协议细节仍由 core 和 builder 处理 |

### 接口参数与响应

迁移单请求时，先在 spec 里确定调用方传什么，再用上游样本核对实际发送的字段名、JSON 类型、列表编码和省略时的值。例如 Rust 的歌曲 id 可以是 `u64`，上游字段可以是字符串 `"37"`。搜索的 `limit` 在线上是整数 `30`。`song.detail` 的 `c` 则是包含 JSON 数组的字符串。生成的 builder 和 OpenAPI 使用调用方参数类型，core 按 `CallSpec.params`（`ParamsMap`）中的值封装请求。字段写法见 [API 文档格式](styleguide.md#隐藏部分)。

builder 的 `execute` 保留上游业务码，调用方按所需结果选择下列方法。三个方法都将 `200` 视为成功，把 `301` 映射为 `Error::AuthRequired`，其余业务码保留在 `Error::Api` 中。

| 调用方需要的结果 | `ApiResponse<T>` 方法 | 例子 |
| --- | --- | --- |
| 确认操作成功 | `check_code()` | 只关心评论是否发送成功 |
| 业务数据可以为空 | `into_optional_result()` | 动态封面允许 `data: null`，成功且没有载荷时返回 `None` |
| 必须得到业务数据 | `into_result()` | 播放地址列表。成功响应缺少载荷时返回 `Error::Decode` |

通用解码优先取 `data` 或 `result`，两者均未出现时可从顶层业务字段解码。flow 需要同时访问原始响应和会话时，可以使用 `DecodedResponse::into_api_response` 复用这套规则。

### 会话与依赖

串行调用传 `&mut Session`，共享会话使用 `SessionStore`。匿名注册的 builder 接收显式的 `username`。flow 通过 `ClientHandle::send_with_session` 将快照里的设备标识传给 `ncm_crypto::anonymous_username`。该算法对设备标识的 UTF-8 字节做 XOR，对结果求 MD5，用带 `==` 填充的 URL-safe Base64 表示摘要，再对「设备标识、空格、摘要」整体使用标准 Base64。

首次使用内置 xeapi 信封时，core 先完成握手，再发送业务请求。收到响应后，core 在共享会话锁内校验身份、合并 `Set-Cookie`，然后把当前会话交给完成回调。flow 根据本次注册响应选择并保存 `MUSIC_A`。共享会话被替换或身份已切换时，core 返回 `Error::SessionChanged`。此前已经发出的写操作可能已在上游完成。

`ncm-api` 默认开启全部 `api-*` 和 `reqwest-transport`。`ncm-flows` 依赖打卡、注册和下载流程用到的 `api-playback`、`api-register` 和 `api-song`，其默认 feature 单独开启 HTTPS transport。需要由宿主提供 transport 时，对直接依赖的 `ncm-core`、`ncm-api`、`ncm-flows` 关闭默认 feature，按需开启 API 分类，使用 `Client::builder().transport(...)` 配置 core。Cargo 会合并同一依赖的 features。

使用 `ncbl` 信封的 API 分类会自动启用 `ncm-core/ncbl` 并传递到 `ncm-crypto/ncbl`，当前为 `api-playback`。该 feature 引入 ChaCha20 和原生 zstd；在 `ncm-api` 关闭默认 feature 后，单独启用 `api-search` 或 `api-song` 可以省去这两个依赖。直接使用 `ncm-core` 或 `ncm-crypto` 时，`ncbl` 默认开启。

## 修改约定

- 沿用现有类型和入口。新增公开 API、元数据或依赖时，在 PR 说明当前调用场景、兼容性影响和新增依赖对最低 Rust 版本的影响。
- 写接口在 spec 声明 `idempotent = false`。raw 调用默认发送一次，只有可以安全重放的操作才开启重试。
- 修复用户可见回归时，在相关 crate 加入能捕获该回归的测试。优先用确定性的协议样本、本地 HTTP 或可注入的时钟与 RNG。提交前使用占位数据替换真实账号、会话凭证和设备标识。
- 格式由 `rustfmt` 统一。公开参数、错误或持久化格式发生变化时，同时更新相关文档和调用示例，并说明旧数据与旧调用的迁移方式。

## 撰写规范

- 手写 Rust 的注释和 rustdoc 使用英文。README、贡献指南与 `docs/api/` 的说明使用中文。协议标识保留原始拼写，例如 `xeapi`、`MUSIC_U` 和 `encodeType`。
- 注释解释契约、约束和非显然原因。公共文档首句说明行为，随后交代返回值、前置条件及错误语义。适用时写 `# Errors` 和 `# Panics`。示例应能通过 doctest 或从 `examples/` 运行。
- 把复现过程、调查细节和变更历史放在 issue、PR 或设计文档。保留有明确完成条件的 TODO。每个 `unsafe` 块要用 `// SAFETY:` 说明所依赖的不变量。
- API 文档遵循 [API 文档格式](styleguide.md)。正文说明参数、返回值和限制，隐藏 TOML 保存 wire 字段名、信封、平台和幂等性等生成信息。
- 阅读顺序以调用方任务为准。指南给出运行环境、可执行命令和预期结果。有副作用的真实上游示例要说明影响。

## 生成与验证

改动 API spec 或生成模板后运行 `cargo run -p ncm-gen`。把源文档、模板和受影响的生成物放在同一提交。保留生成文件的 `@generated` 标记，修改从源文档或模板进行。

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked -p ncm-gen -- --check
git diff --check
```

与 api-enhanced 的差分测试使用仓库内的固定样本。修改兼容行为时，运行
`cargo test --locked -p ncm-api --test api_enhanced`。需要重录样本时，向
`node tests/record_api_enhanced.mjs <上游仓库路径>` 提供含脚本指定提交的本地克隆。
NCBL 上传的样本使用 Node 内置的 `zlib.zstdCompressSync`。单帧和多帧加密向量可由同一克隆执行
`node tests/record_ncbl.mjs <上游仓库路径>` 重录。录制使用固定的测试凭证、时钟和随机输入。

真实上游示例（需要网络；`460 cheating` 表示出口 IP 被上游风控）：

```bash
cargo run -p ncm-api --example real_search -- 海阔天空
cargo run -p ncm-api --example real_song_url_v1 -- 33894312
cargo run -p ncm-flows --example real_download_url -- 33894312
cargo run -p ncm-flows --example real_register
```

- 依赖或工具链变更需用声明的最低 Rust 版本执行 `cargo check --locked --workspace --all-targets`。提交随依赖改动更新的 `Cargo.lock`。
- 修改 API feature 时，检查无默认 feature 的构建、受影响的单项 feature，以及和 `reqwest-transport` 的组合。
- 修改 FFI、构造函数或请求流程时，按 [FFI 步骤](ffi.md) 生成本机绑定并运行 Python 冒烟测试。
- [CI 工作流](../.github/workflows/ci.yml) 定义 Linux、Windows、最低 Rust 版本、feature 矩阵和 Python FFI 的验证命令。PR 列出实际执行的检查和待验证的平台或上游行为。

## 提交与 PR

- 提交标题使用 `<type>(<scope>): <summary>`。类型使用 `fix`、`feat`、`docs`、`refactor`、`test`、`build`、`ci` 或 `chore`。范围使用改动所对应的 crate、模块或文档主题。
- 标题用简短的英文动词短语描述变更，例如 `fix(core): preserve session identity across requests`。需要正文时，写清原因、兼容性影响和验证结果。
- 每个提交聚焦一个可审阅的目的。生成物与源改动一起提交，便于独立构建、审查和回退。破坏兼容性的提交使用 `!`，并在正文的 `BREAKING CHANGE:` 段落写出调用方的迁移步骤。
- 提交前用 `git diff --cached` 和 `git diff --cached --check` 核对暂存内容。提交源码、规范、测试、生成的 Rust/OpenAPI 和依赖锁文件。构建目录、本地绑定、参考语料和带凭证的日志留在本地。
- PR 说明触发条件、用户可见变化、验证结果和兼容性。关联 issue 时提供链接。审阅意见应指出受影响的行为，修订后更新 PR 中的验证结果。

## 文档站点

站点在 `web/`，是 Astro 应用。数据由 `ncm-gen site-data` 打印到 stdout，Astro 的 integration 在 dev/build 时调用它并缓存到内存；不落盘、不提交生成物。`docs/api/` 由 spec 结构化渲染，其余 Markdown 按目录结构发布。`site/site.toml` 只用于改标题和排序。

流程图用 `` ```mermaid `` 围栏书写，由 `astro-mermaid` 在浏览器端渲染；目录树等纯文本结构继续用普通代码块。

```bash
# 首次
pnpm --dir web install

# 本地开发（自动调用 ncm-gen，改 docs/ 会重启 dev server）
pnpm --dir web dev

# 构建；rustdoc 需要先生成
cargo doc --locked --no-deps --all-features \
  -p ncm-api -p ncm-core -p ncm-flows -p ncm-crypto -p ncm-transport-reqwest
pnpm --dir web build

# GitHub Pages 项目页
SITE_BASE=/api-rs/ pnpm --dir web build
```

`SITE_BASE` 必须同时影响 Astro 的 `base` 和 `ncm-gen site-data --base`；integration 会透传。构建产物在 `web/dist`，不提交进仓库。
