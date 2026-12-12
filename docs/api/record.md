# record

## `record.recent.album()`

<!--
```TOML ncm
summary = "最近播放-专辑"
path = "/api/play-record/album/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/album"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-专辑。

## `record.recent.dj()`

<!--
```TOML ncm
summary = "最近播放-电台"
path = "/api/play-record/djradio/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/dj"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-电台。

## `record.recent.playlist()`

<!--
```TOML ncm
summary = "最近播放-歌单"
path = "/api/play-record/playlist/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/playlist"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-歌单。

## `record.recent.song()`

<!--
```TOML ncm
summary = "最近播放-歌曲"
path = "/api/play-record/song/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/song"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-歌曲。

## `record.recent.video()`

<!--
```TOML ncm
summary = "最近播放-视频"
path = "/api/play-record/newvideo/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/video"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-视频。

## `record.recent.voice()`

<!--
```TOML ncm
summary = "最近播放-声音"
path = "/api/play-record/voice/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/record/recent/voice"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最近播放-声音。
