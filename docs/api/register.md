# register

## `register.anonimous()`

<!--
```TOML ncm
summary = "注册匿名身份"
path = "/api/register/anonimous"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"
idempotent = false
http.route = "/register/anonimous"
```
-->

* `username` `string` - 由当前会话的 `deviceId` 派生的匿名用户名，可调用 `ncm_crypto::anonymous_username` 计算。

**Returns** `Promise<unknown>`

发送匿名注册请求。响应体的 `token` 对应 `MUSIC_A`。需要自动派生用户名并保存身份时，使用 `ncm_flows::identity::register_anonymous`。新会话会先完成 xeapi 握手，再发送注册请求。
