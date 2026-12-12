# `Privilege`

歌曲的播放权限，与 `Song` 一一对应。

<!--
```TOML ncm
[fields.max_br_level]
wire = "maxBrLevel"

[fields.play_max_br]
wire = "playMaxbr"

[fields.download_max_br]
wire = "downloadMaxbr"

[fields.pl_level]
wire = "plLevel"

[fields.dl_level]
wire = "dlLevel"

[fields.fl_level]
wire = "flLevel"

[fields.charge_info_list]
wire = "chargeInfoList"

[fields.free_trial_privilege]
wire = "freeTrialPrivilege"
```
-->

* `id` `number` - 歌曲 id
* `fee` `number` (optional) - 收费类型
* `maxbr` `number` (optional) - 可用的最高码率
* `play_max_br` `number` (optional) - 播放可用的最高码率
* `download_max_br` `number` (optional) - 下载可用的最高码率
* `fl` `number` (optional) - 免费试听码率
* `st` `object` (optional) - 权限状态；可按整数读取，不可播放时为负数
* `pl` `number` (optional) - 播放码率
* `dl` `number` (optional) - 下载码率
* `sp` `number` (optional) - 权限来源
* `cp` `number` (optional) - 版权类型
* `subp` `number` (optional) - 子权限
* `flag` `number` (optional) - 权限位掩码
* `payed` `number` (optional) - 已付费状态
* `cs` `boolean` (optional) - 是否为试听片段
* `max_br_level` `string` (optional) - 可用的最高音质
* `pl_level` `string` (optional) - 播放音质
* `dl_level` `string` (optional) - 下载音质
* `fl_level` `string` (optional) - 试听音质
* `charge_info_list` `ChargeInfo[]` (optional) - 各码率的收费信息
* `free_trial_privilege` `FreeTrialPrivilege` (optional) - 试听权限
