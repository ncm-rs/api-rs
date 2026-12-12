# `DjProgramData`

电台节目条目。

<!--
```TOML ncm
[fields.category_id]
wire = "categoryId"

[fields.comment_count]
wire = "commentCount"

[fields.cover_url]
wire = "coverUrl"

[fields.create_time]
wire = "createTime"

[fields.listener_count]
wire = "listenerCount"

[fields.main_track_id]
wire = "mainTrackId"

[fields.program_fee_type]
wire = "programFeeType"
```
-->

* `id` `number` - 节目 id
* `category_id` `number` (optional) - 分类 id
* `comment_count` `number` (optional) - 评论数
* `cover_url` `string` (optional) - 封面地址
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `description` `string` (optional) - 节目简介
* `dj` `object` (optional) - 节目主播
* `duration` `number` (optional) - 时长，单位毫秒
* `listener_count` `number` (optional) - 收听人数
* `main_track_id` `number` (optional) - 主音轨歌曲 id
* `name` `string` (optional) - 节目名
* `program_fee_type` `number` (optional) - 收费类型
* `radio` `object` (optional) - 所属电台
