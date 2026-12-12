# mv

## `mv.detail()`

<!--
```TOML ncm
summary = "MV 详情"
path = "/api/v1/mv/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mv/detail"
http.method = "GET"

[params.mvid]
wire = "id"
```
-->

* `mvid` `number` - 查询条件。

**Returns** `Promise<unknown>`

MV 详情。

## `mv.exclusive.rcmd()`

<!--
```TOML ncm
summary = "网易出品"
path = "/api/mv/exclusive/rcmd"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mv/exclusive/rcmd"
http.method = "GET"

[params.offset]
default = 0
default_on_falsy = true

[params.limit]
default = 30
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

网易出品。

## `mv.first()`

<!--
```TOML ncm
summary = "最新 MV"
path = "/api/mv/first"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mv/first"
http.method = "GET"

[fixed_params]
total = true

[params.area]
default = ""
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true
```
-->

* `area` `string` (optional) - 地区分类，默认 ``；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

最新 MV。

## `mv.sublist()`

<!--
```TOML ncm
summary = "MV 收藏列表"
path = "/api/cloudvideo/allvideo/sublist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mv/sublist"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 25
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `25`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

MV 收藏列表。

## `mv.url()`

<!--
```TOML ncm
summary = "MV 播放链接"
path = "/api/song/enhance/play/mv/url"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mv/url"
http.method = "GET"

[params.mv_id]
wire = "id"

[params.r]
wire_type = "integer"
default = 1080
default_on_falsy = true
```
-->

* `mv_id` `number` - MV id。
* `r` `number` (optional) - 查询条件，默认 `1080`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

MV 播放链接。
