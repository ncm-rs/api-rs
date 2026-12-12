# dj

## `dj.banner()`

<!--
```TOML ncm
summary = "电台 Banner"
path = "/api/djradio/banner/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/banner"
http.method = "GET"

[response]
model = "DjBannerItem"
list = true
```
-->

**Returns** `Promise<DjBannerItem[]>`

电台 Banner。

<details>
<summary>Example: 电台首页横幅</summary>

```json
{
  "code": 200,
  "data": [
    {
      "exclusive": false,
      "pic": "http://p1.music.126.net/VmRAklf-aJ9f3t06xy0MRA==/109951174398878423.jpg",
      "targetId": 0,
      "targetType": 60004,
      "typeTitle": "独家企划",
      "url": "https://y.music.163.com/g/yida/c7f97c9ed46a43d4b974f37f85ff3d54"
    }
  ]
}
```
</details>

## `dj.category.excludehot()`

<!--
```TOML ncm
summary = "电台非热门类型"
path = "/api/djradio/category/excludehot"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/category/excludehot"
http.method = "GET"

[response]
model = "DjCategory"
list = true
```
-->

**Returns** `Promise<DjCategory[]>`

电台非热门类型。

<details>
<summary>Example: 非热门电台分类</summary>

```json
{
  "code": 200,
  "data": [
    {
      "id": 11,
      "name": "知识"
    }
  ]
}
```
</details>

## `dj.category.recommend()`

<!--
```TOML ncm
summary = "电台推荐类型"
path = "/api/djradio/home/category/recommend"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/category/recommend"
http.method = "GET"

[response]
model = "DjCategoryRecommendation"
list = true
```
-->

**Returns** `Promise<DjCategoryRecommendation[]>`

电台推荐类型。

<details>
<summary>Example: 分类推荐电台</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": [
    {
      "categoryId": 3,
      "categoryName": "情感",
      "radios": [
        {
          "id": 526564706,
          "lastProgramName": "想和你把生活过成一首诗",
          "name": "伴听FM",
          "picUrl": "https://p4.music.126.net/sSpZjsg1OB6xpWHTeuKD0g==/109951163111710046.jpg",
          "playCount": 6561315,
          "programCount": 18,
          "subCount": 0,
          "subed": false
        }
      ]
    }
  ]
}
```
</details>

## `dj.catelist()`

<!--
```TOML ncm
summary = "电台分类列表"
path = "/api/djradio/category/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/catelist"
http.method = "GET"

[response]
model = "DjCategoryListData"
payload = "top"
```
-->

**Returns** `Promise<DjCategoryListData>`

电台分类列表。

<details>
<summary>Example: 电台分类列表</summary>

```json
{
  "code": 200,
  "categories": [
    {
      "id": 3,
      "name": "情感"
    }
  ]
}
```
</details>

## `dj.detail()`

<!--
```TOML ncm
summary = "电台详情"
path = "/api/djradio/v2/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/detail"
http.method = "GET"

[params.radio_id]
wire = "id"

[response]
model = "DjRadioDetail"
```
-->

* `radio_id` `number` - 电台 id。

**Returns** `Promise<DjRadioDetail>`

电台详情。

<details>
<summary>Example: 电台详情</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "id": 526564706,
    "category": "情感",
    "categoryId": 3,
    "createTime": 1516266092446,
    "desc": "陪伴是最长情的告白\n嗨，这里有一份属于你的告白信\n请让我慢慢说给你听\n\n这里是你的伴听FM\n这里是你心事的归属地",
    "name": "伴听FM",
    "picUrl": "https://p4.music.126.net/sSpZjsg1OB6xpWHTeuKD0g==/109951163111710046.jpg",
    "playCount": 0,
    "programCount": 18,
    "subCount": 15196,
    "subed": false
  }
}
```
</details>

## `dj.difm.all.style.channel()`

<!--
```TOML ncm
summary = "DIFM电台 - 分类"
path = "/api/dj/difm/all/style/channel/v2"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/difm/all/style/channel"
http.method = "GET"

[params.sources]
default = "[0]"
default_on_falsy = true
```
-->

* `sources` `string` (optional) - 查询条件，默认 `[0]`；传入空串时使用默认值。

**Returns** `Promise<unknown>`

DIFM电台 - 分类。

## `dj.difm.playing.tracks.list()`

<!--
```TOML ncm
summary = "DIFM电台 - 播放列表"
path = "/api/dj/difm/playing/tracks/list"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/difm/playing/tracks/list"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 5
default_on_falsy = true

[params.source]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.channel_id]
wire = "channelId"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `5`；传入数值 `0` 时使用默认值。
* `source` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。
* `channel_id` `number` - 查询条件。

**Returns** `Promise<unknown>`

DIFM电台 - 播放列表。

## `dj.hot()`

<!--
```TOML ncm
summary = "热门电台"
path = "/api/djradio/hot/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/hot"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "DjRadiosData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjRadiosData>`

热门电台。

<details>
<summary>Example: 热门电台</summary>

```json
{
  "code": 200,
  "djRadios": [
    {
      "id": 792544462,
      "category": "创作翻唱",
      "categoryId": 2001,
      "name": "四只烤翅",
      "picUrl": "https://p4.music.126.net/Dk8SWIUBmiiutKNK3rXRYw==/109951163773467863.jpg",
      "playCount": 187591456,
      "programCount": 33,
      "subCount": 243282
    }
  ],
  "hasMore": true
}
```
</details>

## `dj.paygift()`

<!--
```TOML ncm
summary = "付费电台"
path = "/api/djradio/home/paygift/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/paygift"
http.method = "GET"

[fixed_params]
_nmclfl = 1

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

付费电台。

## `dj.personalize.recommend()`

<!--
```TOML ncm
summary = "电台个性推荐"
path = "/api/djradio/personalize/rcmd"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/personalize/recommend"
http.method = "GET"
```
-->

* `limit` `number` - 返回数量。

**Returns** `Promise<unknown>`

电台个性推荐。

## `dj.program()`

<!--
```TOML ncm
summary = "电台节目列表"
path = "/api/dj/program/byradio"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/program"
http.method = "GET"

[params.radio_id]
wire = "radioId"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.asc]
wire_type = "boolean"
default = false

[response]
model = "DjProgramListData"
payload = "top"
```
-->

* `radio_id` `number` - 电台 id。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `asc` `boolean` (optional) - 查询条件，默认 `False`。

**Returns** `Promise<DjProgramListData>`

电台节目列表。

<details>
<summary>Example: 电台节目列表</summary>

```json
{
  "code": 200,
  "count": 18,
  "more": true,
  "programs": [
    {
      "id": 1369891963,
      "categoryId": 3,
      "commentCount": 58,
      "coverUrl": "https://p3.music.126.net/DKoXZdW513wBQa-LykgEJA==/109951163377022890.jpg",
      "createTime": 1534348800000,
      "description": "关乎初恋的情愫\n无论岁月添加了多少新篇章，\n都无法抹去最一开始的痕迹。\n年少的我们，\n更喜欢把青春期这些按捺不住的靠近，\n叫做命运的相遇。\n说不清楚是谁先开始的，\n就那样发生了，\n恰当的时机，恰当的感觉，\n走走停停，向着对方进进退退",
      "duration": 401656,
      "listenerCount": 2233234,
      "mainTrackId": 862995804,
      "name": "想和你把生活过成一首诗",
      "programFeeType": 0
    }
  ]
}
```
</details>

## `dj.program.detail()`

<!--
```TOML ncm
summary = "电台节目详情"
path = "/api/dj/program/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/program/detail"
http.method = "GET"

[params.radio_id]
wire = "id"
```
-->

* `radio_id` `number` - 电台 id。

**Returns** `Promise<unknown>`

电台节目详情。

## `dj.program.toplist()`

<!--
```TOML ncm
summary = "电台节目榜"
path = "/api/program/toplist/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/program/toplist"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "DjProgramToplistData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjProgramToplistData>`

电台节目榜。

<details>
<summary>Example: 电台节目榜单</summary>

```json
{
  "code": 200,
  "toplist": [
    {
      "program": {
        "id": 3729402705,
        "categoryId": 2001,
        "commentCount": 177,
        "coverUrl": "https://p3.music.126.net/m-mYThIBmpQf1s9xQQqxtg==/109951174019045879.jpg",
        "createTime": 1790606900715,
        "duration": 266928,
        "listenerCount": 1161299,
        "mainTrackId": 3441984184,
        "name": "曹楊 - 如诗一般的形容妳",
        "programFeeType": 0
      },
      "programFeeType": 0,
      "lastRank": 7,
      "rank": 4,
      "score": 44714
    }
  ],
  "updateTime": 1797040803881
}
```
</details>

## `dj.program.toplist.hours()`

<!--
```TOML ncm
summary = "电台24小时节目榜"
path = "/api/djprogram/toplist/hours"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/program/toplist/hours"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[response]
model = "DjProgramToplistPage"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjProgramToplistPage>`

电台24小时节目榜。

<details>
<summary>Example: 电台节目小时榜</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "list": [
      {
        "program": {
          "id": 3735898204,
          "categoryId": 10002,
          "commentCount": 14,
          "coverUrl": "https://p4.music.126.net/QyVrdCq5TCupOScnjVcybg==/109951174438501151.jpg",
          "createTime": 1796921432693,
          "description": "仙游的防",
          "duration": 4670824,
          "listenerCount": 110181,
          "mainTrackId": 3471919140,
          "name": "仙游的防",
          "programFeeType": 0
        },
        "programFeeType": 0,
        "lastRank": -1,
        "rank": 1,
        "score": 588442
      }
    ],
    "total": 1,
    "updateTime": 1797103798180
  }
}
```
</details>

## `dj.radio.hot()`

<!--
```TOML ncm
summary = "类别热门电台"
path = "/api/djradio/hot"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/radio/hot"
http.method = "GET"

[params.cate_id]
wire = "cateId"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "DjRadiosData"
payload = "top"
```
-->

* `cate_id` `number` - 查询条件。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjRadiosData>`

类别热门电台。

<details>
<summary>Example: 热门电台分类列表</summary>

```json
{
  "code": 200,
  "count": 1000,
  "djRadios": [
    {
      "id": 988389326,
      "category": "音乐播客",
      "categoryId": 2,
      "lastProgramName": "艾怡良代表作《寂寞无害》&《给朱利安》，经典回顾(下)",
      "name": "【音乐故事】我的私房歌单",
      "picUrl": "https://p4.music.126.net/TFBuMuy_5UIW_cZoNKl2ew==/109951168632494735.jpg",
      "playCount": 0,
      "programCount": 789,
      "subCount": 64924
    }
  ],
  "hasMore": true
}
```
</details>

## `dj.recommend()`

<!--
```TOML ncm
summary = "电台推荐"
path = "/api/djradio/recommend/v1"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/recommend"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

电台推荐。

## `dj.recommend.type()`

<!--
```TOML ncm
summary = "精选电台分类"
path = "/api/djradio/recommend"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/recommend/type"
http.method = "GET"

[params.type]
wire = "cateId"

[response]
model = "DjRadiosData"
payload = "top"
```
-->

* `type` `string` - 类型。

**Returns** `Promise<DjRadiosData>`

精选电台分类。

<details>
<summary>Example: 指定类型推荐电台</summary>

```json
{
  "code": 200,
  "djRadios": [
    {
      "id": 1500257989,
      "category": "音乐播客",
      "categoryId": 2,
      "lastProgramName": "EP.18 | 再见，666——店关了，所以我决定把所有谱子开源",
      "name": "音乐之魔",
      "picUrl": "https://p3.music.126.net/SJG8SwLmizB7xj07rVs2LQ==/109951174144675175.jpg",
      "playCount": 0,
      "programCount": 18,
      "subCount": 15
    }
  ],
  "hasMore": true
}
```
</details>

## `dj.sublist()`

<!--
```TOML ncm
summary = "已订阅电台列表"
path = "/api/djradio/get/subed"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/sublist"
http.method = "GET"

[fixed_params]
total = true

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

已订阅电台列表。

## `dj.subscriber()`

<!--
```TOML ncm
summary = "电台订阅者列表"
path = "/api/djradio/subscriber"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/subscriber"
http.method = "GET"

[fixed_params]
total = "true"

[params.time]
default = "-1"
default_on_falsy = true

[params.radio_id]
wire = "id"

[params.limit]
default = "20"
default_on_falsy = true
```
-->

* `time` `string` (optional) - 时间，默认 `-1`；传入空串时使用默认值。
* `radio_id` `number` - 电台 id。
* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

电台订阅者列表。

## `dj.today.perfered()`

<!--
```TOML ncm
summary = "电台今日优选"
path = "/api/djradio/home/today/perfered"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/today/perfered"
http.method = "GET"

[params.page]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `page` `number` (optional) - 页码，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

电台今日优选。

## `dj.toplist.hours()`

<!--
```TOML ncm
summary = "电台24小时主播榜"
path = "/api/dj/toplist/hours"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/toplist/hours"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[response]
model = "DjHostToplistData"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjHostToplistData>`

电台24小时主播榜。

<details>
<summary>Example: 电台主播小时榜</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "list": [
      {
        "id": 287921940,
        "avatarUrl": "https://p4.music.126.net/vWnSwzZM_jXU_UW__dhL7g==/109951169745927601.jpg",
        "lastRank": 2,
        "liveId": 0,
        "liveStatus": -1,
        "liveType": 0,
        "mainAuthDesc": "",
        "nickName": "开心锤锤",
        "rank": 1,
        "roomNo": 0,
        "score": 4703017,
        "userFollowedCount": 80507,
        "userType": 4
      }
    ],
    "total": 1,
    "updateTime": 1797103798386
  }
}
```
</details>

## `dj.toplist.newcomer()`

<!--
```TOML ncm
summary = "电台新人榜"
path = "/api/dj/toplist/newcomer"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/toplist/newcomer"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "DjHostToplistData"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjHostToplistData>`

电台新人榜。

<details>
<summary>Example: 电台主播新人榜</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "list": [
      {
        "id": 3407402792,
        "avatarUrl": "https://p4.music.126.net/YWxIgoDZoV_oBoYgIbcqLw==/109951174095751854.jpg",
        "lastRank": 10,
        "liveId": 0,
        "liveStatus": -1,
        "liveType": 0,
        "mainAuthDesc": "",
        "nickName": "pipaperly",
        "rank": 1,
        "roomNo": 0,
        "score": 420207,
        "userFollowedCount": 3,
        "userType": 0
      }
    ],
    "total": 1,
    "updateTime": 1797103798440
  }
}
```
</details>

## `dj.toplist.pay()`

<!--
```TOML ncm
summary = "付费精品"
path = "/api/djradio/toplist/pay"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/toplist/pay"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[response]
model = "DjPayToplistData"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjPayToplistData>`

付费精品。

<details>
<summary>Example: 付费电台榜单</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "list": [
      {
        "id": 988499285,
        "creatorName": "奇喵君故事",
        "lastRank": 1,
        "name": "猫小九历险记 | 大型奇幻冒险剧",
        "picUrl": "https://p3.music.126.net/2KSJp7HiDk6QxlK6SNlSQw==/109951173848182608.jpg",
        "rank": 1,
        "score": 78253947
      }
    ],
    "total": 1,
    "updateTime": 1797103798495
  }
}
```
</details>

## `dj.toplist.popular()`

<!--
```TOML ncm
summary = "电台最热主播榜"
path = "/api/dj/toplist/popular"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/dj/toplist/popular"
http.method = "GET"

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[response]
model = "DjHostToplistData"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `100`；传入数值 `0` 时使用默认值。

**Returns** `Promise<DjHostToplistData>`

电台最热主播榜。

<details>
<summary>Example: 电台主播人气榜</summary>

```json
{
  "code": 200,
  "msg": null,
  "data": {
    "list": [
      {
        "id": 287921940,
        "avatarUrl": "https://p4.music.126.net/vWnSwzZM_jXU_UW__dhL7g==/109951169745927601.jpg",
        "lastRank": 1,
        "liveId": 0,
        "liveStatus": -1,
        "liveType": 0,
        "mainAuthDesc": "",
        "nickName": "开心锤锤",
        "rank": 1,
        "roomNo": 0,
        "score": 3152420,
        "userFollowedCount": 80507,
        "userType": 4
      }
    ],
    "total": 1,
    "updateTime": 1797103798567
  }
}
```
</details>
