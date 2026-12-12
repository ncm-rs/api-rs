# `SongMusicDetailData`

歌曲各音质档位的音频文件信息。

<!--
```TOML ncm
[fields.song_id]
wire = "songId"
```
-->

* `song_id` `number` (optional) - 歌曲 id
* `db` `SongQuality` (optional) - 杜比全景声文件
* `h` `SongQuality` (optional) - 高音质文件
* `hr` `SongQuality` (optional) - 高解析度文件
* `je` `SongQuality` (optional) - 沉浸环绕声文件
* `jm` `SongQuality` (optional) - 母带文件
* `l` `SongQuality` (optional) - 低音质文件
* `m` `SongQuality` (optional) - 中音质文件
* `sq` `SongQuality` (optional) - 无损文件
* `sk` `SongQuality` (optional) - 空间音频文件
* `sks` `SongQuality[]` (optional) - 空间音频文件列表
* `vi` `SongQuality` (optional) - 人声伴奏文件
* `vis` `SongQuality[]` (optional) - 人声伴奏文件列表
