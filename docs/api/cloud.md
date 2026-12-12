# cloud

## `cloud.lyric.get()`

<!--
```TOML ncm
summary = "获取云盘歌词"
path = "/api/cloud/lyric/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/cloud/lyric/get"
http.method = "GET"

[fixed_params]
lv = -1
kv = -1

[params.user_id]
wire = "userId"

[params.song_id]
wire = "songId"
```
-->

* `user_id` `number` - 用户 id。
* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

获取云盘歌词。

## `cloud.match()`

<!--
```TOML ncm
summary = "云盘歌曲匹配纠正"
path = "/api/cloud/user/song/match"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/cloud/match"
http.method = "POST"
idempotent = false

[params.user_id]
wire = "userId"

[params.song_id]
wire = "songId"

[params.asid]
wire = "adjustSongId"
```
-->

* `user_id` `number` - 用户 id。
* `song_id` `number` - 歌曲 id。
* `asid` `number` - 查询条件。

**Returns** `Promise<unknown>`

云盘歌曲匹配纠正。
