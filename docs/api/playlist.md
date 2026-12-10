# playlist

## `playlist.detail()`

<!--
```TOML ncm
path = "/api/v6/playlist/detail"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
alias = "/playlist/detail"

[params.playlist_id]
wire = "id"

[params.track_limit]
wire = "n"

[params.client_version]
wire = "s"
```
-->

* `playlist_id` `number` - 歌单 id
* `track_limit` `number` (optional) - 客户端会传 100000 以一次拿全 trackIds
* `client_version` `number` (optional) - 客户端版本参数，通常为 8

歌单详情；要拿全部歌曲需再调 song/detail。
