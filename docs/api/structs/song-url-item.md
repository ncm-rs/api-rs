# `SongUrlItem`

播放地址条目。

<!--
```TOML ncm
[fields.encode_type]
wire = "encodeType"

[fields.free_trial_info]
wire = "freeTrialInfo"
```
-->

* `id` `number` - 歌曲 id
* `url` `string` (optional) - 播放地址，可能为 `null`
* `br` `number` (optional) - 码率
* `size` `number` (optional) - 文件大小
* `fee` `number` (optional) - 收费类型
* `level` `string` (optional) - 实际返回的音质
* `encode_type` `string` (optional) - 实际编码
* `free_trial_info` `object` (optional) - 非 `null` 表示只给了试听片段
