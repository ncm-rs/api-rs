# device

## `device.list()`

<!--
```TOML ncm
summary = "获取登录设备列表"
path = "/api/middle/user/device/list"
envelope = "eapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/device/list"
http.method = "GET"

[fixed_params]
excStatus = "9"
```
-->

**Returns** `Promise<unknown>`

查询当前登录账号的设备列表。

## `device.info.center.upload()`

<!--
```TOML ncm
summary = "更新当前设备显示名称"
path = "/api/deviceinfo/center/upload"
envelope = "eapi"
platforms = ["pc"]
auth = "authenticated"
idempotent = false
http.route = "/deviceinfo/center/upload"

[params.device_name]
wire = "deviceName"
trim_nonempty = true
```
-->

* `device_name` `string` - 调用方为当前设备指定的显示名称，对应 api-enhanced 的 `deviceName` 或其别名 `name`。

**Returns** `Promise<unknown>`

更新当前设备在登录账号设备列表中的显示名称。首尾空白按 JavaScript 的 `trim()` 规则去除。去除后为空时，请求在本地返回 `Error::Build`，FFI 对应 `FfiError.Client`。
成功响应仅含 `{"code":200}` 时，Rust 的 `into_optional_result()` 返回 `Ok(None)`，FFI 返回 JSON 文本 `null`。
