# msg

## `msg.forwards()`

<!--
```TOML ncm
summary = "@我"
path = "/api/forwards/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/msg/forwards"
http.method = "GET"

[fixed_params]
total = "true"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

@我。

## `msg.private()`

<!--
```TOML ncm
summary = "私信列表"
path = "/api/msg/private/users"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/msg/private"
http.method = "GET"

[fixed_params]
total = "true"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

私信列表。

## `msg.private.history()`

<!--
```TOML ncm
summary = "私信历史"
path = "/api/msg/private/history"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/msg/private/history"
http.method = "GET"

[fixed_params]
total = "true"

[params.user_id]
wire = "userId"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.before]
wire = "time"
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `user_id` `number` - 用户 id。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `before` `number` (optional) - 游标位置，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

私信历史。

## `msg.recentcontact()`

<!--
```TOML ncm
summary = "最近联系"
path = "/api/msg/recentcontact/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/msg/recentcontact"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

最近联系。
