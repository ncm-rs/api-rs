# `HotSearchItem`

热搜榜条目。

<!--
```TOML ncm
[fields.search_word]
wire = "searchWord"

[fields.icon_type]
wire = "iconType"

[fields.icon_url]
wire = "iconUrl"
```
-->

* `search_word` `string` (optional) - 关键词
* `score` `number` (optional) - 热度
* `content` `string` (optional) - 附加文案
* `icon_type` `number` (optional) - 图标类型
* `icon_url` `string` (optional) - 图标地址
* `source` `number` (optional) - 来源
* `url` `string` (optional) - 跳转地址
* `alg` `string` (optional) - 推荐算法标识
