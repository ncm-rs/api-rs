# search

## `search.get()`

<!--
```TOML ncm
summary = "搜索单曲/专辑/歌手"
path = "/api/search/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search"
http.method = "GET"

[params.keyword]
wire = "s"

[params.search_type]
wire = "type"
ty = "enum:SearchType"
wire_type = "integer"

[params.limit]
wire_type = "integer"
default = 30

[params.offset]
wire_type = "integer"
default = 0
```
-->

* `keyword` `string` - 关键词
* `search_type` `string` - 搜索类型
* `limit` `number` (optional) - 每页结果数，默认 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

搜索单曲/专辑/歌手/歌单等。

<details>
<summary>Example: 单曲搜索结果</summary>

```json
{
  "code": 200,
  "result": {
    "hasMore": true,
    "songCount": 10,
    "songs": [
      {
        "album": {
          "artist": {
            "albumSize": 0,
            "alias": [],
            "id": 0,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "",
            "picId": 0
          },
          "copyrightId": 0,
          "id": 402981386,
          "mark": 0,
          "name": "奔向刹那之后（刹那のその先へ）",
          "picId": 109951174082495840,
          "publishTime": 1791604800000,
          "size": 2,
          "status": 1
        },
        "alias": [],
        "artists": [
          {
            "albumSize": 0,
            "alias": [],
            "id": 12531080,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "R!N/Gemie",
            "picId": 0
          },
          {
            "albumSize": 0,
            "alias": [],
            "id": 36058808,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "网易阴阳师手游",
            "picId": 0
          }
        ],
        "copyrightId": 0,
        "duration": 210285,
        "fee": 8,
        "ftype": 0,
        "id": 3445943822,
        "mark": 17717002240,
        "mvid": 0,
        "name": "奔向刹那之后（刹那のその先へ）",
        "rtype": 0,
        "status": 0
      },
      {
        "album": {
          "artist": {
            "albumSize": 0,
            "alias": [],
            "id": 0,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "",
            "picId": 0
          },
          "copyrightId": 0,
          "id": 402981386,
          "mark": 0,
          "name": "奔向刹那之后（刹那のその先へ）",
          "picId": 109951174082495840,
          "publishTime": 1791604800000,
          "size": 2,
          "status": 1
        },
        "alias": [],
        "artists": [
          {
            "albumSize": 0,
            "alias": [],
            "id": 12531080,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "R!N/Gemie",
            "picId": 0
          },
          {
            "albumSize": 0,
            "alias": [],
            "id": 36058808,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "网易阴阳师手游",
            "picId": 0
          }
        ],
        "copyrightId": 0,
        "duration": 210285,
        "fee": 8,
        "ftype": 0,
        "id": 3445949307,
        "mark": 17717002240,
        "mvid": 0,
        "name": "奔向刹那之后（刹那のその先へ）（伴奏）",
        "rtype": 0,
        "status": 0
      },
      {
        "album": {
          "artist": {
            "albumSize": 0,
            "alias": [],
            "id": 0,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "",
            "picId": 0
          },
          "copyrightId": 0,
          "id": 0,
          "mark": 0,
          "name": "",
          "picId": 109951174183797993,
          "publishTime": 0,
          "size": 0,
          "status": 0
        },
        "alias": [],
        "artists": [
          {
            "albumSize": 0,
            "alias": [],
            "id": 0,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg",
            "musicSize": 0,
            "name": "VEA",
            "picId": 0
          }
        ],
        "copyrightId": 0,
        "duration": 194466,
        "fee": 0,
        "ftype": 0,
        "id": 3454640733,
        "mark": 0,
        "mvid": 0,
        "name": "奔向刹那之后",
        "rtype": 0,
        "status": 0
      }
    ]
  },
  "trp": {
    "rules": [
      "search_tab_song::3445943822::searchAlg$isGlobalQuality$1"
    ]
  }
}
```

</details>
