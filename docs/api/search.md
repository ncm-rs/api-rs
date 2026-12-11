# search

## `search.get()`

<!--
```TOML ncm
path = "/api/search/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search"

[params.keyword]
wire = "s"

[params.search_type]
wire = "type"
ty = "enum:SearchType"
wire_type = "integer"

[params.limit]
wire_type = "integer"
default = 30

[params.offset]
wire_type = "integer"
default = 0
```
-->

* `keyword` `string` - 关键词
* `search_type` `string` - 搜索类型
* `limit` `number` (optional) - 每页结果数，默认 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

搜索单曲/专辑/歌手/歌单等。
