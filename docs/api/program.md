# program

## `program.recommend()`

<!--
```TOML ncm
summary = "推荐节目"
path = "/api/program/recommend/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/program/recommend"
http.method = "GET"

[params.type]
wire = "cateId"

[params.limit]
wire_type = "integer"
default = 10
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `type` `string` - 类型。
* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

推荐节目。
