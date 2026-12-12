# artist

歌手资料、歌曲及关注列表。

## `artist.detail()`

<!--
```TOML ncm
summary = "获取歌手详情"
path = "/api/artist/head/info/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/detail"
http.method = "GET"

[params.artist_id]
wire = "id"

[response]
model = "ArtistProfileData"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<ArtistProfileData>`

获取歌手资料。

<details>
<summary>Example: 歌手详情</summary>

```json
{
  "code": 200,
  "message": "ok",
  "data": {
    "artist": {
      "id": 6452,
      "name": "周杰伦",
      "alias": [
        "Jay Chou",
        "周董"
      ],
      "albumSize": 49,
      "avatar": "http://p3.music.126.net/_ECPuM0s0qtWhkpQOSTZUg==/109951169164936940.jpg",
      "cover": "http://p3.music.126.net/NWv6PtSBkyWZzqbJVzBr7g==/109951169164936450.jpg",
      "musicSize": 591,
      "mvSize": 9,
      "transNames": []
    },
    "blacklist": true,
    "preferShow": 10,
    "showPriMsg": false,
    "videoCount": 8
  }
}
```
</details>

## `artist.detail.dynamic()`

<!--
```TOML ncm
summary = "获取歌手动态信息"
path = "/api/artist/detail/dynamic"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/detail/dynamic"
http.method = "GET"

[params.artist_id]
wire = "id"

[response]
model = "ArtistDynamicInfo"
payload = "top"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<ArtistDynamicInfo>`

获取歌手动态信息。

<details>
<summary>Example: 歌手动态信息</summary>

```json
{
  "code": 200,
  "followed": false,
  "rcmdResource": null
}
```
</details>

## `artist.top.song()`

<!--
```TOML ncm
summary = "获取歌手热门歌曲"
path = "/api/artist/top/song"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/top/song"
http.method = "GET"

[params.artist_id]
wire = "id"

[response]
model = "ArtistSongsData"
payload = "top"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<ArtistSongsData>`

获取歌手热门歌曲。

<details>
<summary>Example: 歌手热门歌曲</summary>

```json
{
  "code": 200,
  "more": true,
  "songs": [
    {
      "id": 210049,
      "name": "布拉格广场",
      "mainTitle": null,
      "additionalTitle": null,
      "ar": [
        {
          "id": 7219,
          "name": "蔡依林",
          "alias": [],
          "tns": []
        }
      ],
      "al": {
        "id": 21349,
        "name": "看我72变",
        "pic": 109951172453712030,
        "picUrl": "https://p3.music.126.net/8D2Pd7EuvGboMyE2xWc47A==/109951172453712025.jpg",
        "pic_str": "109951172453712025",
        "tns": []
      },
      "alia": [
        "单元剧《上班女郎》主题曲"
      ],
      "privilege": {
        "id": 210049,
        "fee": 1,
        "maxbr": 999000,
        "playMaxbr": 999000,
        "downloadMaxbr": 999000,
        "fl": 0,
        "st": 0,
        "pl": 0,
        "dl": 0,
        "sp": 7,
        "cp": 1,
        "subp": 1,
        "flag": 1541124,
        "payed": 0,
        "cs": false,
        "maxBrLevel": "jymaster",
        "plLevel": "none",
        "dlLevel": "none",
        "flLevel": "none",
        "chargeInfoList": [
          {
            "rate": 128000,
            "chargeType": 1,
            "chargeUrl": null,
            "chargeMessage": null
          }
        ],
        "freeTrialPrivilege": {
          "resConsumable": true,
          "userConsumable": false
        }
      },
      "dt": 294600,
      "fee": 1,
      "mv": 186025,
      "cd": "1",
      "no": 5,
      "publishTime": 1046966400000,
      "mark": 17179877376,
      "h": {
        "br": 320000,
        "fid": 0,
        "size": 11786493,
        "sr": 44100
      },
      "m": {
        "br": 192000,
        "fid": 0,
        "size": 7071913,
        "sr": 44100
      },
      "l": {
        "br": 128000,
        "fid": 0,
        "size": 4714623,
        "sr": 44100
      },
      "sq": {
        "br": 948239,
        "fid": 0,
        "size": 34918981,
        "sr": 44100
      },
      "hr": null
    }
  ]
}
```
</details>

## `artist.fans()`

<!--
```TOML ncm
summary = "获取歌手粉丝"
path = "/api/artist/fans/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/fans"
http.method = "GET"

[params.artist_id]
wire = "id"

[params.limit]
wire_type = "integer"
default = 20
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `artist_id` `number` - 歌手 id。
* `limit` `number` (optional) - 返回数量，默认 `20`。传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 偏移量，默认 `0`。传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

分页获取歌手粉丝。

## `artist.follow.count()`

<!--
```TOML ncm
summary = "获取歌手粉丝数量"
path = "/api/artist/follow/count/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/follow/count"
http.method = "GET"

[params.artist_id]
wire = "id"

[response]
model = "ArtistFollowInfo"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<ArtistFollowInfo>`

获取歌手粉丝数量。

<details>
<summary>Example: 歌手关注数量</summary>

```json
{
  "code": 200,
  "message": "success",
  "data": {
    "fansCnt": 19373566,
    "follow": false,
    "followCnt": 0,
    "followDay": "",
    "followDayCnt": 0,
    "isFollow": false
  }
}
```
</details>

## `artist.songs()`

<!--
```TOML ncm
summary = "获取歌手歌曲"
path = "/api/v1/artist/songs"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/songs"
http.method = "GET"

[fixed_params]
private_cloud = "true"
work_type = 1

[params.artist_id]
wire = "id"

[params.order]
default = "hot"
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 100
default_on_falsy = true

[response]
model = "ArtistSongsData"
payload = "top"
```
-->

* `artist_id` `number` - 歌手 id。
* `order` `string` (optional) - 排序方式：`hot` 或 `time`，默认 `hot`。
* `offset` `number` (optional) - 偏移量，默认 `0`。传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `100`。传入数值 `0` 时使用默认值。

**Returns** `Promise<ArtistSongsData>`

分页获取歌手歌曲。

<details>
<summary>Example: 歌手歌曲列表</summary>

```json
{
  "code": 200,
  "more": true,
  "songs": [
    {
      "id": 298317,
      "name": "屋顶",
      "ar": [
        {
          "id": 9612,
          "name": "温岚"
        }
      ],
      "al": {
        "id": 29597,
        "name": "有点野",
        "pic": 109951170514287420,
        "picUrl": "https://p4.music.126.net/t1KaAJmIphZKdPq8JfItbA==/109951170514287417.jpg",
        "pic_str": "109951170514287417"
      },
      "alia": [],
      "privilege": {
        "id": 298317,
        "fee": 0,
        "maxbr": 999000,
        "playMaxbr": 999000,
        "downloadMaxbr": 999000,
        "fl": 0,
        "st": -200,
        "pl": 0,
        "dl": 0,
        "sp": 0,
        "cp": 0,
        "subp": 0,
        "flag": 1081600,
        "payed": 0,
        "cs": false,
        "maxBrLevel": "lossless",
        "plLevel": "none",
        "dlLevel": "none",
        "flLevel": "none",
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
      "dt": 319039,
      "fee": 0,
      "mv": 0,
      "cd": "1",
      "no": 11,
      "mark": 17179869184,
      "h": {
        "br": 320001,
        "fid": 0,
        "size": 12764517,
        "sr": 44100
      },
      "m": {
        "br": 192001,
        "fid": 0,
        "size": 7658728,
        "sr": 44100
      },
      "l": {
        "br": 128001,
        "fid": 0,
        "size": 5105833,
        "sr": 44100
      },
      "sq": {
        "br": 1619359,
        "fid": 0,
        "size": 64579972,
        "sr": 44100
      },
      "hr": null
    }
  ],
  "total": 589
}
```
</details>

## `artist.sublist()`

<!--
```TOML ncm
summary = "获取关注歌手列表"
path = "/api/artist/sublist"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/artist/sublist"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 25
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `25`。传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 偏移量，默认 `0`。传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

获取当前登录用户关注的歌手。

## `artist.desc()`

<!--
```TOML ncm
summary = "歌手介绍"
path = "/api/artist/introduction"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/desc"
http.method = "GET"

[params.artist_id]
wire = "id"

[response]
model = "ArtistDescriptionData"
payload = "top"
```
-->

* `artist_id` `number` - 歌手 id。

**Returns** `Promise<ArtistDescriptionData>`

歌手介绍。

<details>
<summary>Example: 歌手介绍</summary>

```json
{
  "code": 200,
  "count": 4,
  "introduction": [
    {
      "ti": "主要成就"
    }
  ]
}
```
</details>

## `artist.mv()`

<!--
```TOML ncm
summary = "歌手 MV"
path = "/api/artist/mvs"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/artist/mv"
http.method = "GET"

[fixed_params]
total = true

[params.artist_id]
wire = "artistId"

[response]
model = "ArtistMvData"
payload = "top"
```
-->

* `artist_id` `number` - 歌手 id。
* `limit` `number` - 返回数量。
* `offset` `number` - 分页偏移量。

**Returns** `Promise<ArtistMvData>`

歌手 MV。

<details>
<summary>Example: 歌手 MV 列表</summary>

```json
{
  "code": 200,
  "hasMore": true,
  "mvs": [
    {
      "id": 22695250,
      "artist": {
        "id": 6452,
        "name": "周杰伦",
        "alias": []
      },
      "artistName": "周杰伦",
      "duration": 266000,
      "imgurl": "http://p3.music.126.net/xHaC1xMO0-2rSCZcmrWbxQ==/109951170514030444.jpg",
      "name": "任性 (5525 Live版)",
      "playCount": 108766,
      "publishTime": "2025-02-23",
      "subed": false
    }
  ],
  "time": 1740240005946
}
```
</details>
