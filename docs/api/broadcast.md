# broadcast

## `broadcast.category.region.get()`

<!--
```TOML ncm
summary = "广播电台 - 分类/地区信息"
path = "/api/voice/broadcast/category/region/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/broadcast/category/region/get"
http.method = "GET"

[response]
model = "BroadcastCategoryRegionData"
```
-->

**Returns** `Promise<BroadcastCategoryRegionData>`

广播电台 - 分类/地区信息。

<details>
<summary>Example: 广播分类与地区列表</summary>

```json
{
  "code": 200,
  "message": "",
  "data": {
    "categoryList": [
      {
        "id": 1,
        "name": "音乐台"
      }
    ],
    "regionList": [
      {
        "id": 217,
        "name": "广东"
      }
    ]
  }
}
```
</details>

## `broadcast.channel.currentinfo()`

<!--
```TOML ncm
summary = "广播电台 - 电台信息"
path = "/api/voice/broadcast/channel/currentinfo"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/broadcast/channel/currentinfo"
http.method = "GET"

[params.id]
wire = "channelId"

[response]
model = "BroadcastChannelInfoData"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<BroadcastChannelInfoData>`

广播电台 - 电台信息。

<details>
<summary>Example: 广播电台当前节目</summary>

```json
{
  "code": 200,
  "message": "",
  "data": {
    "id": 919,
    "broadcaster": null,
    "channelCoverUrl": "http://p4.music.126.net/2MCgVQXGxoQ-4ROBoahg4A==/109951165549815281.jpg",
    "channelName": "FM898汽车音乐广播",
    "currentTime": 1797103800160,
    "duration": 0,
    "endTime": 0,
    "playUrl": "https://ls-open.qingting.fm/live/5022382/24k.m3u8?deviceid=00000000-0000-0000-0000-000000000000",
    "programId": 0,
    "programName": null,
    "regionName": "山东",
    "startTime": 0,
    "thirdChannelId": "5022382",
    "thirdProgramId": null
  }
}
```
</details>

## `broadcast.channel.list()`

<!--
```TOML ncm
summary = "广播电台 - 全部电台"
path = "/api/voice/broadcast/channel/list"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/broadcast/channel/list"
http.method = "GET"

[params.category_id]
wire = "categoryId"
wire_type = "json"
default = "0"
default_on_falsy = true

[params.region_id]
wire = "regionId"
wire_type = "json"
default = "0"
default_on_falsy = true

[params.limit]
wire_type = "json"
default = "20"
default_on_falsy = true

[params.last_id]
wire = "lastId"
wire_type = "json"
default = "0"
default_on_falsy = true

[params.score]
default = "-1"
default_on_falsy = true

[response]
model = "BroadcastChannelListData"
```
-->

* `category_id` `json` (optional) - 查询条件，默认 `0`；传入 `0`、`false`、`null` 或空串时使用默认值。
* `region_id` `json` (optional) - 查询条件，默认 `0`；传入 `0`、`false`、`null` 或空串时使用默认值。
* `limit` `json` (optional) - 返回数量，默认 `20`；传入 `0`、`false`、`null` 或空串时使用默认值。
* `last_id` `json` (optional) - 查询条件，默认 `0`；传入 `0`、`false`、`null` 或空串时使用默认值。
* `score` `string` (optional) - 查询条件，默认 `-1`；传入空串时使用默认值。

**Returns** `Promise<BroadcastChannelListData>`

广播电台 - 全部电台。

<details>
<summary>Example: 广播电台分页列表</summary>

```json
{
  "code": 200,
  "message": "",
  "data": {
    "hasMore": true,
    "list": [
      {
        "id": 919,
        "coverUrl": "http://p3.music.126.net/2MCgVQXGxoQ-4ROBoahg4A==/109951165549815281.jpg",
        "name": "FM898汽车音乐广播",
        "regionName": "山东",
        "score": 975,
        "source": "QT",
        "subed": false
      }
    ],
    "total": 843
  }
}
```
</details>
