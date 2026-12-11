# comment

## `comment.add()`

<!--
```TOML ncm
summary = "发表评论"
path = "/api/resource/comments/add"
envelope = "xeapi"
platforms = ["android"]
auth = "authenticated"
anti_cheat = "v3"
idempotent = false
http.route = "/comment/add"

[params.resource_type]
wire = "type"

[params.resource_id]
wire = "id"
```
-->

* `resource_type` `number` - 资源类型 0 歌曲 / 1 MV / 2 歌单 / 3 专辑 / 4 电台 / 5 视频 / 6 动态 / 7 声音
* `resource_id` `number` - 资源 id
* `content` `string` - 评论内容

**Returns** `Promise<unknown>`

发送评论需要登录态和易盾 v3 token。`code = 200` 表示发送成功。响应只含 `{"code":200}` 时，Rust 的 `into_optional_result()` 返回 `Ok(None)`，FFI 返回 JSON 文本 `null`。
有业务数据时，优先返回 `data`，其次返回 `result`。两者都省略时，顶层业务字段作为一个对象返回。业务码为 `301` 时需要重新登录。
