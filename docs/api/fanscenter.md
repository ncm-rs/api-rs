# fanscenter

## `fanscenter.basicinfo.age.get()`

<!--
```TOML ncm
summary = "粉丝年龄比例"
path = "/api/fanscenter/basicinfo/age/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/fanscenter/basicinfo/age/get"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

粉丝年龄比例。

## `fanscenter.basicinfo.gender.get()`

<!--
```TOML ncm
summary = "粉丝性别比例"
path = "/api/fanscenter/basicinfo/gender/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/fanscenter/basicinfo/gender/get"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

粉丝性别比例。

## `fanscenter.basicinfo.province.get()`

<!--
```TOML ncm
summary = "粉丝省份比例"
path = "/api/fanscenter/basicinfo/province/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/fanscenter/basicinfo/province/get"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

粉丝省份比例。

## `fanscenter.overview.get()`

<!--
```TOML ncm
summary = "粉丝数量"
path = "/api/fanscenter/overview/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/fanscenter/overview/get"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

粉丝数量。

## `fanscenter.trend.list()`

<!--
```TOML ncm
summary = "粉丝来源"
path = "/api/fanscenter/trend/list"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/fanscenter/trend/list"
http.method = "GET"

[params.start_time]
wire = "startTime"

[params.end_time]
wire = "endTime"

[params.type]
wire_type = "json"
default = 0
default_on_falsy = true
```
-->

* `start_time` `string` - 查询条件。
* `end_time` `string` - 查询条件。
* `type` `json` (optional) - 类型，默认 `0`；传入 `0`、`false`、`null` 或空串时使用默认值。

**Returns** `Promise<unknown>`

粉丝来源。
