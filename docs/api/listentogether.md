# listentogether

## `listentogether.heatbeat()`

<!--
```TOML ncm
summary = "一起听 发送心跳"
path = "/api/listen/together/heartbeat"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/listentogether/heatbeat"
http.method = "POST"
idempotent = false

[params.room_id]
wire = "roomId"

[params.song_id]
wire = "songId"

[params.play_status]
wire = "playStatus"
```
-->

* `room_id` `number` - 房间 id。
* `song_id` `number` - 歌曲 id。
* `play_status` `string` - 播放状态。
* `progress` `number` - 播放进度。

**Returns** `Promise<unknown>`

一起听 发送心跳。

## `listentogether.room.check()`

<!--
```TOML ncm
summary = "一起听 房间情况"
path = "/api/listen/together/room/check"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/listentogether/room/check"
http.method = "GET"

[params.room_id]
wire = "roomId"
```
-->

* `room_id` `number` - 房间 id。

**Returns** `Promise<unknown>`

一起听 房间情况。

## `listentogether.status()`

<!--
```TOML ncm
summary = "一起听状态"
path = "/api/listen/together/status/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/listentogether/status"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

一起听状态。

## `listentogether.sync.playlist.get()`

<!--
```TOML ncm
summary = "一起听 当前列表获取"
path = "/api/listen/together/sync/playlist/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/listentogether/sync/playlist/get"
http.method = "GET"

[params.room_id]
wire = "roomId"
```
-->

* `room_id` `number` - 房间 id。

**Returns** `Promise<unknown>`

一起听 当前列表获取。
