# `ChargeInfo`

某一码率的收费信息。

<!--
```TOML ncm
[fields.charge_type]
wire = "chargeType"

[fields.charge_url]
wire = "chargeUrl"

[fields.charge_message]
wire = "chargeMessage"
```
-->

* `rate` `number` (optional) - 码率
* `charge_type` `number` (optional) - 收费类型
* `charge_url` `string` (optional) - 付费地址
* `charge_message` `string` (optional) - 付费提示
