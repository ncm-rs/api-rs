# `PersonalizedDjProgramItem`

推荐电台节目条目。

<!--
```TOML ncm
[fields.kind]
wire = "type"

[fields.can_dislike]
wire = "canDislike"

[fields.pic_url]
wire = "picUrl"

[fields.track_number_update_time]
wire = "trackNumberUpdateTime"
```
-->

* `id` `number` - 节目 id
* `alg` `string` (optional) - 推荐算法标识
* `can_dislike` `boolean` (optional) - 是否可标记不喜欢
* `copywriter` `string` (optional) - 推荐文案
* `name` `string` (optional) - 节目名
* `pic_url` `string` (optional) - 封面地址
* `program` `object` (optional) - 节目详情
* `track_number_update_time` `number` (optional) - 列表更新时间
* `kind` `number` (optional) - 资源类型
