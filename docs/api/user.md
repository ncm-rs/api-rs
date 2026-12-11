# user

## `user.account()`

<!--
```TOML ncm
summary = "获取当前账号信息"
path = "/api/nuser/account/get"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/account"
http.method = "GET"
```
-->


获取当前登录账号信息。

## `user.level()`

<!--
```TOML ncm
summary = "获取当前账号等级"
path = "/api/user/level"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/level"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取当前登录用户的等级、登录天数、听歌次数和升到下一等级的进度。

## `user.record()`

<!--
```TOML ncm
summary = "获取用户听歌排行"
path = "/api/v1/play/record"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/record"
http.method = "GET"

[params.user_id]
wire = "uid"

[params.period]
wire = "type"
ty = "enum:ListeningPeriod"
wire_type = "integer"
default = 0
```
-->

* `user_id` `number` - 要查询的用户 ID。
* `period` `string` (optional) - 统计范围，默认 `0`（全部时间），`1` 为最近一周。

**Returns** `Promise<unknown>`

查询用户的听歌排行。全部时间的记录位于 `allData`，最近一周的记录位于 `weekData`。
