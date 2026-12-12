# `SearchGetData`

<!--
```TOML ncm
[fields.song_count]
wire = "songCount"

[fields.has_more]
wire = "hasMore"
```
-->

普通搜索的响应载荷。

* `song_count` `number` (optional) - 匹配到的歌曲总数
* `has_more` `boolean` (optional) - 是否还有下一页
* `songs` `SearchSong[]` (optional) - 歌曲结果
