# `PlaylistDetailData`

<!--
```TOML ncm
[fields.from_user_count]
wire = "fromUserCount"
```
-->

歌单详情的响应载荷，`playlist` 与 `privileges` 同处顶层。

* `playlist` `Playlist` - 歌单详情
* `privileges` `Privilege[]` (optional) - 与歌单歌曲对应的播放权限
* `from_user_count` `number` (optional) - 最近收藏该歌单的用户数
