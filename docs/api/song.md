# song

歌曲播放地址与下载地址。

## `song.url()`

<!--
```TOML ncm
path = "/api/song/enhance/player/url"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"

[params.ids]
wire = "id"
encoding = "csv"

[response]
model = "SongUrlItem"
list = true
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `br` `number` (optional) - 码率，默认 `999000`。

**Returns** `Promise<SongUrlItem[]>`

按码率获取播放地址。

## `song.url.v1()`

<!--
```TOML ncm
path = "/api/song/enhance/player/url/v1"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"

[params.ids]
encoding = "json_array"

[params.level]
ty = "enum:Level"

[params.immerse_type]
wire = "immerseType"
ty = "enum:ImmerseType"

[params.encode_type]
wire = "encodeType"
default = "flac"

[response]
model = "SongUrlItem"
list = true
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `level` `string` - 音质等级：`standard`、`exhigh`、`lossless`、`hires`、`jymaster`、`sky`。
* `unblock` `boolean` (optional) - 是否使用歌曲解锁。
* `immerse_type` `string` (optional) - 仅 `level=sky` 时生效，默认 `c51`。
* `encode_type` `string` (optional) - 编码类型，默认 `flac`。

**Returns** `Promise<SongUrlItem[]>`

按音质等级获取播放地址。

## `song.download.url()`

<!--
```TOML ncm
path = "/api/song/enhance/download/url/v1"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"

[params.song_id]
wire = "id"

[params.level]
ty = "enum:Level"

[response]
model = "SongUrlItem"
list = false
```
-->

* `song_id` `number` - 音乐 id，只允许单个。
* `level` `string` - 音质等级。
* `unblock` `boolean` (optional) - 是否使用歌曲解锁。

**Returns** `Promise<SongUrlItem>`

获取单曲下载地址。
