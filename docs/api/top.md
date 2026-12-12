# top

## `top.artists()`

<!--
```TOML ncm
summary = "热门歌手"
path = "/api/artist/top"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/top/artists"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 50
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "TopArtistsData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<TopArtistsData>`

热门歌手。

<details>
<summary>Example: 热门歌手榜单</summary>

```json
{
  "code": 200,
  "artists": [
    {
      "id": 3684,
      "name": "林俊杰",
      "alias": [
        "JJ Lin",
        "Wayne Lim"
      ]
    }
  ],
  "more": true
}
```
</details>

## `top.mv()`

<!--
```TOML ncm
summary = "MV 排行榜"
path = "/api/mv/toplist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/top/mv"
http.method = "GET"

[fixed_params]
total = true

[params.area]
default = ""
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "TopMvData"
payload = "top"
```
-->

* `area` `string` (optional) - 地区分类，默认 ``；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<TopMvData>`

MV 排行榜。

<details>
<summary>Example: MV 榜单</summary>

```json
{
  "code": 200,
  "data": [
    {
      "id": 34825377,
      "artistId": 12001060,
      "artistName": "万妮达Vinida Weng",
      "artists": [
        {
          "id": 12001060,
          "name": "万妮达Vinida Weng"
        }
      ],
      "briefDesc": null,
      "cover": "http://p3.music.126.net/gjxZgaKK3584FzQFMRXQGQ==/109951174386797740.jpg",
      "desc": null,
      "duration": 0,
      "lastRank": 1,
      "mark": 0,
      "name": "25°C",
      "playCount": 18188,
      "score": 6,
      "subed": false
    }
  ],
  "hasMore": true,
  "updateTime": 1797103799197
}
```
</details>

## `top.playlist.highquality()`

<!--
```TOML ncm
summary = "精品歌单"
path = "/api/playlist/highquality/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/top/playlist/highquality"
http.method = "GET"

[fixed_params]
total = true

[params.cat]
default = "全部"
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 50
default_on_falsy = true

[params.before]
wire = "lasttime"
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "TopPlaylistsData"
payload = "top"
```
-->

* `cat` `string` (optional) - 查询条件，默认 `全部`；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `50`；传入数值 `0` 时使用默认值。
* `before` `number` (optional) - 游标位置，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<TopPlaylistsData>`

精品歌单。

<details>
<summary>Example: 精品歌单榜单</summary>

```json
{
  "code": 200,
  "lasttime": 1792137878000,
  "more": true,
  "playlists": [
    {
      "id": 2936255937,
      "name": "倾吐隐秘情绪｜百位R&B歌手精选",
      "coverImgId": 109951165850294740,
      "coverImgUrl": "http://p3.music.126.net/3DUsQdgYRUwlxzVrd11DIg==/109951165850294731.jpg",
      "trackCount": 300,
      "playCount": 10762906,
      "subscribedCount": 81644,
      "createTime": 1565759532471,
      "updateTime": 1792137878000,
      "trackUpdateTime": 1797033555392,
      "trackNumberUpdateTime": 1792137810070,
      "tags": [
        "欧美",
        "R&B/Soul",
        "夜晚"
      ],
      "ordered": true,
      "privacy": 0,
      "highQuality": true,
      "specialType": 0,
      "status": 0,
      "subscribed": null,
      "tracks": null
    }
  ],
  "total": 402
}
```
</details>

## `top.song()`

<!--
```TOML ncm
summary = "新歌速递"
path = "/api/v1/discovery/new/songs"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/top/song"
http.method = "GET"

[fixed_params]
total = true

[params.type]
wire = "areaId"
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "Song"
list = true
```
-->

* `type` `number` (optional) - 类型，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<Song[]>`

新歌速递。

<details>
<summary>Example: 新歌速递</summary>

```json
{
  "code": 200,
  "data": [
    {
      "id": 3469218224,
      "name": "醉红尘",
      "privilege": {
        "id": 3469218224,
        "fee": 8,
        "maxbr": 999000,
        "playMaxbr": 999000,
        "downloadMaxbr": 999000,
        "fl": 320000,
        "st": 0,
        "pl": 320000,
        "dl": 0,
        "sp": 7,
        "cp": 1,
        "subp": 1,
        "flag": 1544196,
        "payed": 0,
        "cs": false,
        "maxBrLevel": "jymaster",
        "plLevel": "exhigh",
        "dlLevel": "none",
        "flLevel": "exhigh",
        "chargeInfoList": [
          {
            "rate": 128000,
            "chargeType": 0,
            "chargeUrl": null,
            "chargeMessage": null
          }
        ],
        "freeTrialPrivilege": {
          "resConsumable": false,
          "userConsumable": false
        }
      },
      "fee": 8,
      "no": 1
    }
  ]
}
```
</details>
