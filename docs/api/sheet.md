# sheet

## `sheet.list()`

<!--
```TOML ncm
summary = "乐谱列表"
path = "/api/music/sheet/list/v1"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/sheet/list"
http.method = "GET"

[params.ab]
wire = "abTest"
default = "b"
default_on_falsy = true
```
-->

* `id` `number` - 查询条件。
* `ab` `string` (optional) - 查询条件，默认 `b`；传入空串时使用默认值。

**Returns** `Promise<unknown>`

乐谱列表。

## `sheet.preview()`

<!--
```TOML ncm
summary = "乐谱预览"
path = "/api/music/sheet/preview/info"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/sheet/preview"
http.method = "GET"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<unknown>`

乐谱预览。
