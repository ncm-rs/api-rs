# mlog

## `mlog.to.video()`

<!--
```TOML ncm
summary = "将mlog id转为video id"
path = "/api/mlog/video/convert/id"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mlog/to/video"
http.method = "GET"

[params.mlog_id]
wire = "mlogId"
```
-->

* `mlog_id` `string` - 查询条件。

**Returns** `Promise<unknown>`

将mlog id转为video id。

## `mlog.url()`

<!--
```TOML ncm
summary = "mlog链接"
path = "/api/mlog/detail/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/mlog/url"
http.method = "GET"

[fixed_params]
type = 1

[params.mlog_id]
wire = "id"

[params.res]
wire = "resolution"
wire_type = "integer"
default = 1080
default_on_falsy = true
```
-->

* `mlog_id` `string` - 查询条件。
* `res` `number` (optional) - 查询条件，默认 `1080`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

mlog链接。
