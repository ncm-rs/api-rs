# search

## `search.get()`

<!--
```TOML ncm
path = "/api/search/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
alias = "/search"

[params.keyword]
wire = "s"

[params.search_type]
wire = "type"
ty = "enum:SearchType"
```
-->

* `keyword` `string` - 关键词
* `search_type` `string` - 搜索类型
* `limit` `number` (optional) - 分页大小
* `offset` `number` (optional) - 偏移

搜索单曲/专辑/歌手/歌单等。
