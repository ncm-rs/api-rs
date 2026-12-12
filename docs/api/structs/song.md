# `Song`

歌曲详情条目。只列出调用方常用的字段，其余字段保留在 `extra` 中。

<!--
```TOML ncm
[fields.main_title]
wire = "mainTitle"

[fields.additional_title]
wire = "additionalTitle"

[fields.publish_time]
wire = "publishTime"
```
-->

* `id` `number` - 歌曲 id
* `name` `string` (optional) - 歌曲名
* `main_title` `string` (optional) - 主标题，部分歌曲会拆分标题与副标题
* `additional_title` `string` (optional) - 副标题
* `ar` `Artist[]` (optional) - 歌手，可能有多位
* `al` `Album` (optional) - 所属专辑
* `alia` `string[]` (optional) - 歌曲别名
* `privilege` `Privilege` (optional) - 播放权限，搜索结果中可能内联
* `dt` `number` (optional) - 时长，单位毫秒
* `fee` `number` (optional) - 收费类型
* `mv` `number` (optional) - MV id，`0` 表示没有 MV
* `cd` `string` (optional) - 碟号
* `no` `number` (optional) - 曲目号
* `publish_time` `number` (optional) - 发布时间，Unix 毫秒
* `mark` `number` (optional) - 歌曲标识
* `h` `SongQuality` (optional) - 高音质文件
* `m` `SongQuality` (optional) - 中音质文件
* `l` `SongQuality` (optional) - 低音质文件
* `sq` `SongQuality` (optional) - 无损文件，未提供时为 `null`
* `hr` `SongQuality` (optional) - 高解析度文件，未提供时为 `null`
