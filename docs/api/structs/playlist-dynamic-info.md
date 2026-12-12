# `PlaylistDynamicInfo`

歌单动态信息。

<!--
```TOML ncm
[fields.booked_count]
wire = "bookedCount"

[fields.comment_count]
wire = "commentCount"

[fields.grade_status]
wire = "gradeStatus"

[fields.play_count]
wire = "playCount"

[fields.remark_name]
wire = "remarkName"

[fields.remix_video]
wire = "remixVideo"

[fields.share_count]
wire = "shareCount"
```
-->

* `booked_count` `number` (optional) - 预约数
* `comment_count` `number` (optional) - 评论数
* `followed` `boolean` (optional) - 当前账号是否关注
* `grade_status` `string` (optional) - 评分状态
* `play_count` `number` (optional) - 播放数
* `remark_name` `object` (optional) - 备注名
* `remix_video` `object` (optional) - 关联视频
* `share_count` `number` (optional) - 分享数
* `subscribed` `boolean` (optional) - 当前账号是否已收藏
