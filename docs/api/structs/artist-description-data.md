# `ArtistDescriptionData`

歌手介绍响应载荷。

<!--
```TOML ncm
[fields.brief_desc]
wire = "briefDesc"

[fields.topic_data]
wire = "topicData"
```
-->

* `brief_desc` `string` (optional) - 歌手简介
* `count` `number` (optional) - 介绍片段数
* `introduction` `ArtistDescriptionSection[]` (optional) - 介绍片段
* `topic_data` `object` (optional) - 相关专题数据
