# `ArtistProfileData`

歌手详情响应载荷。

<!--
```TOML ncm
[fields.video_count]
wire = "videoCount"

[fields.prefer_show]
wire = "preferShow"

[fields.show_pri_msg]
wire = "showPriMsg"
```
-->

* `artist` `ArtistProfile` (optional) - 歌手资料
* `blacklist` `boolean` (optional) - 是否在黑名单中
* `identify` `object` (optional) - 身份认证信息
* `prefer_show` `number` (optional) - 展示偏好
* `show_pri_msg` `boolean` (optional) - 是否展示私信入口
* `video_count` `number` (optional) - 视频数
