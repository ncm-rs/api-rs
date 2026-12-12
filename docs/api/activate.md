# activate

## `activate.init.profile()`

<!--
```TOML ncm
summary = "初始化名字"
path = "/api/activate/initProfile"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/activate/init/profile"
http.method = "POST"
idempotent = false
```
-->

* `nickname` `string` - 昵称。

**Returns** `Promise<unknown>`

初始化名字。
