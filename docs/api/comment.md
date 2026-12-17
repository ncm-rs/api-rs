# comment

## `comment.add()`

<!--
```TOML ncm
summary = "发表评论"
path = "/api/resource/comments/add"
envelope = "xeapi"
platforms = ["android"]
auth = "authenticated"
anti_cheat = "android"
idempotent = false
http.route = "/comment/add"

[fixed_params]
resourceType = "0"
expressionPicId = "-1"
bubbleId = "-1"

[params.resource_id]
wire = "threadId"
wire_type = "string"

[params.resource_id.prefix_by]
selector = "resource_type"
prefixes = ["R_SO_4_", "R_MV_5_", "A_PL_0_", "R_AL_3_", "A_DJ_1_", "R_VI_62_", "A_EV_2_", "A_DR_14_"]
```
-->

* `resource_type` `number` - 资源类型 0 歌曲 / 1 MV / 2 歌单 / 3 专辑 / 4 电台 / 5 视频 / 6 动态 / 7 声音
* `resource_id` `string` - 资源 ID。生成的类型接受任意字符串，并按资源类型前缀组合为 `threadId`。
* `content` `string` - 评论内容

**Returns** `Promise<unknown>`

发送评论需要登录态和易盾 Android token（`r=5`）。`code = 200` 表示发送成功。响应只含 `{"code":200}` 时，Rust 的 `into_optional_result()` 返回 `Ok(None)`，FFI 返回 JSON 文本 `null`。
有业务数据时，优先返回 `data`，其次返回 `result`。两者都省略时，顶层业务字段作为一个对象返回。业务码为 `301` 时需要重新登录。

## `comment.default.text()`

<!--
```TOML ncm
summary = "获取评论框默认提示文案"
path = "/api/comment/default/text"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/comment/default/text"
http.method = "GET"

[params.thread_id]
wire = "threadId"
```
-->

* `thread_id` `string` - 完整的评论区 ID，例如 `A_EV_2_6559519868_32953014`。

**Returns** `Promise<unknown>`

获取指定评论区输入框的默认提示文案。

## `comment.hotwall.square.info()`

<!--
```TOML ncm
summary = "获取热评墙广场配置"
path = "/api/comment/hotwall/today/squareinfo/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/comment/hotwall/square/info"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取当天热评墙广场的配置信息。
