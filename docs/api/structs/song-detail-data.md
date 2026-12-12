# `SongDetailData`

歌曲详情的响应载荷，`songs` 与 `privileges` 同处顶层。

命名避开同名的 `song.detail` builder，避免生成后与 `SongDetail` 类型冲突。

* `songs` `Song[]` - 歌曲详情，顺序与请求的 id 顺序一致
* `privileges` `Privilege[]` - 与 `songs` 一一对应的播放权限
