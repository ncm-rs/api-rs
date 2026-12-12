# `SearchArtist`

搜索结果中的歌手引用。

<!--
```TOML ncm
[fields.album_size]
wire = "albumSize"

[fields.music_size]
wire = "musicSize"

[fields.pic_id]
wire = "picId"

[fields.pic_url]
wire = "picUrl"

[fields.img1v1_url]
wire = "img1v1Url"
```
-->

* `id` `number` - 歌手 id
* `name` `string` (optional) - 歌手名
* `alias` `string[]` (optional) - 别名
* `album_size` `number` (optional) - 专辑数
* `music_size` `number` (optional) - 歌曲数
* `pic_id` `number` (optional) - 头像资源 id
* `pic_url` `string` (optional) - 头像地址
* `img1v1` `number` (optional) - 旧版头像资源 id
* `img1v1_url` `string` (optional) - 旧版头像地址
