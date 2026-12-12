# `DjRadiosData`

电台列表响应载荷。

<!--
```TOML ncm
[fields.dj_radios]
wire = "djRadios"

[fields.has_more]
wire = "hasMore"
```
-->

* `count` `number` (optional) - 总数
* `dj_radios` `DjRadio[]` (optional) - 电台列表
* `has_more` `boolean` (optional) - 是否还有更多结果
