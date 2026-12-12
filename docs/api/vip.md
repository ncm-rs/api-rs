# vip

## `vip.growthpoint()`

<!--
```TOML ncm
summary = "会员成长值"
path = "/api/vipnewcenter/app/level/growhpoint/basic"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/growthpoint"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

会员成长值。

## `vip.growthpoint.details()`

<!--
```TOML ncm
summary = "会员成长值领取记录"
path = "/api/vipnewcenter/app/level/growth/details"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/growthpoint/details"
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

会员成长值领取记录。

## `vip.growthpoint.get()`

<!--
```TOML ncm
summary = "领取会员成长值"
path = "/api/vipnewcenter/app/level/task/reward/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/growthpoint/get"
http.method = "POST"
idempotent = false

[params.ids]
wire = "taskIds"
```
-->

* `ids` `string` - 查询条件。

**Returns** `Promise<unknown>`

领取会员成长值。

## `vip.info()`

<!--
```TOML ncm
summary = "获取 VIP 信息"
path = "/api/music-vip-membership/front/vip/info"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/info"
http.method = "GET"

[params.user_id]
wire = "userId"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

获取 VIP 信息。

## `vip.info.v2()`

<!--
```TOML ncm
summary = "获取 VIP 信息 v2"
path = "/api/music-vip-membership/client/vip/info"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/info/v2"
http.method = "GET"

[params.user_id]
wire = "userId"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

获取 VIP 信息 v2。

## `vip.tasks()`

<!--
```TOML ncm
summary = "会员任务列表"
path = "/api/vipnewcenter/app/level/task/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/vip/tasks"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

会员任务列表。
