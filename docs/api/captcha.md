# captcha

## `captcha.sent()`

<!--
```TOML ncm
summary = "发送验证码"
path = "/api/sms/captcha/sent"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/captcha/sent"
http.method = "POST"
idempotent = false

[fixed_params]
secrete = "music_middleuser_pclogin"

[params.ctcode]
default = "86"
default_on_falsy = true

[params.phone]
wire = "cellphone"
```
-->

* `ctcode` `string` (optional) - 国家区号，默认 `86`；传入空串时使用默认值。
* `phone` `string` - 手机号。

**Returns** `Promise<unknown>`

发送验证码。

## `captcha.verify()`

<!--
```TOML ncm
summary = "校验验证码"
path = "/api/sms/captcha/verify"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/captcha/verify"
http.method = "POST"
idempotent = false

[params.ctcode]
default = "86"
default_on_falsy = true

[params.phone]
wire = "cellphone"
```
-->

* `ctcode` `string` (optional) - 国家区号，默认 `86`；传入空串时使用默认值。
* `phone` `string` - 手机号。
* `captcha` `string` - 验证码。

**Returns** `Promise<unknown>`

校验验证码。
