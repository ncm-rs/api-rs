# `PrivateContentItem`

独家放送条目。

<!--
```TOML ncm
[fields.copywriter]
wire = "copywriter"

[fields.pic_url]
wire = "picUrl"

[fields.s_pic_url]
wire = "sPicUrl"

[fields.kind]
wire = "type"
```
-->

* `id` `number` - 资源 id
* `alg` `string` (optional) - 推荐算法标识
* `copywriter` `string` (optional) - 推荐文案
* `name` `string` (optional) - 资源名
* `pic_url` `string` (optional) - 封面地址
* `s_pic_url` `string` (optional) - 小尺寸封面地址
* `time` `number` (optional) - 发布时间，Unix 毫秒
* `kind` `number` (optional) - 资源类型
* `url` `string` (optional) - 资源地址
