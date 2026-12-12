# `PlaylistRecommendationItem`

推荐歌单简要信息。

<!--
```TOML ncm
[fields.cover_img_url]
wire = "coverImgUrl"

[fields.play_count]
wire = "playCount"

[fields.special_type]
wire = "specialType"
```
-->

* `id` `number` - 歌单 id
* `action` `string` (optional) - 客户端跳转指令
* `cover_img_url` `string` (optional) - 封面地址
* `name` `string` (optional) - 歌单名
* `play_count` `number` (optional) - 播放数
* `special_type` `number` (optional) - 特殊类型
