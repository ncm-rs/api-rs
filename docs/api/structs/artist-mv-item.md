# `ArtistMvItem`

歌手 MV 条目。

<!--
```TOML ncm
[fields.artist_name]
wire = "artistName"

[fields.imgurl]
wire = "imgurl"

[fields.play_count]
wire = "playCount"

[fields.publish_time]
wire = "publishTime"
```
-->

* `id` `number` - MV id
* `artist` `Artist` (optional) - 歌手
* `artist_name` `string` (optional) - 歌手名
* `duration` `number` (optional) - 时长，单位毫秒
* `imgurl` `string` (optional) - 封面地址
* `name` `string` (optional) - MV 名
* `play_count` `number` (optional) - 播放数
* `publish_time` `string` (optional) - 发布时间
* `subed` `boolean` (optional) - 当前账号是否已收藏
