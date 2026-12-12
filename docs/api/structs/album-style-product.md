# `AlbumStyleProduct`

语种风格馆中的数字专辑条目。

<!--
```TOML ncm
[fields.album_id]
wire = "albumId"

[fields.album_name]
wire = "albumName"

[fields.artist_name]
wire = "artistName"

[fields.artist_names]
wire = "artistNames"

[fields.cover_url]
wire = "coverUrl"

[fields.sale_display_type]
wire = "saleDisplayType"

[fields.kind]
wire = "type"
```
-->

* `album_id` `number` - 专辑 id
* `album_name` `string` (optional) - 专辑名
* `artist_name` `string` (optional) - 歌手名
* `artist_names` `string[]` (optional) - 歌手名列表
* `bought` `boolean` (optional) - 当前账号是否已购买
* `cover_url` `string` (optional) - 封面地址
* `price` `object` (optional) - 商品价格
* `sale_display_type` `number` (optional) - 销售展示类型
* `sales` `number` (optional) - 销量
* `kind` `number` (optional) - 专辑类型
