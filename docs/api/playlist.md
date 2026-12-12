# playlist

## `playlist.detail()`

<!--
```TOML ncm
summary = "获取歌单详情"
path = "/api/v6/playlist/detail"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/detail"
http.method = "GET"

[fixed_params]
n = 100000

[params.playlist_id]
wire = "id"

[params.recent_subscriber_count]
wire = "s"
wire_type = "string"
default = 8
default_on_falsy = true

[response]
model = "PlaylistDetailData"
payload = "top"
```
-->

* `playlist_id` `number` - 歌单 id
* `recent_subscriber_count` `number` (optional) - 返回最近收藏该歌单的用户数，默认 `8`。传入数值 `0` 时使用默认值，字符串 `"0"` 会按原值发送。

**Returns** `Promise<PlaylistDetailData>`

歌单详情；要拿全部歌曲需再调 song/detail。

<details>
<summary>Example: 歌单详情</summary>

```json
{
  "code": 200,
  "fromUserCount": 0,
  "playlist": {
    "id": 944279251,
    "name": "阴阳师角色曲，为我的崽打call",
    "coverImgId": 109951165181547929,
    "coverImgId_str": "109951165181547929",
    "coverImgUrl": "https://p1.music.126.net/-afMH2YZRufD9hmA3powmA==/109951165181547929.jpg",
    "trackCount": 384,
    "playCount": 37219,
    "commentCount": 14,
    "shareCount": 9,
    "subscribedCount": 1100,
    "createTime": 1507041027445,
    "updateTime": 1796808348128,
    "trackUpdateTime": 1796808348212,
    "trackNumberUpdateTime": 1796808348128,
    "description": "长期更新，欢迎补充",
    "tags": [
      "游戏",
      "ACG",
      "日语"
    ],
    "ordered": true,
    "privacy": 0,
    "highQuality": false,
    "specialType": 0,
    "status": 0,
    "playlistType": "UGC",
    "creator": {
      "userId": 503459211,
      "nickname": "想念你狂",
      "avatarUrl": "http://p1.music.126.net/MAS5oJrp9ipTMiV96HV7iQ==/18784056650971890.jpg",
      "signature": "",
      "userType": 0
    },
    "trackIds": [
      {
        "id": 3445943822,
        "at": 1791609303682,
        "v": 4,
        "uid": 503459211,
        "t": 0,
        "tr": 0
      }
    ],
    "tracks": [
      {
        "id": 3445943822,
        "name": "奔向刹那之后（刹那のその先へ）",
        "mainTitle": "奔向刹那之后（刹那のその先へ）",
        "additionalTitle": "《阴阳师》十周年印象曲",
        "alia": [],
        "dt": 210285,
        "fee": 8,
        "mv": 0,
        "cd": "01",
        "no": 1,
        "publishTime": 0,
        "mark": 17717002240,
        "ar": [
          {
            "id": 12531080,
            "name": "R!N/Gemie",
            "alias": [],
            "tns": []
          },
          {
            "id": 36058808,
            "name": "网易阴阳师手游",
            "alias": [],
            "tns": []
          }
        ],
        "al": {
          "id": 402981386,
          "name": "奔向刹那之后（刹那のその先へ）",
          "pic": 109951174082495840,
          "picUrl": "http://p4.music.126.net/eHXWF4eAUii1bxAfYL35GA==/109951174082495840.jpg",
          "pic_str": "109951174082495840",
          "tns": []
        },
        "h": {
          "br": 320000,
          "fid": 0,
          "size": 8413485,
          "sr": 48000
        },
        "m": {
          "br": 192000,
          "fid": 0,
          "size": 5048109,
          "sr": 48000
        },
        "l": {
          "br": 128000,
          "fid": 0,
          "size": 3365421,
          "sr": 48000
        },
        "sq": {
          "br": 1027175,
          "fid": 0,
          "size": 27003912,
          "sr": 48000
        },
        "hr": {
          "br": 1791779,
          "fid": 0,
          "size": 47102081,
          "sr": 48000
        }
      }
    ]
  },
  "privileges": [
    {
      "id": 3470449699,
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
          "chargeType": 0
        },
        {
          "rate": 192000,
          "chargeType": 0
        },
        {
          "rate": 320000,
          "chargeType": 0
        },
        {
          "rate": 999000,
          "chargeType": 1
        },
        {
          "rate": 1999000,
          "chargeType": 1
        }
      ],
      "freeTrialPrivilege": {
        "resConsumable": false,
        "userConsumable": false
      }
    }
  ]
}
```
</details>

## `playlist.catlist()`

<!--
```TOML ncm
summary = "获取歌单分类"
path = "/api/playlist/catalogue"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/catlist"
http.method = "GET"

[response]
model = "PlaylistCategoriesData"
payload = "top"
```
-->

**Returns** `Promise<PlaylistCategoriesData>`

获取歌单分类目录。`categories` 包含分类名称，`sub` 中的标签通过 `category` 关联分类。

<details>
<summary>Example: 歌单分类</summary>

```json
{
  "code": 200,
  "all": {
    "name": "全部歌单",
    "category": 4,
    "resourceCount": 1000,
    "resourceType": 0,
    "type": 0,
    "hot": false,
    "activity": false,
    "imgId": 0
  },
  "categories": {
    "0": "语种",
    "1": "风格",
    "2": "场景",
    "3": "情感",
    "4": "主题"
  },
  "sub": [
    {
      "name": "综艺",
      "category": 4,
      "resourceCount": 1000,
      "resourceType": 0,
      "type": 0,
      "hot": true,
      "activity": false,
      "imgId": 0
    },
    {
      "name": "流行",
      "category": 1,
      "resourceCount": 850,
      "resourceType": 0,
      "type": 0,
      "hot": true,
      "activity": false,
      "imgId": 0
    },
    {
      "name": "怀旧",
      "category": 3,
      "resourceCount": 574,
      "resourceType": 0,
      "type": 0,
      "hot": true,
      "activity": false,
      "imgId": 0
    }
  ]
}
```
</details>

## `playlist.hot()`

<!--
```TOML ncm
summary = "获取热门歌单标签"
path = "/api/playlist/hottags"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/playlist/hot"
http.method = "GET"

[response]
model = "PlaylistHotData"
payload = "top"
```
-->

**Returns** `Promise<PlaylistHotData>`

获取热门歌单分类，返回对象的 `tags` 列出热门标签。

<details>
<summary>Example: 热门标签</summary>

```json
{
  "code": 200,
  "tags": [
    {
      "id": 5001,
      "name": "华语",
      "category": 0,
      "hot": true,
      "activity": false,
      "createTime": 1378707544870,
      "usedCount": 10682632,
      "type": 1,
      "position": 1,
      "playlistTag": {
        "id": 5001,
        "name": "华语",
        "category": 0,
        "createTime": 1378707544870,
        "usedCount": 10682632,
        "type": 0,
        "position": 1
      }
    },
    {
      "id": 1,
      "name": "流行",
      "category": 1,
      "hot": true,
      "activity": false,
      "createTime": 1378707567870,
      "usedCount": 10575198,
      "type": 1,
      "position": 2,
      "playlistTag": {
        "id": 1,
        "name": "流行",
        "category": 1,
        "createTime": 1378707567870,
        "usedCount": 10575198,
        "type": 0,
        "position": 2
      }
    }
  ]
}
```
</details>

## `playlist.count()`

<!--
```TOML ncm
summary = "消息计数"
path = "/api/pl/count"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/count"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

消息计数。

## `playlist.category.list()`

<!--
```TOML ncm
summary = "歌单分类列表"
path = "/api/playlist/category/list"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/category/list"
http.method = "GET"

[fixed_params]
newStyle = true

[params.cat]
default = "全部"
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 24
default_on_falsy = true

[response]
model = "PlaylistCategoryListData"
payload = "top"
```
-->

* `cat` `string` (optional) - 查询条件，默认 `全部`；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `24`；传入数值 `0` 时使用默认值。

**Returns** `Promise<PlaylistCategoryListData>`

歌单分类列表。

<details>
<summary>Example: 歌单分类首页</summary>

```json
{
  "code": 200,
  "playlistIds": [
    316223640,
    311867735,
    2238665869,
    2226210869,
    18480969427,
    18428485896,
    18512323217,
    18107455612
  ],
  "playlists": [
    {
      "id": 316223640,
      "name": "电子·中国风 I 感受角徵宫商的荡气回肠",
      "coverImgId": 109951164854408530,
      "coverImgId_str": "109951164854408532",
      "coverImgUrl": "http://p3.music.126.net/6imPsFlxX3iXwK_2TZGuQA==/109951164854408532.jpg",
      "trackCount": 525,
      "playCount": 29852352,
      "commentCount": 4130,
      "shareCount": 13157,
      "subscribedCount": 721536,
      "createTime": 1457770364617,
      "updateTime": 1586387701883,
      "trackUpdateTime": 1797017426478,
      "trackNumberUpdateTime": 1586387701883,
      "description": "采用“宫调式”为主旋律的中国风音乐具有一种浑然天成的优美与大气，而电子乐却恰恰相反，他给人们的印象往往具有狂放不羁的节拍和曲奏。两者之间虽有极大反差，却能反应出一种独特的音乐氛围:\"中国风\"的优美中和了\"电子\"的狂野，而\"电子\"的节拍和曲奏使\"中国风\"的大气锦上添花，显得荡气回肠。所以两者相结合，总能给你带来无法抗拒的体验。\n\n-\n\n* 封面 来自电影《太极》系列海报/宣传图\n\n* 标题 “角徵宫商” 同指 五音“宫、商、角、徵、羽”，四音节可使读起来更上口一些\n\n* 非学院派“中国风”",
      "tags": [
        "电子",
        "古风",
        "民族"
      ],
      "ordered": true,
      "privacy": 0,
      "highQuality": true,
      "specialType": 0,
      "status": 0,
      "subscribed": null,
      "playlistType": "UGC",
      "tracks": null
    }
  ]
}
```
</details>

## `playlist.detail.dynamic()`

<!--
```TOML ncm
summary = "歌单动态信息"
path = "/api/playlist/detail/dynamic"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/detail/dynamic"
http.method = "GET"

[fixed_params]
n = 100000

[params.playlist_id]
wire = "id"

[params.s]
wire_type = "integer"
default = 8
default_on_falsy = true

[response]
model = "PlaylistDynamicInfo"
payload = "top"
```
-->

* `playlist_id` `number` - 歌单 id。
* `s` `number` (optional) - 查询条件，默认 `8`；传入数值 `0` 时使用默认值。

**Returns** `Promise<PlaylistDynamicInfo>`

歌单动态信息。

<details>
<summary>Example: 歌单动态信息</summary>

```json
{
  "code": 200,
  "bookedCount": 1099,
  "commentCount": 14,
  "followed": false,
  "gradeStatus": "NONE",
  "playCount": 37227,
  "remarkName": null,
  "remixVideo": null,
  "shareCount": 9,
  "subscribed": false
}
```
</details>

## `playlist.detail.rcmd.get()`

<!--
```TOML ncm
summary = "相关歌单推荐"
path = "/api/playlist/detail/rcmd/get"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/detail/rcmd/get"
http.method = "GET"

[fixed_params]
scene = "playlist_head"
newStyle = "true"

[params.playlist_id]
wire = "playlistId"

[response]
model = "PlaylistRecommendationsData"
```
-->

* `playlist_id` `number` - 歌单 id。

**Returns** `Promise<PlaylistRecommendationsData>`

相关歌单推荐。

<details>
<summary>Example: 相关歌单推荐</summary>

```json
{
  "code": 200,
  "message": "success",
  "data": {
    "jumpUrl": "orpheus://playlistCollection",
    "rcmdTitle": "喜欢这个歌单的用户也听了",
    "recPlaylist": [
      {
        "alg": "alg_similar_tag",
        "playlist": {
          "id": 514947114,
          "action": "orpheus://playlist/514947114?type=0&uiPlaylistType=UGC",
          "coverImgUrl": "http://p1.music.126.net/UDpjFEHmXInxGd_xMAI12w==/109951162811986419.jpg",
          "name": "华语民谣 I 孤独的心诠释诗意和远方",
          "playCount": 31334382,
          "specialType": 0
        }
      }
    ]
  }
}
```
</details>

## `playlist.highquality.tags()`

<!--
```TOML ncm
summary = "精品歌单标签列表"
path = "/api/playlist/highquality/tags"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/highquality/tags"
http.method = "GET"

[response]
model = "PlaylistHighQualityTagsData"
payload = "top"
```
-->

**Returns** `Promise<PlaylistHighQualityTagsData>`

精品歌单标签列表。

<details>
<summary>Example: 精品歌单标签</summary>

```json
{
  "code": 200,
  "tags": [
    {
      "id": 5001,
      "name": "华语",
      "category": 0,
      "hot": false,
      "type": 0
    }
  ]
}
```
</details>

## `playlist.mylike()`

<!--
```TOML ncm
summary = "我喜欢的歌单"
path = "/api/mlog/playlist/mylike/bytime/get"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/mylike"
http.method = "GET"

[params.time]
default = "-1"
default_on_falsy = true

[params.limit]
default = "12"
default_on_falsy = true
```
-->

* `time` `string` (optional) - 时间，默认 `-1`；传入空串时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `12`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

我喜欢的歌单。

## `playlist.subscribers()`

<!--
```TOML ncm
summary = "歌单收藏者"
path = "/api/playlist/subscribers"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/subscribers"
http.method = "GET"

[params.playlist_id]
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

* `playlist_id` `number` - 歌单 id。
* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

歌单收藏者。

## `playlist.video.recent()`

<!--
```TOML ncm
summary = "最近播放的视频歌单"
path = "/api/playlist/video/recent"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/playlist/video/recent"
http.method = "GET"
```
-->

**Returns** `Promise<unknown>`

最近播放的视频歌单。
