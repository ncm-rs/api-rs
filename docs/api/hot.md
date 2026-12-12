# hot

## `hot.topic()`

<!--
```TOML ncm
summary = "热门话题"
path = "/api/act/hot"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/hot/topic"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

热门话题。
