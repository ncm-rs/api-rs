# `PlaylistRecommendationsData`

相似歌单推荐响应载荷。

<!--
```TOML ncm
[fields.jump_url]
wire = "jumpUrl"

[fields.rcmd_title]
wire = "rcmdTitle"

[fields.rec_playlist]
wire = "recPlaylist"
```
-->

* `jump_url` `string` (optional) - 客户端跳转地址
* `rcmd_title` `string` (optional) - 推荐标题
* `rec_playlist` `PlaylistRecommendation[]` (optional) - 相似歌单
