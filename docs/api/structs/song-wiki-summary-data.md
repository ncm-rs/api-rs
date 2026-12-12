# `SongWikiSummaryData`

歌曲百科摘要。

<!--
```TOML ncm
[fields.has_more]
wire = "hasMore"

[fields.page_code_context]
wire = "pageCodeContext"

[fields.page_config]
wire = "pageConfig"
```
-->

* `blocks` `SongWikiBlock[]` (optional) - 本页内容块
* `cursor` `string` (optional) - 下一页游标
* `has_more` `boolean` (optional) - 是否还有下一页
* `page_code_context` `object` (optional) - 页面上下文
* `page_config` `object` (optional) - 页面配置
