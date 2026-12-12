# `PlaylistCategoryListData`

歌单分类首页响应载荷。

<!--
```TOML ncm
[fields.alg_map]
wire = "algMap"

[fields.high_quality]
wire = "highQuality"

[fields.playlist_ids]
wire = "playlistIds"
```
-->

* `alg_map` `object` (optional) - 推荐算法对应的歌单 id
* `banners` `object` (optional) - 首页横幅列表
* `high_quality` `object` (optional) - 精品歌单信息
* `playlist_ids` `number[]` (optional) - 歌单 id 列表
* `playlists` `Playlist[]` (optional) - 推荐歌单
