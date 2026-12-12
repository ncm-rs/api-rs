# history

## `history.recommend.songs()`

<!--
```TOML ncm
summary = "历史推荐歌曲"
path = "/api/discovery/recommend/songs/history/recent"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/history/recommend/songs"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

历史推荐歌曲。

## `history.recommend.songs.detail()`

<!--
```TOML ncm
summary = "历史每日推荐歌曲详情"
path = "/api/discovery/recommend/songs/history/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/history/recommend/songs/detail"
http.method = "GET"

[params.date]
default = ""
default_on_falsy = true
```
-->

* `date` `string` (optional) - 查询条件，默认 ``；传入空串时使用默认值。

**Returns** `Promise<unknown>`

历史每日推荐歌曲详情。
