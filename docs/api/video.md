# video

## `video.category.list()`

<!--
```TOML ncm
summary = "视频分类列表"
path = "/api/cloudvideo/category/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/category/list"
http.method = "GET"

[fixed_params]
total = "true"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 99
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `99`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

视频分类列表。

## `video.detail()`

<!--
```TOML ncm
summary = "视频详情"
path = "/api/cloudvideo/v1/video/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/detail"
http.method = "GET"

[params.video_id]
wire = "id"
```
-->

* `video_id` `number` - 视频 id。

**Returns** `Promise<unknown>`

视频详情。

## `video.group()`

<!--
```TOML ncm
summary = "视频标签/分组下的视频"
path = "/api/videotimeline/videogroup/otherclient/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/group"
http.method = "GET"

[fixed_params]
need_preview_url = "true"
total = true

[params.video_id]
wire = "groupId"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `video_id` `number` - 视频 id。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

视频标签/分组下的视频。

## `video.group.list()`

<!--
```TOML ncm
summary = "视频分组列表"
path = "/api/cloudvideo/group/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/group/list"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

视频分组列表。

## `video.timeline.all()`

<!--
```TOML ncm
summary = "全部视频列表"
path = "/api/videotimeline/otherclient/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/timeline/all"
http.method = "GET"

[fixed_params]
groupId = 0
need_preview_url = "true"
total = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

全部视频列表。

## `video.timeline.recommend()`

<!--
```TOML ncm
summary = "推荐视频"
path = "/api/videotimeline/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/video/timeline/recommend"
http.method = "GET"

[fixed_params]
filterLives = "[]"
withProgramInfo = "true"
needUrl = "1"
resolution = "480"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

推荐视频。
