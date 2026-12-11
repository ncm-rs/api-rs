# user

## `user.account()`

<!--
```TOML ncm
summary = "获取当前账号信息"
path = "/api/nuser/account/get"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/account"
http.method = "GET"
```
-->


获取当前登录账号信息。

## `user.level()`

<!--
```TOML ncm
summary = "获取当前账号等级"
path = "/api/user/level"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/level"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取当前登录用户的等级、登录天数、听歌次数和升到下一等级的进度。
