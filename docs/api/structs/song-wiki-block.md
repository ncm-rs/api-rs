# `SongWikiBlock`

百科摘要中的一个内容块。

<!--
```TOML ncm
[fields.show_type]
wire = "showType"

[fields.has_more]
wire = "hasMore"

[fields.hide_title]
wire = "hideTitle"

[fields.can_refresh]
wire = "canRefresh"

[fields.block_cursor]
wire = "blockCursor"

[fields.block_param]
wire = "blockParam"

[fields.ext_info]
wire = "extInfo"

[fields.ad_info]
wire = "adInfo"

[fields.visible_status]
wire = "visibleStatus"

[fields.ui_element]
wire = "uiElement"
```
-->

* `id` `string` (optional) - 内容块 id
* `code` `string` (optional) - 内容块类型
* `channel` `string` (optional) - 渠道
* `show_type` `string` (optional) - 展示类型
* `position` `string` (optional) - 位置
* `has_more` `boolean` (optional) - 是否还有更多
* `hide_title` `boolean` (optional) - 是否隐藏标题
* `can_refresh` `boolean` (optional) - 是否可刷新
* `alg` `string` (optional) - 推荐算法标识
* `ui_element` `object` (optional) - 展示元素
* `block_cursor` `object` (optional) - 分页游标
* `block_param` `object` (optional) - 内容块参数
* `ext_info` `object` (optional) - 扩展信息
* `ad_info` `object` (optional) - 广告信息
* `visible_status` `object` (optional) - 可见状态
