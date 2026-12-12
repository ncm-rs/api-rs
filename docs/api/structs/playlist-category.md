# `PlaylistCategory`

歌单分类或子分类。

<!--
```TOML ncm
[fields.resource_count]
wire = "resourceCount"

[fields.resource_type]
wire = "resourceType"

[fields.img_id]
wire = "imgId"

[fields.img_url]
wire = "imgUrl"

[fields.kind]
wire = "type"
```
-->

* `name` `string` (optional) - 分类名
* `category` `number` (optional) - 所属分类 id
* `resource_count` `number` (optional) - 资源数量
* `resource_type` `number` (optional) - 资源类型
* `kind` `number` (optional) - 标签类型
* `hot` `boolean` (optional) - 是否热门
* `activity` `boolean` (optional) - 是否活动分类
* `img_id` `number` (optional) - 图标资源 id
* `img_url` `string` (optional) - 图标地址
