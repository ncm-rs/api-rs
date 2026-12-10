# 贡献指南

## 开始修改

1. 通过 PR 协作时，从最新的 `main` 建立工作分支。提交前确认当前分支、暂存区和工作区，保留无关改动。
2. 在改动涉及的正常入口复现问题。协议问题尽量用本地响应样本或 mock，记录预期行为和实际结果。
3. 在最接近责任边界的 crate 修复问题。确认现有调用、旧会话数据、失败重试和并发操作仍符合契约。
4. 运行对应检查，审阅待提交 diff，再提交并发起 PR。小型修正可以直接发 PR。会影响多端调用的设计变更，先在 issue 或草稿 PR 中说明调用方影响。

## 代码与协议

- 单请求接口通过 `docs/api/` 和 `ncm-gen` 生成 builder。依赖前一步结果的流程，以及端点专属的会话参数派生和响应处理，放在 `ncm-flows`。
- `ncm-core` 负责会话、信封和业务错误。Transport 收发字节，返回 HTTP 状态、响应头和原始正文。新增 transport 要保持这条边界。
- 沿用现有类型和入口。新增公开 API、元数据或依赖时，在 PR 说明当前调用场景、兼容性影响和新增依赖对最低 Rust 版本的影响。
- 写接口在 spec 声明 `idempotent = false`。raw 调用默认发送一次，只有可以安全重放的操作才开启重试。
- 修复用户可见回归时，在相关 crate 加入能捕获该回归的测试。优先用确定性的协议样本、本地 HTTP 或可注入的时钟与 RNG。提交前使用占位数据替换真实账号、会话凭证和设备标识。
- 格式由 `rustfmt` 统一。公开参数、错误或持久化格式发生变化时，同时更新相关文档和调用示例，并说明旧数据与旧调用的迁移方式。

## 撰写规范

- 手写 Rust 的注释和 rustdoc 使用英文。README、贡献指南与 `docs/api/` 的说明使用中文。协议标识保留原始拼写，例如 `xeapi`、`MUSIC_U` 和 `encodeType`。
- 注释解释契约、约束和非显然原因。公共文档首句说明行为，随后交代返回值、前置条件及错误语义。适用时写 `# Errors` 和 `# Panics`。示例应能通过 doctest 或从 `examples/` 运行。
- 把复现过程、调查细节和变更历史放在 issue、PR 或设计文档。保留有明确完成条件的 TODO。每个 `unsafe` 块要用 `// SAFETY:` 说明所依赖的不变量。
- API 文档遵循 [API 文档格式](docs/styleguide.md)。正文说明参数、返回值和限制，隐藏 TOML 保存 wire 字段名、信封、平台和幂等性等生成信息。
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

- 依赖或工具链变更需用声明的最低 Rust 版本执行 `cargo check --locked --workspace --all-targets`。提交随依赖改动更新的 `Cargo.lock`。
- 修改 API feature 时，检查无默认 feature 的构建、受影响的单项 feature，以及和 `reqwest-transport` 的组合。
- 修改 FFI、构造函数或请求流程时，按 [README 的 FFI 步骤](README.md#ffi实验性) 生成本机绑定并运行 Python 冒烟测试。
- [CI 工作流](.github/workflows/ci.yml) 定义 Linux、Windows、最低 Rust 版本、feature 矩阵和 Python FFI 的验证命令。PR 列出实际执行的检查和待验证的平台或上游行为。

## 提交与 PR

- 提交标题使用 `<type>(<scope>): <summary>`。类型使用 `fix`、`feat`、`docs`、`refactor`、`test`、`build`、`ci` 或 `chore`。范围使用改动所对应的 crate、模块或文档主题。
- 标题用简短的英文动词短语描述变更，例如 `fix(core): preserve session identity across requests`。需要正文时，写清原因、兼容性影响和验证结果。
- 每个提交聚焦一个可审阅的目的。生成物与源改动一起提交，便于独立构建、审查和回退。破坏兼容性的提交使用 `!`，并在正文的 `BREAKING CHANGE:` 段落写出调用方的迁移步骤。
- 提交前用 `git diff --cached` 和 `git diff --cached --check` 核对暂存内容。提交源码、规范、测试、生成的 Rust/OpenAPI 和依赖锁文件。构建目录、本地绑定、参考语料和带凭证的日志留在本地。
- PR 说明触发条件、用户可见变化、验证结果和兼容性。关联 issue 时提供链接。审阅意见应指出受影响的行为，修订后更新 PR 中的验证结果。
