# topic

## `topic.detail()`

<!--
```TOML ncm
summary = "话题详情"
path = "/api/act/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/topic/detail"
http.method = "GET"
```
-->

* `actid` `number` - 查询条件。

**Returns** `Promise<unknown>`

话题详情。

## `topic.detail.event.hot()`

<!--
```TOML ncm
summary = "话题详情热门动态"
path = "/api/act/event/hot"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/topic/detail/event/hot"
http.method = "GET"
```
-->

* `actid` `number` - 查询条件。

**Returns** `Promise<unknown>`

话题详情热门动态。

## `topic.sublist()`

<!--
```TOML ncm
summary = "收藏的专栏"
path = "/api/topic/sublist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/topic/sublist"
http.method = "GET"

[fixed_params]
total = true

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

* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

收藏的专栏。
