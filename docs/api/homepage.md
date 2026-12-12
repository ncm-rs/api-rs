# homepage

## `homepage.block.page()`

<!--
```TOML ncm
summary = "首页内容"
path = "/api/homepage/block/page"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/homepage/block/page"
http.method = "GET"

[params.refresh]
wire_type = "boolean"
default = false
```
-->

* `refresh` `boolean` (optional) - 查询条件，默认 `False`。
* `cursor` `string` - 查询条件。

**Returns** `Promise<unknown>`

首页内容。

## `homepage.dragon.ball()`

<!--
```TOML ncm
summary = "首页-发现 dragon ball（需要登录或游客登录）"
path = "/api/homepage/dragon/ball/static"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/homepage/dragon/ball"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

首页-发现 dragon ball（需要登录或游客登录）。
