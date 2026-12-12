# `AnonymousRegisterData`

匿名注册的响应载荷，身份令牌通过 `Set-Cookie` 写入 `MUSIC_A`。

<!--
```TOML ncm
[fields.create_time]
wire = "createTime"

[fields.user_id]
wire = "userId"

[fields.login_ext_data]
wire = "loginExtData"
```
-->

* `token` `string` (optional) - 身份令牌，通常同时写入 `MUSIC_A` Cookie
* `create_time` `number` (optional) - 创建时间，Unix 毫秒
* `user_id` `number` (optional) - 匿名用户 id
* `login_ext_data` `object` (optional) - 登录扩展数据
