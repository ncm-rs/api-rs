# `SearchVoiceData`

声音搜索的响应载荷。

<!--
```TOML ncm
[fields.has_more]
wire = "hasMore"

[fields.hl_words]
wire = "hlWords"

[fields.total_count]
wire = "totalCount"

[fields.more_text]
wire = "moreText"
```
-->

* `has_more` `boolean` (optional) - 是否还有下一页
* `hl_words` `string[]` (optional) - 高亮词
* `total_count` `number` (optional) - 匹配到的声音总数
* `more_text` `string` (optional) - “更多”按钮文案
* `demote` `boolean` (optional) - 是否降级
* `resources` `VoiceResource[]` (optional) - 声音结果
