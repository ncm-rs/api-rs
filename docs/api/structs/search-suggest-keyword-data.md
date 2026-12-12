# `SearchSuggestKeywordData`

桌面端和移动端搜索建议的响应载荷。

<!--
```TOML ncm
[fields.rec_title]
wire = "recTitle"
```
-->

* `demote` `boolean` (optional) - 是否降级
* `rec_title` `string` (optional) - 推荐区标题
* `suggests` `SearchSuggestKeyword[]` (optional) - 联想词
