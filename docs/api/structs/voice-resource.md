# `VoiceResource`

声音搜索结果条目。

<!--
```TOML ncm
[fields.resource_id]
wire = "resourceId"

[fields.resource_name]
wire = "resourceName"

[fields.resource_type]
wire = "resourceType"

[fields.action_type]
wire = "actionType"

[fields.id_in_list]
wire = "idInList"

[fields.base_info]
wire = "baseInfo"

[fields.ext_info]
wire = "extInfo"

[fields.ui_element]
wire = "uiElement"

[fields.kind]
wire = "type"
```
-->

* `resource_id` `string` (optional) - 声音 id
* `resource_name` `string` (optional) - 资源名
* `resource_type` `string` (optional) - 资源类型
* `kind` `string` (optional) - 条目类型
* `action` `string` (optional) - 点击行为
* `action_type` `string` (optional) - 行为类型
* `alg` `string` (optional) - 推荐算法标识
* `id_in_list` `string` (optional) - 列表内 id
* `base_info` `VoiceBaseInfo` (optional) - 声音详情
* `ext_info` `object` (optional) - 扩展信息
* `ui_element` `object` (optional) - 展示元素
