# song

歌曲详情、播放与下载地址、音质信息、动态封面和百科摘要。

## `song.detail()`

<!--
```TOML ncm
summary = "批量获取歌曲详情"
path = "/api/v3/song/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/detail"
http.method = "GET"

[params.ids]
wire = "c"
encoding = "json_object_array:id"
```
-->

* `ids` `number[]` - 音乐 id，每次查询建议不超过 1000 首。

**Returns** `Promise<unknown>`

按 id 批量查询歌曲详情。返回对象保留同级的 `songs` 和 `privileges` 字段，分别包含歌曲详情和播放权限。

## `song.url()`

<!--
```TOML ncm
summary = "按码率获取播放地址"
path = "/api/song/enhance/player/url"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.method = "GET"

[params.ids]
wire = "id"
encoding = "csv"

[params.br]
wire_type = "integer"
default = 999000

[response]
model = "SongUrlItem"
list = true
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `br` `number` (optional) - 码率，默认 `999000`。

**Returns** `Promise<SongUrlItem[]>`

按码率获取播放地址，结果保持服务端响应的顺序。请求多首歌时可按返回条目的 `id` 关联。

<details>
<summary>示例返回</summary>

```json
{
  "code": 200,
  "data": [
    {
      "id": 33894312,
      "url": "https://m801.music.126.net/demo/33894312.mp3",
      "br": 320000,
      "size": 12345678,
      "fee": 0,
      "level": "exhigh",
      "encodeType": "flac",
      "freeTrialInfo": null
    }
  ]
}
```

</details>

## `song.url.v1()`

<!--
```TOML ncm
summary = "按音质获取播放地址"
path = "/api/song/enhance/player/url/v1"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"
http.method = "GET"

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
* `unblock` `boolean` (optional) - 随请求发给上游的解锁选项。
* `immerse_type` `string` (optional) - 空间音频类型，使用 `level=sky` 时可指定 `c51`。省略时由上游处理。
* `encode_type` `string` (optional) - 编码类型，默认 `flac`。

**Returns** `Promise<SongUrlItem[]>`

按音质等级获取播放地址。

<details>
<summary>示例返回</summary>

```json
{
  "code": 200,
  "data": [
    {
      "id": 33894312,
      "url": "https://m801.music.126.net/demo/33894312-v1.mp3",
      "br": 320000,
      "size": 12345678,
      "fee": 0,
      "level": "exhigh",
      "encodeType": "flac",
      "freeTrialInfo": null
    }
  ]
}
```

</details>

## `song.download.url()`

<!--
```TOML ncm
summary = "获取歌曲下载地址"
path = "/api/song/enhance/download/url/v1"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.method = "GET"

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
* `unblock` `boolean` (optional) - 随请求发给上游的解锁选项。

**Returns** `Promise<SongUrlItem>`

获取单曲下载地址。

<details>
<summary>示例返回</summary>

```json
{
  "code": 200,
  "data": {
    "id": 33894312,
    "url": "https://m801.music.126.net/demo/33894312-download.mp3",
    "br": 320000,
    "size": 12345678,
    "fee": 0,
    "level": "exhigh",
    "encodeType": "flac",
    "freeTrialInfo": null
  }
}
```

</details>

## `song.music.detail()`

<!--
```TOML ncm
summary = "获取歌曲音频信息"
path = "/api/song/music/detail/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/music/detail"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

获取指定歌曲各音质对应的音频文件信息。`h`、`sq`、`hr` 等字段可能为 `null`。

## `song.dynamic.cover()`

<!--
```TOML ncm
summary = "获取歌曲动态封面"
path = "/api/songplay/dynamic-cover"
envelope = "eapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/song/dynamic/cover"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

登录后获取指定歌曲的动态封面。Rust 调用方使用 `into_optional_result()`，有封面时得到 `Some`，成功且载荷为空时得到 `None`，登录失效时得到 `Error::AuthRequired`。

## `song.wiki.summary()`

<!--
```TOML ncm
summary = "获取歌曲百科摘要"
path = "/api/song/play/about/block/page"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/wiki/summary"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

获取指定歌曲的音乐百科摘要。返回对象的 `blocks` 列出本页内容。
