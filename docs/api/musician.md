# musician

## `musician.cloudbean()`

<!--
```TOML ncm
summary = "账号云豆数"
path = "/api/cloudbean/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/cloudbean"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

账号云豆数。

## `musician.cloudbean.obtain()`

<!--
```TOML ncm
summary = "领取云豆"
path = "/api/nmusician/workbench/mission/reward/obtain/new"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/cloudbean/obtain"
http.method = "POST"
idempotent = false

[params.id]
wire = "userMissionId"
```
-->

* `id` `number` - 查询条件。
* `period` `string` - 查询条件。

**Returns** `Promise<unknown>`

领取云豆。

## `musician.data.overview()`

<!--
```TOML ncm
summary = "音乐人数据概况"
path = "/api/creator/musician/statistic/data/overview/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/data/overview"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

音乐人数据概况。

## `musician.play.trend()`

<!--
```TOML ncm
summary = "音乐人歌曲播放趋势"
path = "/api/creator/musician/play/count/statistic/data/trend/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/play/trend"
http.method = "GET"

[params.start_time]
wire = "startTime"

[params.end_time]
wire = "endTime"
```
-->

* `start_time` `string` - 查询条件。
* `end_time` `string` - 查询条件。

**Returns** `Promise<unknown>`

音乐人歌曲播放趋势。

## `musician.tasks()`

<!--
```TOML ncm
summary = "获取音乐人任务"
path = "/api/nmusician/workbench/mission/cycle/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/tasks"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取音乐人任务。

## `musician.tasks.new()`

<!--
```TOML ncm
summary = "获取音乐人任务(新)"
path = "/api/nmusician/workbench/mission/stage/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/tasks/new"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取音乐人任务(新)。

## `musician.vip.tasks()`

<!--
```TOML ncm
summary = "获取音乐人VIP任务"
path = "/api/nmusician/workbench/special/right/vip/info"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/musician/vip/tasks"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取音乐人VIP任务。
