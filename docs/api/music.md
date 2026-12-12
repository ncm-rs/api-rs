# music

## `music.first.listen.info()`

<!--
```TOML ncm
summary = "回忆坐标"
path = "/api/content/activity/music/first/listen/info"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/music/first/listen/info"
http.method = "GET"

[params.id]
wire = "songId"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<unknown>`

回忆坐标。
