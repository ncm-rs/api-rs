# `LyricSearchData`

按歌词搜索的响应载荷。

<!--
```TOML ncm
[fields.more_text]
wire = "moreText"

[fields.total_count]
wire = "totalCount"

[fields.scene_transmission_info]
wire = "sceneTransmissionInfo"

[fields.search_qc_reminder]
wire = "searchQcReminder"

[fields.search_result_ext_dto]
wire = "searchResultExtDTO"
```
-->

* `more` `boolean` (optional) - 是否还有更多
* `more_text` `string` (optional) - “更多”按钮文案
* `total_count` `number` (optional) - 匹配到的歌曲总数
* `resources` `LyricSearchResource[]` (optional) - 歌词匹配结果
* `scene_transmission_info` `object` (optional) - 场景透传信息
* `search_qc_reminder` `object` (optional) - 搜索质检提醒
* `search_result_ext_dto` `object` (optional) - 搜索结果扩展
