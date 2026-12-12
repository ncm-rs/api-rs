# voicelist

## `voicelist.detail()`

<!--
```TOML ncm
summary = "声音列表详情"
path = "/api/voice/workbench/voicelist/detail"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voicelist/detail"
http.method = "GET"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<unknown>`

声音列表详情。

## `voicelist.list()`

<!--
```TOML ncm
summary = "声音列表"
path = "/api/voice/workbench/voices/by/voicelist"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voicelist/list"
http.method = "GET"

[params.limit]
default = "200"
default_on_falsy = true

[params.offset]
default = "0"
default_on_falsy = true

[params.voice_list_id]
wire = "voiceListId"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `200`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `voice_list_id` `number` - 声音列表 id。

**Returns** `Promise<unknown>`

声音列表。

## `voicelist.my.created()`

<!--
```TOML ncm
summary = "我创建的播客声音"
path = "/api/social/my/created/voicelist/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voicelist/my/created"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 20
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

我创建的播客声音。

## `voicelist.search()`

<!--
```TOML ncm
summary = "声音列表搜索"
path = "/api/search/voicelist/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/voicelist/search"
http.method = "GET"

[fixed_params]
scene = "normal"
e_r = true

[params.keyword]
default = ""
default_on_falsy = true

[params.limit]
default = "10"
default_on_falsy = true

[params.offset]
default = "30"
default_on_falsy = true
```
-->

* `keyword` `string` (optional) - 搜索关键词，默认 ``；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

声音列表搜索。
