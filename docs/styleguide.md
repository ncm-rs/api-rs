# API 文档风格

一页一个 category，文件名 `docs/api/<category>.md`；每个 API 是一个 `##` 小节。文档是手写的，机器可读的协议信息放在紧跟在标题下面的 HTML 注释里——和 Electron 在 HTML 注释里放 YAML 元数据是同一套做法。

## 小节结构

````markdown
## `song.url.v1()`

<!--
```TOML ncm
path = "/api/song/enhance/player/url/v1"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"

[params.ids]
encoding = "json_array"

[params.immerse_type]
wire = "immerseType"
ty = "enum:ImmerseType"

[response]
model = "SongUrlItem"
list = true
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `level` `string` - 音质等级：`standard`、`exhigh`、`lossless`。
* `immerse_type` `string` (optional) - 空间音频类型，使用 `level=sky` 时可指定 `c51`。

**Returns** `Promise<SongUrlItem[]>`

按音质等级获取播放地址。
````

顺序固定：标题、元数据注释、参数 bullet、Returns、正文；可选 `### Example` 放最后。

## 可见部分

- 标题：`## \`<api id>()\``。
- 参数：`* \`name\` \`type\` (optional) - 说明`。
  - 类型用读者能理解的说法：`number`、`string`、`boolean`、`number[]`。
  - 可选项标 `(optional)`；有默认值时在说明里写「默认 `x`」。
  - 枚举值直接列在说明里，用 `、` 分隔。
- `**Returns** \`Promise<T>\``，没有返回值时省略。
- 正文一段话，说明用途和限制。
- 示例只在用法不明显时写，放 `### Example`，用 `js` 代码块。

## 隐藏部分

HTML 注释内的 TOML fence 只放 bullet 表达不了的信息：

| 键 | 含义 |
| --- | --- |
| `path` | 上游逻辑路径，必填 |
| `summary` | 短标题，进入 OpenAPI `summary`；正文进入 `description` |
| `envelope` | `weapi` / `eapi` / `xeapi` / `plain` / `ncbl` |
| `platforms` | `pc` / `android` / `web` / `osx` 的数组 |
| `host` | 省略时使用信封的默认主机。`clientlog` 使用经典行为日志主机，`clientlog3` 使用二进制日志上传主机，均可通过 profile 配置 |
| `auth` | `anonymous` / `authenticated` / `unknown`，省略为 `unknown` |
| `anti_cheat` | `v2` / `v3`，没有就省略 |
| `idempotent` | 写操作设 `false`。生成的调用默认 `true`，只有幂等调用会在学到不同的 NMTID 后重试一次 |
| `http.route` | 本地 HTTP 服务暴露的路由；没有时回落到上游 `path` |
| `http.method` | 本地 HTTP 方法；没有时回落到上游 `method`。GET 与 POST 不互认 |
| `[params.<name>]` | 可配置 `wire`、`ty`、`wire_type`、`encoding`、`default`、`default_on_falsy` 和 `trim_nonempty` |
| `[fixed_params]` | 每次请求都会发送的固定字段，按上游 wire 名填写整数、字符串或布尔值 |
| `[response]` | `model` 和 `list` |

参数名、类型、必选性从 bullet 读取；`[params]` 只做覆盖，所以默认情况下隐藏块很短。

`ty` 决定调用方传入的类型。`wire_type` 决定参数进入上游 JSON 信封时的类型，默认 `string`。例如，`song_id` 可接收 Rust 的 `u64` 并发送字符串 `"37"`。使用 `integer` 可发送无符号整数，也可让取值均为十进制无符号整数的枚举发送数字。布尔参数用 `boolean` 发送布尔值，`object` 或 `json` 参数用 `json` 保留传入的 JSON 值。

`default` 是省略可选参数时发送的值，TOML 类型应与线上类型一致。例如搜索的 `limit` 声明 `wire_type = "integer"`、`default = 30`，歌曲的 `encode_type` 声明 `default = "flac"`。可选参数未设置且没有默认值时省略。

上游使用 `value || default` 时，可在已有 `default` 的可选参数上设置 `default_on_falsy = true`。数值参数传入 `0`、字符串参数传入空串、整数 wire 枚举传入取值为 `0` 的变体，都会发送默认值。字符串 `"0"` 会按原值发送。在参数 bullet 里写明触发默认值的条件。

必填字符串参数可用 `trim_nonempty = true` 对齐 JavaScript 的 `trim()` 规则。首尾空白会被去除，空串或纯空白会使 `prepare()` 返回 `Error::Build`。

`[fixed_params]` 里的值保留 TOML 字面量类型，例如 `type = 1111`、`total = true` 和 `resourceType = "0"`。这些字段由端点直接写入请求，无需参数 bullet，也不会生成 setter 或 OpenAPI 输入字段。同一请求中的 wire 名必须唯一。

数值 ID 需要按资源类型加前缀时，在 `[params.<id>.prefix_by]` 中把 `selector` 指向另一个必填无符号整数参数，并用 `prefixes` 按顺序列出前缀。两个参数都保留在 builder 和 OpenAPI 中。生成的请求把所选前缀和十进制 ID 拼成一个字符串，写入 ID 的 `wire` 字段。选择参数只供查表，取值从 `0` 到前缀数减一，超出范围时 `prepare()` 返回 `Error::Build`。示例见 `docs/api/comment.md`。

列表默认使用 `csv`。使用 `json_array` 可以把列表编码成 JSON 数组字符串。每个元素需要包在单字段对象中时，使用 `json_object_array:<字段名>`。例如 `json_object_array:id` 会把 `[9, 4]` 编码为字符串 `[{"id":9},{"id":4}]`。元素顺序和类型都保留。

可选列表的 `default` 写成编码后的字符串。例如同一个数字列表按上述三种编码，可分别写 `default = "9,4"`、`default = "[9,4]"`、`default = '[{"id":9},{"id":4}]'`。请求发送原字符串，OpenAPI 的 `default` 为数组 `[9,4]`。空 CSV 字符串表示空数组。生成器会检查 JSON 元素的类型和每个单字段对象的键名。

`auth` 的取值：

| 值 | 含义 |
| --- | --- |
| `anonymous` | 不需要登录；匿名身份（`MUSIC_A`）即可 |
| `authenticated` | 需要登录态 `MUSIC_U`；缺失或过期返回 `301` |
| `unknown` | 上游未确认；先按匿名调用，`301` 再登录 |

## 禁止

- 不写日期、版本、变更记录、验证过程。
- 不把 wire 格式写进可见说明（「逗号分隔」「JSON 字符串」属于 `encoding`，不是调用方需要知道的）。
- 不手写路径表、参数表之外的重复信息；能由注释推导的不要重复。

## 示例返回

API 正文里可以写任意多个原生 `<details>` 块，站点会按顺序原样渲染。`<summary>` 写成 `Example: <名称>` 的块，其第一个 `json` fence 会进入 OpenAPI 的 `examples`；页面只显示 `<名称>`，`Example:` 标记不会出现；同一 API 的所有示例会在“示例”标题下集中渲染。其他 `<details>` 只展示，不产生 OpenAPI 示例。

````markdown
<details>
<summary>Example: 成功响应</summary>

```json
{
  "code": 200,
  "data": []
}
```
</details>
````

示例应是完整响应，不是单独的 `data` 或 `result`。页面 summary 和 OpenAPI example key 都使用 `Example:` 后面的名称；重名时自动加 ` (2)`、` (3)`。`<details open>` 可以让该示例默认展开。

## 枚举页：`docs/api/enums/<name>.md`

一个枚举一页。页面标题是 Rust 类型名，bullet 写成 `Rust 变体 = wire 值 - 说明`；bullet 顺序决定默认 variant：

```markdown
# `Level`

播放音质等级。

* `Standard` = `standard` - 标准
* `Exhigh` = `exhigh` - 极高
```

第一个 bullet 的变体就是 `Level::default()`。不需要额外的隐藏元数据。

## 结构页：`docs/api/structs/<name>.md`

一个响应结构一页。字段用 bullet 写名字、类型、optional 和说明；`wire` 或特殊类型通过隐藏 TOML 的 `[fields.<name>]` 覆盖。

````markdown
# `SongUrlItem`

<!--
```TOML ncm
[fields.encode_type]
wire = "encodeType"
```
-->

* `id` `number` - 歌曲 id
* `encode_type` `string` (optional) - 实际编码
````

`number` / `string` / `boolean` / `number[]` / `string[]` / `object` 的映射与参数一致。
响应结构中的 `(optional)` 表示字段可省略，也可显式返回 `null`。Rust 对应 `Option<T>`，OpenAPI 同时声明这两种情况。
