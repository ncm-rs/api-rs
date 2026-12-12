# login

## `login()`

<!--
```TOML ncm
summary = "邮箱登录"
path = "/api/w/login"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
idempotent = false
http.route = "/login"
http.method = "POST"

[fixed_params]
type = "0"
https = "true"
rememberLogin = "true"

[params.email]
wire = "username"

[params.password]
```
-->

* `email` `string` - 邮箱地址。
* `password` `string` - 密码的 MD5 十六进制摘要，可用 `ncm_crypto::md5_password` 计算。

**Returns** `Promise<unknown>`

使用邮箱和密码登录。响应中的登录 Cookie 会由 Session 自动保存。

## `login.cellphone()`

<!--
```TOML ncm
summary = "手机号登录"
path = "/api/w/login/cellphone"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
idempotent = false
http.route = "/login/cellphone"
http.method = "POST"

[fixed_params]
type = "1"
https = "true"
remember = "true"

[params.countrycode]
default = "86"
default_on_falsy = true

[params.password]

[params.captcha]

[params.secure_captcha]
wire = "secureCaptcha"
default = ""
```
-->

* `phone` `string` - 手机号。
* `countrycode` `string` (optional) - 国家区号，默认 `86`；传入空串时使用默认值。
* `password` `string` - 密码的 MD5 十六进制摘要；使用短信验证码时传入与 `captcha` 相同的值。
* `captcha` `string` (optional) - 短信验证码；验证码登录时同时将该值传给 `password`。
* `secure_captcha` `string` (optional) - 易盾安全验证令牌，默认空串。

**Returns** `Promise<unknown>`

使用手机号和密码或短信验证码登录。`ncm_flows::login::cellphone_password` 与 `ncm_flows::login::cellphone_captcha` 会处理密码摘要或验证码字段。响应中的登录 Cookie 会由 Session 自动保存。

## `login.qr.key()`

<!--
```TOML ncm
summary = "生成二维码登录 key"
path = "/api/login/qrcode/unikey"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/login/qr/key"
http.method = "POST"

[fixed_params]
type = 3
```
-->

**Returns** `Promise<unknown>`

获取二维码登录 key。可将响应中的 `unikey` 交给 `ncm_flows::login::qr_url`，生成二维码内容 `https://music.163.com/login?codekey=<unikey>`。

## `login.qr.check()`

<!--
```TOML ncm
summary = "检查二维码登录状态"
path = "/api/login/qrcode/client/login"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
idempotent = false
http.route = "/login/qr/check"
http.method = "POST"

[fixed_params]
type = 3
```
-->

* `key` `string` - `login.qr.key()` 返回的 key。

**Returns** `Promise<unknown>`

轮询二维码状态。业务码 `801` 表示等待扫码，`802` 表示已扫码待确认，`803` 表示登录成功；成功响应的 Cookie 会由 Session 自动保存。

## `login.refresh()`

<!--
```TOML ncm
summary = "刷新登录"
path = "/api/login/token/refresh"
envelope = "eapi"
platforms = ["pc"]
auth = "authenticated"
idempotent = false
http.route = "/login/refresh"
http.method = "POST"
```
-->

**Returns** `Promise<unknown>`

使用当前 Session 中的登录凭证刷新登录状态。服务端返回的新 Cookie 会由 Session 自动保存。

## `login.status()`

<!--
```TOML ncm
summary = "查询登录状态"
path = "/api/w/nuser/account/get"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/login/status"
http.method = "POST"
```
-->

**Returns** `Promise<unknown>`

获取当前 Session 对应的账号信息。
