# `DjRadio`

电台条目。

<!--
```TOML ncm
[fields.category_id]
wire = "categoryId"

[fields.last_program_name]
wire = "lastProgramName"

[fields.pic_url]
wire = "picUrl"

[fields.play_count]
wire = "playCount"

[fields.program_count]
wire = "programCount"

[fields.sub_count]
wire = "subCount"
```
-->

* `id` `number` - 电台 id
* `category` `string` (optional) - 分类名
* `category_id` `number` (optional) - 分类 id
* `dj` `object` (optional) - 电台主播
* `last_program_name` `string` (optional) - 最新节目名
* `name` `string` (optional) - 电台名
* `pic_url` `string` (optional) - 封面地址
* `play_count` `number` (optional) - 播放数
* `program_count` `number` (optional) - 节目数
* `sub_count` `number` (optional) - 收藏数
* `subed` `boolean` (optional) - 当前账号是否已收藏
