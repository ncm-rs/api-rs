# `SearchSong`

搜索结果中的歌曲条目。

<!--
```TOML ncm
[fields.copyright_id]
wire = "copyrightId"
```
-->

* `id` `number` - 歌曲 id
* `name` `string` (optional) - 歌曲名
* `duration` `number` (optional) - 时长，单位毫秒
* `fee` `number` (optional) - 收费类型
* `mvid` `number` (optional) - MV id，`0` 表示没有 MV
* `mark` `number` (optional) - 歌曲标识
* `status` `number` (optional) - 状态
* `rtype` `number` (optional) - 资源类型
* `copyright_id` `number` (optional) - 版权 id
* `alias` `string[]` (optional) - 别名
* `artists` `SearchArtist[]` (optional) - 歌手
* `album` `SearchAlbum` (optional) - 所属专辑
