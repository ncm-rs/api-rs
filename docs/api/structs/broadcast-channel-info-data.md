# `BroadcastChannelInfoData`

广播电台当前节目响应载荷。

<!--
```TOML ncm
[fields.channel_cover_url]
wire = "channelCoverUrl"

[fields.channel_name]
wire = "channelName"

[fields.current_time]
wire = "currentTime"

[fields.end_time]
wire = "endTime"

[fields.play_url]
wire = "playUrl"

[fields.program_id]
wire = "programId"

[fields.program_name]
wire = "programName"

[fields.region_name]
wire = "regionName"

[fields.start_time]
wire = "startTime"

[fields.third_channel_id]
wire = "thirdChannelId"

[fields.third_program_id]
wire = "thirdProgramId"
```
-->

* `id` `number` - 电台 id
* `broadcaster` `object` (optional) - 播音员
* `channel_cover_url` `string` (optional) - 电台封面地址
* `channel_name` `string` (optional) - 电台名
* `current_time` `number` (optional) - 当前时间，Unix 毫秒
* `duration` `number` (optional) - 节目时长
* `end_time` `number` (optional) - 节目结束时间，Unix 毫秒
* `play_url` `string` (optional) - 播放地址
* `program_id` `number` (optional) - 节目 id
* `program_name` `string` (optional) - 节目名
* `region_name` `string` (optional) - 所属地区
* `start_time` `number` (optional) - 节目开始时间，Unix 毫秒
* `third_channel_id` `string` (optional) - 第三方电台 id
* `third_program_id` `number` (optional) - 第三方节目 id
