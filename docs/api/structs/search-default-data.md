# `SearchDefaultData`

搜索框默认关键词。

<!--
```TOML ncm
[fields.show_keyword]
wire = "showKeyword"

[fields.real_keyword]
wire = "realkeyword"

[fields.search_type]
wire = "searchType"

[fields.biz_query_info]
wire = "bizQueryInfo"

[fields.image_url]
wire = "imageUrl"

[fields.log_info]
wire = "logInfo"

[fields.style_keyword]
wire = "styleKeyword"

[fields.trp_id]
wire = "trp_id"

[fields.trp_type]
wire = "trp_type"
```
-->

* `show_keyword` `string` (optional) - 展示给用户的默认关键词
* `real_keyword` `string` (optional) - 实际搜索的关键词
* `search_type` `number` (optional) - 搜索类型
* `action` `number` (optional) - 点击行为
* `gap` `number` (optional) - 间隔
* `alg` `string` (optional) - 推荐算法标识
* `biz_query_info` `string` (optional) - 业务查询信息
* `image_url` `string` (optional) - 配图地址
* `log_info` `object` (optional) - 日志信息
* `source` `object` (optional) - 来源信息
* `style_keyword` `SearchStyleKeyword` (optional) - 关键词样式
* `trp_id` `object` (optional) - 推荐位 id
* `trp_type` `object` (optional) - 推荐位类型
