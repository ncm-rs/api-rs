# `AlbumRelease`

新专辑条目。

<!--
```TOML ncm
[fields.blur_pic_url]
wire = "blurPicUrl"

[fields.pic_url]
wire = "picUrl"

[fields.publish_time]
wire = "publishTime"

[fields.kind]
wire = "type"
```
-->

* `id` `number` - 专辑 id
* `name` `string` (optional) - 专辑名
* `artist` `Artist` (optional) - 主要歌手
* `artists` `Artist[]` (optional) - 歌手列表
* `blur_pic_url` `string` (optional) - 模糊封面地址
* `pic_url` `string` (optional) - 封面地址
* `publish_time` `number` (optional) - 发布时间，Unix 毫秒
* `size` `number` (optional) - 歌曲数量
* `kind` `object` (optional) - 专辑类型
