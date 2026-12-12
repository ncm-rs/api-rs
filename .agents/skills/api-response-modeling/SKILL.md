---
name: api-response-modeling
description: 为本项目 docs/api 中已存在的 API 小节补全响应建模：返回类型、结构页、OpenAPI schema 与 FFI 类型；当某个接口还是 Promise<unknown>、响应字段缺失或类型不准时使用。只建模已定义的 API，不新增接口，也不引入外部仓库作为事实来源。
---

# 补全已有 API 的响应建模

范围只有一件事：`docs/api/` 里**已经写了 `##` 小节**的接口，把它的响应从 `unknown` 补成结构化类型。新增接口、改请求参数、换信封都不在此列；那些需要单独评估。

三条硬约束：

- 事实来源是本项目的 spec、生成代码和本地实测响应。不读外部实现、不贴外部仓库链接、不以某个提交为准。
- 生成物只读：`crates/ncm-api/src/generated/`、`crates/ncm-api/src/types.rs`、`crates/ncm-http/src/routes.rs`、`crates/ncm-ffi/src/generated.rs`、`openapi/openapi.json` 由 `ncm-gen` 维护。
- 不为了让测试样本通过而改样本。模型要能接受真实响应里缺失或为 `null` 的字段。

## 1. 找缺口

```bash
grep -n "Promise<unknown>" docs/api/*.md           # 未建模的响应
grep -n "type Response = serde_json::Value" crates/ncm-api/src/generated/*.rs
```

同时看 OpenAPI 里该路由的 `200` 有没有 schema、FFI facade 是返回 record 还是 `String`。三者应该同时变化。

## 2. 决定响应形状

| 观察到的响应 | 写法 |
| --- | --- |
| 业务字段在 `data` 或 `result` 下 | 默认，`Promise<T>` |
| 业务字段和 `code` 同级 | `[response] payload = "top"` |
| 载荷是数组 | `Promise<T[]>` 或 `list = true` |
| 没有稳定字段、或字段含义未确认 | 保持 `unknown`，不要造空结构 |

`payload = "top"` 不能和 `list` 组合，生成器会拒绝。

## 3. 写结构页

一个结构一页，路径 `docs/api/structs/<kebab-case>.md`，标题是 Rust 类型名：

```markdown
# `Album`

歌曲详情里的专辑引用。

<!--
```TOML ncm
[fields.pic_url]
wire = "picUrl"
```
-->

* `id` `number` - 专辑 id
* `name` `string` (optional) - 专辑名
* `pic_url` `string` (optional) - 封面地址
```

规则：

- 字段名写 snake_case，线上字段名不同就用 `[fields.<name>] wire`。
- **默认标 `(optional)`**，只有标识字段（如 `id`）必填。上游在不同地区、账号、资源状态下会省略字段或返回 `null`；未列出的字段会落进 `extra`，不会丢。
- 可以引用另一个结构页：`Album`、`Artist[]`。引用必须成 DAG，循环会被生成器拒绝。
- 结构名不能和同 ID 生成的 builder 冲突。`song.detail` 的 builder 叫 `SongDetail`，响应结构就不能叫这个（本项目用 `SongDetailData`）。
- `number` 在 Rust 是 `u64`：**负数、小数不能建模为 `number`**（例如 `vd: -62983.0`、`pop: 100.0`），要么留在 `extra`，要么用 `object`。
- 字段全部来自实际响应或现有 spec；不确定的不要写进去。

## 4. 接入并生成

把 `**Returns**` 和 `[response]` 对齐，然后：

```bash
cargo run -p ncm-gen
cargo run -p ncm-gen -- --check
```

检查三处是否一起变了：`types.rs` 的结构体、`openapi.json` 的 `components.schemas` 与 200 响应、`ncm-ffi/src/generated.rs` 的 record 和 `From` 转换。

## 5. 用本项目自己的服务核对

字段名和可空性要拿真实响应验证，来源是本项目的 HTTP 服务，不是外部仓库：

```bash
cargo run -p ncm-http -- --bind 127.0.0.1:3000
curl -s 'http://127.0.0.1:3000/song/detail?ids=3445943822' | python3 -m json.tool | head -80
```

核对：字段是否真的存在、值是字符串还是数字、哪些会返回 `null`、有没有文档没提到的嵌套对象。实测值只用来校准类型，不写进文档正文。

没有网络时，可以用仓库里已有的固定样本解码来验证（见 `crates/ncm-api/tests/api_enhanced.rs` 里类型化断言），但**不要修改样本内容**。

## 6. 补一个示例响应

结构页只说明字段，示例说明真实形状，两者必须一致。放在小节正文最后、下一个 `##` 之前：

````markdown
<details>
<summary>Example: 歌曲详情</summary>

```json
{
  "code": 200,
  "songs": [ { "id": 9, "name": "…", "ar": [ { "id": 11 } ] } ],
  "privileges": [ { "id": 9 } ]
}
```
</details>
````

- 必须是完整响应（从 `code` 开始），不是单独的 `data` 或 `result`。
- 字段名、类型、可空性要和结构页一致；只写已确认的字段。
- `<summary>` 必须以 `Example:` 开头；这段 JSON 会进入 OpenAPI 的 `examples`，页面上不显示 `Example:` 前缀。
- 取自实测响应时，去掉未建模的噪音字段和与模型冲突的值（例如负浮点 `vd`）。

## 7. 验证

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

只有动了 FFI 返回类型时才需要额外跑绑定：

```bash
cargo build -p ncm-ffi
cargo run -p ncm-ffi --bin uniffi-bindgen -- generate \
    --library target/debug/libncm_ffi.so --language python --out-dir bindings/python
cp target/debug/libncm_ffi.so bindings/python/
python3 tests/python/smoke_test.py
```

FFI 返回类型从 `String` 变成 record 是破坏性变更：提交用 `feat(ffi)!`，正文写清调用方怎么迁移。

## 8. spec 表达不了时

扩展本项目生成器，不绕过它。按数据流改，缺一处会在生成或编译阶段暴露：

1. `crates/ncm-gen/src/ir.rs`：IR 类型与 `Spec::validate` 校验（未知引用、重名、循环、非法组合）。
2. `crates/ncm-gen/src/docs.rs`：Markdown/TOML 到 IR 的解析，错误信息带文件路径。
3. `crates/ncm-gen/src/generate.rs`：Rust 类型、OpenAPI、FFI record/转换。
4. `crates/ncm-gen/src/site/data.rs`：站点侧的类型标签。
5. `docs/styleguide.md`：把新语法写进去，否则下一个人不知道能用。

本次「结构引用 + 顶层载荷」的落点就是这条链：`Ty::Model`/`Ty::ModelList` → `parse_field` → `$ref`/FFI 转换 → `payload = "top"` 的响应展开，并在 `ir.rs`、`generate.rs` 补了单元测试。

## 完成标准

- 该 API 的 `Returns`、`[response]`、结构页、示例、OpenAPI、FFI 六处一致。
- 字段能解码真实响应；缺失字段落为 `None` 而不是报错。
- `ncm-gen -- --check`、`fmt --check`、`clippy -D warnings`、`cargo test --locked --workspace` 全绿。
- 没有改动任何生成物、没有改测试样本来迁就模型。
