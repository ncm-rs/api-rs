# `VoiceBaseInfo`

声音的详情字段。

<!--
```TOML ncm
[fields.cover_url]
wire = "coverUrl"

[fields.create_time]
wire = "createTime"

[fields.comment_count]
wire = "commentCount"

[fields.liked_count]
wire = "likedCount"

[fields.listener_count]
wire = "listenerCount"

[fields.share_count]
wire = "shareCount"

[fields.subscribed_count]
wire = "subscribedCount"

[fields.program_fee_type]
wire = "programFeeType"

[fields.main_track_id]
wire = "mainTrackId"
```
-->

* `id` `number` - 声音 id
* `name` `string` (optional) - 声音名
* `cover_url` `string` (optional) - 封面地址
* `duration` `number` (optional) - 时长，单位毫秒
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `description` `string` (optional) - 简介
* `comment_count` `number` (optional) - 评论数
* `liked_count` `number` (optional) - 点赞数
* `listener_count` `number` (optional) - 收听人数
* `share_count` `number` (optional) - 分享数
* `subscribed_count` `number` (optional) - 收藏数
* `program_fee_type` `number` (optional) - 收费类型
* `main_track_id` `number` (optional) - 主轨道 id
* `dj` `object` (optional) - 主播信息
