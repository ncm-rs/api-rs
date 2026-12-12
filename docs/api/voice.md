# voice

## `voice.detail()`

<!--
```TOML ncm
summary = "声音详情"
path = "/api/voice/workbench/voice/detail"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voice/detail"
http.method = "GET"

[params.voice_id]
wire = "id"
```
-->

* `voice_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

声音详情。

## `voice.lyric()`

<!--
```TOML ncm
summary = "声音歌词"
path = "/api/voice/lyric/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voice/lyric"
http.method = "GET"

[params.voice_id]
wire = "programId"
```
-->

* `voice_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

声音歌词。
