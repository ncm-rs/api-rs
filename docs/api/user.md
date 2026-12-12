# user

## `user.account()`

<!--
```TOML ncm
summary = "获取当前账号信息"
path = "/api/nuser/account/get"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/account"
http.method = "GET"
```
-->


获取当前登录账号信息。

## `user.level()`

<!--
```TOML ncm
summary = "获取当前账号等级"
path = "/api/user/level"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/level"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

获取当前登录用户的等级、登录天数、听歌次数和升到下一等级的进度。

## `user.record()`

<!--
```TOML ncm
summary = "获取用户听歌排行"
path = "/api/v1/play/record"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/user/record"
http.method = "GET"

[params.user_id]
wire = "uid"

[params.period]
wire = "type"
ty = "enum:ListeningPeriod"
wire_type = "string"
default = 0
```
-->

* `user_id` `number` - 要查询的用户 ID。
* `period` `string` (optional) - 统计范围，默认 `0`（全部时间），`1` 为最近一周。

**Returns** `Promise<unknown>`

查询用户的听歌排行。全部时间的记录位于 `allData`，最近一周的记录位于 `weekData`。

## `user.get.ids()`

<!--
```TOML ncm
summary = "根据昵称获取用户ID"
path = "/api/user/getUserIds"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/get/ids"
http.method = "GET"
```
-->

* `nicknames` `string` - 昵称列表。

**Returns** `Promise<unknown>`

根据昵称获取用户ID。

## `user.like.list()`

<!--
```TOML ncm
summary = "喜欢音乐列表"
path = "/api/song/like/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/like/list"
http.method = "GET"

[params.user_id]
wire = "uid"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

喜欢音乐列表。

## `user.setting()`

<!--
```TOML ncm
summary = "设置"
path = "/api/user/setting"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/setting"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

设置。

## `user.audio()`

<!--
```TOML ncm
summary = "用户创建的电台"
path = "/api/djradio/get/byuser"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/audio"
http.method = "GET"

[params.user_id]
wire = "userId"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

用户创建的电台。

## `user.cloud()`

<!--
```TOML ncm
summary = "用户云盘数据"
path = "/api/v1/cloud/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/cloud"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

用户云盘数据。

## `user.comment.history()`

<!--
```TOML ncm
summary = "用户评论历史"
path = "/api/comment/user/comment/history"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/comment/history"
http.method = "GET"

[fixed_params]
compose_reminder = "true"
compose_hot_comment = "true"

[params.limit]
default = 10
default_on_falsy = true

[params.time]
default = 0
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `user_id` `number` - 用户 id。
* `time` `number` (optional) - 时间，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

用户评论历史。

## `user.medal()`

<!--
```TOML ncm
summary = "用户徽章"
path = "/api/medal/user/page"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/medal"
http.method = "GET"

[params.user_id]
wire = "uid"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

用户徽章。

## `user.mutualfollow.get()`

<!--
```TOML ncm
summary = "用户是否互相关注"
path = "/api/user/mutualfollow/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/mutualfollow/get"
http.method = "GET"

[params.user_id]
wire = "friendid"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

用户是否互相关注。

## `user.playlist()`

<!--
```TOML ncm
summary = "用户歌单"
path = "/api/user/playlist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/playlist"
http.method = "GET"

[fixed_params]
includeVideo = true

[params.user_id]
wire = "uid"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `user_id` `number` - 用户 id。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

用户歌单。

## `user.replacephone()`

<!--
```TOML ncm
summary = "更换绑定手机"
path = "/api/user/replaceCellphone"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/replacephone"
http.method = "POST"
idempotent = false

[params.countrycode]
default = "86"
default_on_falsy = true
```
-->

* `phone` `string` - 手机号。
* `captcha` `string` - 验证码。
* `oldcaptcha` `string` - 查询条件。
* `countrycode` `string` (optional) - 国家区号，默认 `86`；传入空串时使用默认值。

**Returns** `Promise<unknown>`

更换绑定手机。

## `user.social.status()`

<!--
```TOML ncm
summary = "用户状态"
path = "/api/social/user/status"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/social/status"
http.method = "GET"

[params.user_id]
wire = "visitorId"
```
-->

* `user_id` `number` - 用户 id。

**Returns** `Promise<unknown>`

用户状态。

## `user.social.status.rcmd()`

<!--
```TOML ncm
summary = "用户状态 - 相同状态的用户"
path = "/api/social/user/status/rcmd"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/social/status/rcmd"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

用户状态 - 相同状态的用户。

## `user.social.status.support()`

<!--
```TOML ncm
summary = "用户状态 - 支持设置的状态"
path = "/api/social/user/status/support"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/social/status/support"
http.method = "POST"
idempotent = false
```
-->

**Returns** `Promise<unknown>`

用户状态 - 支持设置的状态。

## `user.subcount()`

<!--
```TOML ncm
summary = "用户订阅数"
path = "/api/subcount"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/user/subcount"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

用户订阅数。
