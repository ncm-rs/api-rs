# `PersonalizedPlaylistData`

推荐歌单响应载荷。

<!--
```TOML ncm
[fields.has_taste]
wire = "hasTaste"
```
-->

* `category` `number` (optional) - 推荐分类
* `has_taste` `boolean` (optional) - 是否已有推荐偏好
* `result` `PersonalizedPlaylistItem[]` (optional) - 推荐歌单
