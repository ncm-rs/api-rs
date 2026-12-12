# `SearchAlbum`

搜索结果中的专辑引用。

<!--
```TOML ncm
[fields.pic_id]
wire = "picId"

[fields.publish_time]
wire = "publishTime"

[fields.copyright_id]
wire = "copyrightId"
```
-->

* `id` `number` - 专辑 id
* `name` `string` (optional) - 专辑名
* `pic_id` `number` (optional) - 封面资源 id
* `publish_time` `number` (optional) - 发布时间，Unix 毫秒
* `size` `number` (optional) - 专辑歌曲数
* `status` `number` (optional) - 状态
* `mark` `number` (optional) - 专辑标识
* `copyright_id` `number` (optional) - 版权 id
* `artist` `SearchArtist` (optional) - 专辑歌手
