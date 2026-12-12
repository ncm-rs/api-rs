# recommend

## `recommend.resource()`

<!--
```TOML ncm
summary = "推荐歌单（需要登录）"
path = "/api/v1/discovery/recommend/resource"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/recommend/resource"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

推荐歌单（需要登录）。

## `recommend.songs()`

<!--
```TOML ncm
summary = "每日推荐歌曲（需要登录）"
path = "/api/v3/discovery/recommend/songs"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/recommend/songs"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

每日推荐歌曲（需要登录）。

## `recommend.songs.dislike()`

<!--
```TOML ncm
summary = "不喜欢推荐歌曲"
path = "/api/v2/discovery/recommend/dislike"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/recommend/songs/dislike"
http.method = "POST"
idempotent = false

[fixed_params]
resType = 4
sceneType = 1

[params.id]
wire = "resId"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<unknown>`

不喜欢推荐歌曲。
