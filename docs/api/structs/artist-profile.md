# `ArtistProfile`

歌手资料条目。

<!--
```TOML ncm
[fields.album_size]
wire = "albumSize"

[fields.brief_desc]
wire = "briefDesc"

[fields.music_size]
wire = "musicSize"

[fields.mv_size]
wire = "mvSize"

[fields.trans_names]
wire = "transNames"
```
-->

* `id` `number` - 歌手 id
* `name` `string` (optional) - 歌手名
* `alias` `string[]` (optional) - 歌手别名
* `album_size` `number` (optional) - 专辑数
* `avatar` `string` (optional) - 头像地址
* `brief_desc` `string` (optional) - 歌手简介
* `cover` `string` (optional) - 封面地址
* `music_size` `number` (optional) - 歌曲数
* `mv_size` `number` (optional) - MV 数
* `trans_names` `string[]` (optional) - 歌手译名
