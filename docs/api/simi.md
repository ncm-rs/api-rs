# simi

## `simi.artist()`

<!--
```TOML ncm
summary = "相似歌手"
path = "/api/discovery/simiArtist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/simi/artist"
http.method = "GET"

[params.artist_id]
wire = "artistid"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<unknown>`

相似歌手。

## `simi.mv()`

<!--
```TOML ncm
summary = "相似 MV"
path = "/api/discovery/simiMV"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/simi/mv"
http.method = "GET"
```
-->

* `mvid` `number` - 查询条件。

**Returns** `Promise<unknown>`

相似 MV。

## `simi.playlist()`

<!--
```TOML ncm
summary = "相似歌单"
path = "/api/discovery/simiPlaylist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/simi/playlist"
http.method = "GET"

[params.playlist_id]
wire = "songid"

[params.limit]
wire_type = "integer"
default = 50
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `playlist_id` `number` - 歌单 id。
* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

相似歌单。

## `simi.song()`

<!--
```TOML ncm
summary = "相似歌曲"
path = "/api/v1/discovery/simiSong"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/simi/song"
http.method = "GET"

[params.song_id]
wire = "songid"

[params.limit]
wire_type = "integer"
default = 50
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `song_id` `number` - 歌曲 id。
* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

相似歌曲。

## `simi.user()`

<!--
```TOML ncm
summary = "相似用户"
path = "/api/discovery/simiUser"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/simi/user"
http.method = "GET"

[params.user_id]
wire = "songid"

[params.limit]
default = 50
default_on_falsy = true

[params.offset]
default = 0
default_on_falsy = true
```
-->

* `user_id` `number` - 用户 id。
* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

相似用户。
