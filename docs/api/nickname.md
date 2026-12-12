# nickname

## `nickname.check()`

<!--
```TOML ncm
summary = "昵称是否重复"
path = "/api/nickname/duplicated"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/nickname/check"
http.method = "GET"
```
-->

* `nickname` `string` - 昵称。

**Returns** `Promise<unknown>`

昵称是否重复。
