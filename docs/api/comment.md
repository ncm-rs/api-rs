# comment

## `comment.add()`

<!--
```TOML ncm
path = "/api/resource/comments/add"
envelope = "xeapi"
platforms = ["android"]
auth = "authenticated"
anti_cheat = "v3"
idempotent = false
alias = "/comment/add"

[params.resource_type]
wire = "type"

[params.resource_id]
wire = "id"
```
-->

* `resource_type` `number` - 资源类型 0 歌曲 / 1 MV / 2 歌单 / 3 专辑 / 4 电台 / 5 视频 / 6 动态 / 7 声音
* `resource_id` `number` - 资源 id
* `content` `string` - 评论内容

发送一条评论；需要易盾 token（v3）。
