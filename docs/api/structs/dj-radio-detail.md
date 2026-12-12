# `DjRadioDetail`

电台详情。

<!--
```TOML ncm
[fields.category_id]
wire = "categoryId"

[fields.create_time]
wire = "createTime"

[fields.pic_url]
wire = "picUrl"

[fields.play_count]
wire = "playCount"

[fields.program_count]
wire = "programCount"

[fields.sub_count]
wire = "subCount"

[fields.subed]
wire = "subed"
```
-->

* `id` `number` - 电台 id
* `category` `string` (optional) - 分类名
* `category_id` `number` (optional) - 分类 id
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `desc` `string` (optional) - 电台简介
* `dj` `object` (optional) - 电台主播
* `name` `string` (optional) - 电台名
* `pic_url` `string` (optional) - 封面地址
* `play_count` `number` (optional) - 播放数
* `program_count` `number` (optional) - 节目数
* `sub_count` `number` (optional) - 收藏数
* `subed` `boolean` (optional) - 当前账号是否已收藏
