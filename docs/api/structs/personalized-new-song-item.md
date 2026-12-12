# `PersonalizedNewSongItem`

推荐新歌条目。

<!--
```TOML ncm
[fields.can_dislike]
wire = "canDislike"

[fields.pic_url]
wire = "picUrl"
```
-->

* `id` `number` - 推荐条目 id
* `alg` `string` (optional) - 推荐算法标识
* `can_dislike` `boolean` (optional) - 是否可标记不喜欢
* `copywriter` `string` (optional) - 推荐文案
* `name` `string` (optional) - 歌曲名
* `pic_url` `string` (optional) - 封面地址
* `song` `Song` (optional) - 歌曲详情
