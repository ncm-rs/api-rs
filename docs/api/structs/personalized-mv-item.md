# `PersonalizedMvItem`

推荐 MV 条目。

<!--
```TOML ncm
[fields.artist_id]
wire = "artistId"

[fields.artist_name]
wire = "artistName"

[fields.can_dislike]
wire = "canDislike"

[fields.pic_url]
wire = "picUrl"

[fields.play_count]
wire = "playCount"

[fields.track_number_update_time]
wire = "trackNumberUpdateTime"

[fields.kind]
wire = "type"
```
-->

* `id` `number` - MV id
* `alg` `string` (optional) - 推荐算法标识
* `artist_id` `number` (optional) - 歌手 id
* `artist_name` `string` (optional) - 歌手名
* `artists` `Artist[]` (optional) - 歌手列表
* `can_dislike` `boolean` (optional) - 是否可标记不喜欢
* `copywriter` `string` (optional) - 推荐文案
* `duration` `number` (optional) - 时长，单位毫秒
* `name` `string` (optional) - MV 名
* `pic_url` `string` (optional) - 封面地址
* `play_count` `number` (optional) - 播放数
* `subed` `boolean` (optional) - 当前账号是否已收藏
* `track_number_update_time` `number` (optional) - 列表更新时间
* `kind` `number` (optional) - 资源类型
