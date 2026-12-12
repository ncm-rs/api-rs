# yunbei

## `yunbei.get()`

<!--
```TOML ncm
summary = "云贝数量"
path = "/api/point/signed/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/get"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

云贝数量。

## `yunbei.expense()`

<!--
```TOML ncm
summary = "云贝支出记录"
path = "/api/point/expense"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/expense"
http.method = "GET"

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

* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

云贝支出记录。

## `yunbei.info()`

<!--
```TOML ncm
summary = "云贝账户信息"
path = "/api/v1/user/info"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/info"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

云贝账户信息。

## `yunbei.rcmd.song()`

<!--
```TOML ncm
summary = "云贝推歌"
path = "/api/yunbei/rcmd/song/submit"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/rcmd/song"
http.method = "POST"
idempotent = false

[fixed_params]
scene = ""
fromUserId = -1

[params.id]
wire = "songId"

[params.reason]
default = "好歌献给你"
default_on_falsy = true

[params.yunbei_num]
wire = "yunbeiNum"
wire_type = "integer"
default = 10
default_on_falsy = true
```
-->

* `id` `number` - 查询条件。
* `reason` `string` (optional) - 原因，默认 `好歌献给你`；传入空串时使用默认值。
* `yunbei_num` `number` (optional) - 云贝数量，默认 `10`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

云贝推歌。

## `yunbei.receipt()`

<!--
```TOML ncm
summary = "云贝收入记录"
path = "/api/point/receipt"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/receipt"
http.method = "GET"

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

* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

云贝收入记录。

## `yunbei.task.finish()`

<!--
```TOML ncm
summary = "云贝完成任务"
path = "/api/usertool/task/point/receive"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/task/finish"
http.method = "POST"
idempotent = false

[params.user_task_id]
wire = "userTaskId"

[params.deposit_code]
wire = "depositCode"
default = "0"
default_on_falsy = true
```
-->

* `user_task_id` `number` - 用户任务 id。
* `deposit_code` `string` (optional) - 领取代码，默认 `0`；传入空串时使用默认值。

**Returns** `Promise<unknown>`

云贝完成任务。

## `yunbei.tasks()`

<!--
```TOML ncm
summary = "云贝所有任务列表"
path = "/api/usertool/task/list/all"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/tasks"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

云贝所有任务列表。

## `yunbei.tasks.todo()`

<!--
```TOML ncm
summary = "云贝待完成任务列表"
path = "/api/usertool/task/todo/query"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/tasks/todo"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

云贝待完成任务列表。

## `yunbei.today()`

<!--
```TOML ncm
summary = "云贝今日签到信息"
path = "/api/point/today/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/yunbei/today"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

云贝今日签到信息。
