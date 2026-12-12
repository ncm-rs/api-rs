# `DjProgramToplistItem`

电台节目榜单条目。

<!--
```TOML ncm
[fields.last_rank]
wire = "lastRank"

[fields.program_fee_type]
wire = "programFeeType"
```
-->

* `program` `DjProgramData` (optional) - 节目
* `program_fee_type` `number` (optional) - 收费类型
* `last_rank` `object` (optional) - 上期排名
* `rank` `number` (optional) - 当前排名
* `score` `number` (optional) - 榜单分数
