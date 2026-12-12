# style

## `style.album()`

<!--
```TOML ncm
summary = "曲风-专辑"
path = "/api/style-tag/home/album"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/album"
http.method = "GET"

[params.cursor]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.size]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.tag_id]
wire = "tagId"

[params.sort]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `cursor` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。
* `size` `number` (optional) - 查询条件，默认 `20`；传入数值 `0` 时使用默认值。
* `tag_id` `number` - 查询条件。
* `sort` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

曲风-专辑。

## `style.artist()`

<!--
```TOML ncm
summary = "曲风-歌手"
path = "/api/style-tag/home/artist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/artist"
http.method = "GET"

[fixed_params]
sort = 0

[params.cursor]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.size]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.tag_id]
wire = "tagId"
```
-->

* `cursor` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。
* `size` `number` (optional) - 查询条件，默认 `20`；传入数值 `0` 时使用默认值。
* `tag_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

曲风-歌手。

## `style.detail()`

<!--
```TOML ncm
summary = "曲风详情"
path = "/api/style-tag/home/head"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/detail"
http.method = "GET"

[params.tag_id]
wire = "tagId"
```
-->

* `tag_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

曲风详情。

## `style.list()`

<!--
```TOML ncm
summary = "曲风列表"
path = "/api/tag/list/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/list"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

曲风列表。

## `style.playlist()`

<!--
```TOML ncm
summary = "曲风-歌单"
path = "/api/style-tag/home/playlist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/playlist"
http.method = "GET"

[fixed_params]
sort = 0

[params.cursor]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.size]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.tag_id]
wire = "tagId"
```
-->

* `cursor` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。
* `size` `number` (optional) - 查询条件，默认 `20`；传入数值 `0` 时使用默认值。
* `tag_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

曲风-歌单。

## `style.preference()`

<!--
```TOML ncm
summary = "曲风偏好"
path = "/api/tag/my/preference/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/preference"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

曲风偏好。

## `style.song()`

<!--
```TOML ncm
summary = "曲风-歌曲"
path = "/api/style-tag/home/song"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/style/song"
http.method = "GET"

[params.cursor]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.size]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.tag_id]
wire = "tagId"

[params.sort]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `cursor` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。
* `size` `number` (optional) - 查询条件，默认 `20`；传入数值 `0` 时使用默认值。
* `tag_id` `number` - 查询条件。
* `sort` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

曲风-歌曲。
