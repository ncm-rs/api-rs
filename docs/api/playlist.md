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

[params.playlist_id]
wire = "id"

[params.track_limit]
wire = "n"
wire_type = "integer"
default = 100000

[params.client_version]
wire = "s"
wire_type = "integer"
default = 8

[response]
model = "PlaylistDetailData"
payload = "top"
```
-->

* `playlist_id` `number` - 歌单 id
* `track_limit` `number` (optional) - 请求的歌曲数量上限，默认 `100000`。
* `client_version` `number` (optional) - 返回最近收藏该歌单的用户数，默认 `8`。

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
