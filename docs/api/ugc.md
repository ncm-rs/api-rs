# ugc

## `ugc.album.get()`

<!--
```TOML ncm
summary = "专辑简要百科信息"
path = "/api/rep/ugc/album/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/album/get"
http.method = "GET"

[params.album_id]
wire = "albumId"
```
-->

* `album_id` `number` - 专辑 id。

**Returns** `Promise<unknown>`

专辑简要百科信息。

## `ugc.artist.get()`

<!--
```TOML ncm
summary = "歌手简要百科信息"
path = "/api/rep/ugc/artist/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/artist/get"
http.method = "GET"

[params.artist_id]
wire = "artistId"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<unknown>`

歌手简要百科信息。

## `ugc.artist.search()`

<!--
```TOML ncm
summary = "搜索歌手"
path = "/api/rep/ugc/artist/search"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/artist/search"
http.method = "GET"

[params.limit]
default = 40
default_on_falsy = true
```
-->

* `keyword` `string` - 搜索关键词。
* `limit` `number` (optional) - 返回数量，默认 `40`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

搜索歌手。

## `ugc.detail()`

<!--
```TOML ncm
summary = "用户贡献内容"
path = "/api/rep/ugc/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/detail"
http.method = "GET"

[params.audit_status]
wire = "auditStatus"
default = ""
default_on_falsy = true

[params.limit]
default = 10
default_on_falsy = true

[params.offset]
default = 0
default_on_falsy = true

[params.order]
default = "desc"
default_on_falsy = true

[params.sort_by]
wire = "sortBy"
default = "createTime"
default_on_falsy = true

[params.type]
wire_type = "json"
default = 1
default_on_falsy = true
```
-->

* `audit_status` `string` (optional) - 查询条件，默认 ``；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `order` `string` (optional) - 排序方式，默认 `desc`；传入空串时使用默认值。
* `sort_by` `string` (optional) - 查询条件，默认 `createTime`；传入空串时使用默认值。
* `type` `json` (optional) - 类型，默认 `1`；传入 `0`、`false`、`null` 或空串时使用默认值。

**Returns** `Promise<unknown>`

用户贡献内容。

## `ugc.mv.get()`

<!--
```TOML ncm
summary = "MV简要百科信息"
path = "/api/rep/ugc/mv/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/mv/get"
http.method = "GET"

[params.mv_id]
wire = "mvId"
```
-->

* `mv_id` `number` - MV id。

**Returns** `Promise<unknown>`

MV简要百科信息。

## `ugc.song.get()`

<!--
```TOML ncm
summary = "歌曲简要百科信息"
path = "/api/rep/ugc/song/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/song/get"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

歌曲简要百科信息。

## `ugc.user.devote()`

<!--
```TOML ncm
summary = "用户贡献条目、积分、云贝数量"
path = "/api/rep/ugc/user/devote"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/ugc/user/devote"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

用户贡献条目、积分、云贝数量。
