# playlist

## `playlist.detail()`

<!--
```TOML ncm
summary = "获取歌单详情"
path = "/api/v6/playlist/detail"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/detail"
http.method = "GET"

[params.playlist_id]
wire = "id"

[params.track_limit]
wire = "n"
wire_type = "integer"
default = 100000

[params.client_version]
wire = "s"
wire_type = "integer"
default = 8
```
-->

* `playlist_id` `number` - 歌单 id
* `track_limit` `number` (optional) - 请求的歌曲数量上限，默认 `100000`。
* `client_version` `number` (optional) - 返回最近收藏该歌单的用户数，默认 `8`。

歌单详情；要拿全部歌曲需再调 song/detail。

## `playlist.catlist()`

<!--
```TOML ncm
summary = "获取歌单分类"
path = "/api/playlist/catalogue"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/catlist"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取歌单分类目录。`categories` 包含分类名称，`sub` 中的标签通过 `category` 关联分类。

## `playlist.hot()`

<!--
```TOML ncm
summary = "获取热门歌单标签"
path = "/api/playlist/hottags"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/hot"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取热门歌单分类，返回对象的 `tags` 列出热门标签。
