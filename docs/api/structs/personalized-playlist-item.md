# `PersonalizedPlaylistItem`

推荐歌单条目。

<!--
```TOML ncm
[fields.kind]
wire = "type"

[fields.can_dislike]
wire = "canDislike"

[fields.high_quality]
wire = "highQuality"

[fields.pic_url]
wire = "picUrl"

[fields.play_count]
wire = "playCount"

[fields.track_count]
wire = "trackCount"

[fields.track_number_update_time]
wire = "trackNumberUpdateTime"
```
-->

* `id` `number` - 歌单 id
* `alg` `string` (optional) - 推荐算法标识
* `can_dislike` `boolean` (optional) - 是否可标记不喜欢
* `copywriter` `string` (optional) - 推荐文案
* `high_quality` `boolean` (optional) - 是否精品歌单
* `name` `string` (optional) - 歌单名
* `pic_url` `string` (optional) - 封面地址
* `play_count` `object` (optional) - 播放数
* `track_count` `number` (optional) - 歌曲数
* `track_number_update_time` `number` (optional) - 歌曲列表更新时间
* `kind` `number` (optional) - 资源类型
