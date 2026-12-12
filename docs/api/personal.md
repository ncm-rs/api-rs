# personal

## `personal.fm()`

<!--
```TOML ncm
summary = "私人 FM"
path = "/api/v1/radio/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personal/fm"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

私人 FM。

## `personal.fm.mode()`

<!--
```TOML ncm
summary = "私人 FM 模式"
path = "/api/v1/radio/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personal/fm/mode"
http.method = "GET"

[params.submode]
wire = "subMode"

[params.limit]
wire_type = "integer"
default = 3
default_on_falsy = true
```
-->

* `mode` `string` - 模式。
* `submode` `string` - 子模式。
* `limit` `number` (optional) - 返回数量，默认 `3`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

私人 FM 模式。
