# cellphone

## `cellphone.existence.check()`

<!--
```TOML ncm
summary = "检测手机号码是否已注册"
path = "/api/cellphone/existence/check"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/cellphone/existence/check"
http.method = "GET"

[params.phone]
wire = "cellphone"
```
-->

* `phone` `string` - 手机号。
* `countrycode` `string` - 国家区号。

**Returns** `Promise<unknown>`

检测手机号码是否已注册。
