# `DjHostToplistItem`

电台主播榜单条目。

<!--
```TOML ncm
[fields.avatar_url]
wire = "avatarUrl"

[fields.last_rank]
wire = "lastRank"

[fields.live_id]
wire = "liveId"

[fields.live_status]
wire = "liveStatus"

[fields.live_type]
wire = "liveType"

[fields.main_auth_desc]
wire = "mainAuthDesc"

[fields.nick_name]
wire = "nickName"

[fields.room_no]
wire = "roomNo"

[fields.user_followed_count]
wire = "userFollowedCount"

[fields.user_type]
wire = "userType"
```
-->

* `id` `number` - 用户 id
* `avatar_url` `string` (optional) - 头像地址
* `last_rank` `object` (optional) - 上期排名
* `live_id` `number` (optional) - 直播间 id
* `live_status` `object` (optional) - 直播状态
* `live_type` `object` (optional) - 直播类型
* `main_auth_desc` `string` (optional) - 身份说明
* `nick_name` `string` (optional) - 昵称
* `rank` `number` (optional) - 当前排名
* `room_no` `number` (optional) - 房间号
* `score` `number` (optional) - 榜单分数
* `user_followed_count` `number` (optional) - 关注数
* `user_type` `number` (optional) - 用户类型
