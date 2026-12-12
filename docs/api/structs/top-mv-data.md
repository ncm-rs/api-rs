# `TopMvData`

MV 榜单响应载荷。

<!--
```TOML ncm
[fields.has_more]
wire = "hasMore"

[fields.update_time]
wire = "updateTime"
```
-->

* `data` `TopMvItem[]` (optional) - MV 列表
* `has_more` `boolean` (optional) - 是否还有更多结果
* `update_time` `number` (optional) - 更新时间，Unix 毫秒
