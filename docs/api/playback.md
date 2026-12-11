# playback

## `playback.weblog()`

<!--
```TOML ncm
summary = "上报经典播放事件日志"
path = "/api/feedback/weblog"
envelope = "eapi"
platforms = ["osx"]
host = "clientlog"
auth = "authenticated"
idempotent = false
http.route = "/playback/weblog"
```
-->

* `logs` `string` - 已序列化的播放事件 JSON 数组。

**Returns** `Promise<unknown>`

向客户端日志服务提交一次播放事件请求。两步听歌打卡使用 `ncm_flows::playback::scrobble`，由调用方传入实际播放的歌曲、来源和播放时长（秒）。上游通用 `/weblog` 模块默认使用另一套信封和域名。

## `playback.recent.songs()`

<!--
```TOML ncm
summary = "获取最近播放歌曲"
path = "/api/play-record/song/list"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/record/recent/song"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回的最近播放条数，省略或传入数值 `0` 时使用 `100`。

**Returns** `Promise<unknown>`

查询当前登录账户的最近播放歌曲。

## `playback.upload()`

<!--
```TOML ncm
summary = "上传 NCBL 桌面播放日志"
path = "/api/clientlog/encrypt/upload?multiupload=true"
envelope = "ncbl"
platforms = ["pc"]
host = "clientlog3"
auth = "authenticated"
idempotent = false
http.route = "/playback/upload"
```
-->

* `meta` `string` - 桌面会话的 NCBL 元数据 JSON。
* `record` `string` - 一条由时间、动作和事件 JSON 组成的桌面日志。
* `file_name` `string` - 本次上传的文件名，供调用方核对回执。
* `cookie` `string` - 与元数据对应的登录会话 Cookie。
* `app_version` `string` - 该桌面会话使用的客户端版本。

**Returns** `Promise<unknown>`

上传一份 NCBL v3 日志。听歌打卡使用 `ncm_flows::playback::scrobble_v1`，由 flow 从登录会话派生元数据，依次提交 PLV 和 PLD，并核对每个文件的 `successfiles` 回执。
