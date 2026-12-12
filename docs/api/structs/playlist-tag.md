# `PlaylistTag`

歌单标签。

<!--
```TOML ncm
[fields.create_time]
wire = "createTime"

[fields.used_count]
wire = "usedCount"

[fields.playlist_tag]
wire = "playlistTag"

[fields.kind]
wire = "type"
```
-->

* `id` `number` - 标签 id
* `name` `string` (optional) - 标签名
* `category` `number` (optional) - 所属分类 id
* `hot` `boolean` (optional) - 是否热门
* `activity` `boolean` (optional) - 是否活动标签
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `used_count` `number` (optional) - 使用次数
* `kind` `number` (optional) - 标签类型
* `position` `number` (optional) - 排序位置
* `playlist_tag` `object` (optional) - 标签的完整信息
