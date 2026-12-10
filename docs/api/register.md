# register

## `register.anonimous()`

<!--
```TOML ncm
path = "/api/register/anonimous"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"
alias = "/register/anonimous"
```
-->

* `username` `string` - 由 `deviceId` 派生的匿名用户名。

**Returns** `Promise<unknown>`

注册匿名身份。响应体里的 `token` 就是 `MUSIC_A`，session 会自动保存它以及同批下发的 cookie。
