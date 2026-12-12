# `AlbumProduct`

数字专辑商品条目。

<!--
```TOML ncm
[fields.album_id]
wire = "albumId"

[fields.album_name]
wire = "albumName"

[fields.album_type]
wire = "albumType"

[fields.artist_name]
wire = "artistName"

[fields.cover_url]
wire = "coverUrl"

[fields.new_album]
wire = "newAlbum"

[fields.product_id]
wire = "productId"

[fields.pub_time]
wire = "pubTime"

[fields.sale_num]
wire = "saleNum"

[fields.sale_type]
wire = "saleType"
```
-->

* `album_id` `number` - 专辑 id
* `album_name` `string` (optional) - 专辑名
* `album_type` `number` (optional) - 专辑类型
* `area` `number` (optional) - 地区编号
* `artist_name` `string` (optional) - 歌手名
* `cover_url` `string` (optional) - 封面地址
* `new_album` `boolean` (optional) - 是否为新专辑
* `price` `object` (optional) - 商品价格
* `product_id` `number` (optional) - 商品 id
* `pub_time` `number` (optional) - 发布时间，Unix 毫秒
* `sale_num` `number` (optional) - 销量
* `sale_type` `number` (optional) - 销售类型
* `status` `number` (optional) - 商品状态
