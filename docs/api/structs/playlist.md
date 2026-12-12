# `Playlist`

歌单详情。只列出调用方常用的字段，其余字段保留在 `extra` 中。

<!--
```TOML ncm
[fields.cover_img_id]
wire = "coverImgId"

[fields.cover_img_id_str]
wire = "coverImgId_str"

[fields.cover_img_url]
wire = "coverImgUrl"

[fields.track_count]
wire = "trackCount"

[fields.play_count]
wire = "playCount"

[fields.comment_count]
wire = "commentCount"

[fields.share_count]
wire = "shareCount"

[fields.subscribed_count]
wire = "subscribedCount"

[fields.create_time]
wire = "createTime"

[fields.update_time]
wire = "updateTime"

[fields.track_update_time]
wire = "trackUpdateTime"

[fields.track_number_update_time]
wire = "trackNumberUpdateTime"

[fields.high_quality]
wire = "highQuality"

[fields.special_type]
wire = "specialType"

[fields.playlist_type]
wire = "playlistType"

[fields.track_ids]
wire = "trackIds"
```
-->

* `id` `number` - 歌单 id
* `name` `string` (optional) - 歌单名
* `cover_img_id` `number` (optional) - 封面资源 id
* `cover_img_id_str` `string` (optional) - 封面资源 id 的字符串形式
* `cover_img_url` `string` (optional) - 封面地址
* `track_count` `number` (optional) - 歌曲数量
* `play_count` `number` (optional) - 播放次数
* `comment_count` `number` (optional) - 评论数
* `share_count` `number` (optional) - 分享数
* `subscribed_count` `number` (optional) - 收藏数
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `update_time` `number` (optional) - 更新时间，Unix 毫秒
* `track_update_time` `number` (optional) - 歌曲更新时间，Unix 毫秒
* `track_number_update_time` `number` (optional) - 歌曲数量更新时间，Unix 毫秒
* `description` `string` (optional) - 歌单简介
* `tags` `string[]` (optional) - 标签
* `ordered` `boolean` (optional) - 是否按顺序播放
* `privacy` `number` (optional) - 可见性
* `high_quality` `boolean` (optional) - 是否精品歌单
* `special_type` `number` (optional) - 特殊类型
* `status` `number` (optional) - 状态
* `subscribed` `boolean` (optional) - 当前账号是否已收藏
* `playlist_type` `string` (optional) - 歌单类型
* `creator` `object` (optional) - 创建者
* `track_ids` `PlaylistTrackId[]` (optional) - 歌曲 id 列表，可能比 `tracks` 更完整
* `tracks` `Song[]` (optional) - 歌曲详情，歌单详情接口请求上限为 100000 首
