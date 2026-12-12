# `TopMvItem`

MV 榜单条目。

<!--
```TOML ncm
[fields.artist_id]
wire = "artistId"

[fields.artist_name]
wire = "artistName"

[fields.brief_desc]
wire = "briefDesc"

[fields.last_rank]
wire = "lastRank"

[fields.play_count]
wire = "playCount"
```
-->

* `id` `number` - MV id
* `artist_id` `number` (optional) - 歌手 id
* `artist_name` `string` (optional) - 歌手名
* `artists` `Artist[]` (optional) - 歌手列表
* `brief_desc` `object` (optional) - 简介
* `cover` `string` (optional) - 封面地址
* `desc` `object` (optional) - 描述
* `duration` `number` (optional) - 时长，单位毫秒
* `last_rank` `number` (optional) - 上期排名
* `mark` `number` (optional) - 资源标识
* `mv` `object` (optional) - MV 详细信息
* `name` `string` (optional) - MV 名
* `play_count` `number` (optional) - 播放数
* `score` `number` (optional) - 榜单分数
* `subed` `boolean` (optional) - 当前账号是否已收藏
