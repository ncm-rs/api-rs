# `LyricData`

歌词接口响应载荷。

<!--
```TOML ncm
[fields.brief_desc]
wire = "briefDesc"

[fields.need_desc]
wire = "needDesc"
```
-->

* `brief_desc` `string` (optional) - 歌词简介
* `klyric` `LyricTrack` (optional) - 卡拉 OK 歌词
* `lrc` `LyricTrack` (optional) - 普通歌词
* `need_desc` `boolean` (optional) - 是否需要简介
* `qfy` `boolean` (optional) - 是否有质量标记
* `romalrc` `LyricTrack` (optional) - 罗马音歌词
* `sfy` `boolean` (optional) - 是否有翻译歌词
* `sgc` `boolean` (optional) - 是否有逐字歌词
* `tlyric` `LyricTrack` (optional) - 翻译歌词
* `uncollected` `boolean` (optional) - 是否未收藏歌词
* `yrc` `LyricTrack` (optional) - 逐字歌词
