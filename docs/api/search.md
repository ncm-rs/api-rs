# search

接受关键词的 Rust 搜索接口统一使用 `keyword`。api-enhanced 的普通搜索、云搜索、多重匹配和旧版搜索建议使用参数名 `keywords`。歌词搜索、分页单曲搜索和新版移动端建议同时接受 `keyword` 和 `keywords`，优先使用非空的 `keyword`。

分页参数接收整数。省略 `limit` 或传入数值 `0` 都使用默认页大小。api-enhanced 模块通过 HTTP 收到非空字符串 `"0"` 时会原样发送。

Rust 搜索 builder 的 `execute()` 返回 `ApiResponse<T>`，`T` 是该接口的响应结构；尚未建模的 `search.song.list.page()` 仍为 `serde_json::Value`。`into_result()` 校验业务码后返回 `data` 或 `result`，两者都有内容时优先返回 `data`。成功响应同时省略这两个键且含有其他业务字段时，载荷是由这些顶层业务字段组成的对象。FFI 搜索方法返回对应的 record，尚未建模的接口仍返回业务载荷的 JSON 字符串。需要连同业务码读取完整 JSON 时，可从 Rust `execute_raw()` 返回值的 `json` 字段读取。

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
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0

[response]
model = "SearchGetData"
```
-->

* `keyword` `string` - 关键词
* `search_type` `string` - 搜索资源类型，单曲传 `SearchType::Song`。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<SearchGetData>`

按资源类型搜索单曲、专辑、歌手、歌单、用户、MV、歌词、电台、视频或综合结果。声音搜索使用 `search.voice()`。

<details>
<summary>Example: 单曲搜索结果</summary>

```json
{
  "code": 200,
  "result": {
    "songCount": 10,
    "hasMore": true,
    "songs": [
      {
        "id": 3445943822,
        "name": "奔向刹那之后（刹那のその先へ）",
        "duration": 210285,
        "fee": 8,
        "mvid": 0,
        "mark": 17717002240,
        "status": 0,
        "rtype": 0,
        "copyrightId": 0,
        "alias": [],
        "artists": [
          {
            "id": 12531080,
            "name": "R!N/Gemie",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          },
          {
            "id": 36058808,
            "name": "网易阴阳师手游",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          }
        ],
        "album": {
          "id": 402981386,
          "name": "奔向刹那之后（刹那のその先へ）",
          "picId": 109951174082495840,
          "publishTime": 1791604800000,
          "size": 2,
          "status": 1,
          "mark": 0,
          "copyrightId": 0,
          "artist": {
            "id": 0,
            "name": "",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          }
        }
      }
    ]
  }
}
```
</details>

## `search.cloud()`

<!--
```TOML ncm
summary = "云搜索"
path = "/api/cloudsearch/pc"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/cloudsearch"
http.method = "GET"

[fixed_params]
total = true

[params.keyword]
wire = "s"

[params.search_type]
wire = "type"
ty = "enum:SearchType"
wire_type = "integer"
default = 1

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0

[response]
model = "SearchCloudData"
```
-->

* `keyword` `string` - 搜索关键词。
* `search_type` `string` (optional) - 搜索类型，默认 `1`（单曲）。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<SearchCloudData>`

云搜索使用 `SearchType` 中的资源类别，默认查询单曲。单曲列表位于业务载荷的 `songs` 字段，其他类别使用各自的结果字段。

<details>
<summary>Example: 云搜索单曲</summary>

```json
{
  "code": 200,
  "result": {
    "songCount": 10,
    "songs": [
      {
        "id": 3445943822,
        "name": "奔向刹那之后（刹那のその先へ）",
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
            "alias": [
              "坂本理沙"
            ],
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
          "picUrl": "http://p3.music.126.net/eHXWF4eAUii1bxAfYL35GA==/109951174082495840.jpg",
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
        },
        "privilege": {
          "id": 3445943822,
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
          "flag": 1544192,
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
      }
    ]
  }
}
```
</details>

## `search.voice()`

<!--
```TOML ncm
summary = "搜索声音"
path = "/api/search/voice/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/voice"
http.method = "GET"

[fixed_params]
scene = "normal"

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0

[response]
model = "SearchVoiceData"
```
-->

* `keyword` `string` - 声音搜索关键词。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<SearchVoiceData>`

搜索声音，对应 api-enhanced 的 `/search?type=2000`。本项目通过独立入口 `search.voice()` 与本地路由 `/search/voice` 提供该查询。

<details>
<summary>Example: 声音搜索结果</summary>

```json
{
  "code": 200,
  "data": {
    "hasMore": true,
    "hlWords": [
      "奔向刹那之后"
    ],
    "totalCount": 18,
    "demote": false,
    "resources": [
      {
        "resourceId": "2507560741",
        "resourceName": "声音",
        "resourceType": "voice",
        "type": "voice",
        "action": "play_one_voice",
        "actionType": "search_action_play",
        "alg": "alg_dj_splade",
        "idInList": "",
        "baseInfo": {
          "id": 2507560741,
          "name": "刹那プラス/刹那plus",
          "coverUrl": "http://p3.music.126.net/RfJzwDK97T98w3-v9hEQVA==/109951167632821556.jpg",
          "duration": 250848,
          "createTime": 1657105644413,
          "description": "要唱我喜欢的歌了。はちじゅうご(85)。\n\n＜原唱＞\n「刹那プラス」\n作詞・作曲：みきとP\n\n＜COVER＞\n歌手：花谱\n插画：hmng\n---\n官方微博：花谱__KAF\nhttps://weibo.com/7362223831",
          "commentCount": 2,
          "likedCount": 45,
          "listenerCount": 36013,
          "shareCount": 0,
          "subscribedCount": 0,
          "programFeeType": 0,
          "mainTrackId": 1961817317,
          "dj": {
            "userId": 590053313,
            "nickname": "伊莉雅酱的小猫",
            "avatarUrl": "http://p4.music.126.net/SlHH9mrQRm2Igc4G9yN7DQ==/109951166134456400.jpg"
          }
        }
      }
    ]
  }
}
```
</details>

## `search.default()`

<!--
```TOML ncm
summary = "获取默认搜索关键词"
path = "/api/search/defaultkeyword/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/default"
http.method = "GET"

[response]
model = "SearchDefaultData"
```
-->

**Returns** `Promise<SearchDefaultData>`

获取搜索框的默认关键词。

<details>
<summary>Example: 默认搜索关键词</summary>

```json
{
  "code": 200,
  "data": {
    "showKeyword": "🔥大家都在搜 The Cure",
    "realkeyword": "The Cure",
    "searchType": 1,
    "action": 0,
    "gap": 0,
    "alg": "dq_0_0_T3_R12_bc1af1e05062705ad233595ba6c65616_S0:2.1148_M1_H0_A0#",
    "bizQueryInfo": "{\"showQuery\":\"🔥大家都在搜 The Cure\",\"source\":\"default_search\",\"intentStrategy\":\"R12\",\"bizIntentList\":[{\"searchQuery\":\"The Cure\",\"queryTemplateType\":\"UNKNOWN\",\"itemID\":\"0\",\"itemType\":\"query\",\"level\":1,\"dist\":null,\"tagTriggerSId\":null,\"tagTriggerSName\":null,\"tagTriggerAId\":null,\"tagTriggerAName\":null,\"triggerSRecText\":null,\"bestMatch\":true}],\"songRecIntent\":false,\"mixRecIntent\":null,\"newTotal\":true}",
    "styleKeyword": {
      "keyWord": "🔥大家都在搜 The Cure"
    }
  }
}
```
</details>

## `search.hot()`

<!--
```TOML ncm
summary = "获取热门搜索简表"
path = "/api/search/hot"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/hot"
http.method = "GET"

[fixed_params]
type = 1111

[response]
model = "SearchHotData"
payload = "top"
```
-->

**Returns** `Promise<SearchHotData>`

获取热门搜索关键词的简表。

<details>
<summary>Example: 热门搜索</summary>

```json
{
  "code": 200,
  "result": {
    "hots": [
      {
        "first": "我不难过",
        "second": 1,
        "iconType": 1
      },
      {
        "first": "一眼万年",
        "second": 1,
        "iconType": 1
      },
      {
        "first": "慌啥子嘛",
        "second": 1,
        "iconType": 1
      }
    ]
  }
}
```
</details>

## `search.hot.detail()`

<!--
```TOML ncm
summary = "获取热搜榜详情"
path = "/api/hotsearchlist/get"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/hot/detail"
http.method = "GET"

[response]
model = "HotSearchItem"
list = true
```
-->

**Returns** `Promise<HotSearchItem[]>`

获取热搜榜及各关键词的热度信息。

<details>
<summary>Example: 热搜榜</summary>

```json
{
  "code": 200,
  "data": [
    {
      "searchWord": "我不难过",
      "score": 99127,
      "content": "",
      "iconType": 4,
      "iconUrl": "https://p1.music.126.net/IBKnY_RCYTUAALcqWhAT6g==/109951163967994693.png",
      "source": 0,
      "url": ""
    },
    {
      "searchWord": "Call your name",
      "score": 53372,
      "content": "",
      "iconType": 5,
      "iconUrl": "https://p1.music.126.net/PtgUJbcvDAY0HKWpmOB2HA==/109951163967988470.png",
      "source": 0,
      "url": ""
    },
    {
      "searchWord": "天龙八部之宿敌",
      "score": 59079,
      "content": "",
      "iconType": 0,
      "source": 0,
      "url": ""
    }
  ]
}
```
</details>

## `search.multimatch()`

<!--
```TOML ncm
summary = "搜索多重匹配"
path = "/api/search/suggest/multimatch"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/multimatch"
http.method = "GET"

[params.keyword]
wire = "s"
default = ""

[params.search_type]
wire = "type"
wire_type = "integer"
default = 1
default_on_falsy = true

[response]
model = "SearchMultimatchData"
```
-->

* `keyword` `string` (optional) - 搜索关键词，默认空字符串。
* `search_type` `number` (optional) - 搜索类型，省略或传入 `0` 时使用 `1`。

**Returns** `Promise<SearchMultimatchData>`

获取与关键词匹配的多种资源。

<details>
<summary>Example: 多重匹配</summary>

```json
{
  "code": 200,
  "result": {
    "orders": [
      "artist"
    ],
    "artist": [
      {
        "id": 6452,
        "name": "周杰伦",
        "alias": [
          "Jay Chou",
          "周董"
        ],
        "albumSize": 49,
        "musicSize": 591,
        "picId": 109951169164936450,
        "picUrl": "https://p4.music.126.net/NWv6PtSBkyWZzqbJVzBr7g==/109951169164936450.jpg",
        "img1v1Url": "https://p4.music.126.net/_ECPuM0s0qtWhkpQOSTZUg==/109951169164936940.jpg"
      }
    ]
  }
}
```
</details>

## `search.lyric()`

<!--
```TOML ncm
summary = "按歌词搜索歌曲"
path = "/api/search/resource/lyric"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/lyric"
http.method = "GET"

[params.keyword]
default = ""

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0

[response]
model = "LyricSearchData"
```
-->

* `keyword` `string` (optional) - 要匹配的歌词片段，默认空字符串。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<LyricSearchData>`

按歌词片段搜索歌曲。`resources` 中包含匹配的歌词行和歌曲信息。

<details>
<summary>Example: 按歌词搜索</summary>

```json
{
  "code": 200,
  "data": {
    "more": false,
    "totalCount": 60,
    "resources": [
      {
        "highlightText": "奔向刹那之后",
        "matchedLyric": "爱情只在刹那\n之后都不过是自己的想象\n像爱情小说 走不出无限循环",
        "song": {
          "id": 1385641230,
          "name": "爱情小说",
          "alia": [],
          "dt": 285509,
          "fee": 8,
          "mv": 0,
          "cd": "01",
          "no": 1,
          "publishTime": 0,
          "mark": 17179877376,
          "ar": [
            {
              "id": 12027173,
              "name": "莫非定律乐团",
              "alias": [],
              "tns": []
            }
          ],
          "al": {
            "id": 81067996,
            "name": "爱情小说",
            "pic": 109951164311059855,
            "picUrl": "http://p3.music.126.net/dNU1LLUer0rCsbkQdKknpQ==/109951164311059855.jpg",
            "pic_str": "109951164311059855",
            "tns": []
          },
          "h": {
            "br": 320000,
            "fid": 0,
            "size": 11422868,
            "sr": 44100
          },
          "m": {
            "br": 192000,
            "fid": 0,
            "size": 6853738,
            "sr": 44100
          },
          "l": {
            "br": 128000,
            "fid": 0,
            "size": 4569173,
            "sr": 44100
          },
          "sq": {
            "br": 1411000,
            "fid": 0,
            "size": 26932986,
            "sr": 44100
          },
          "privilege": {
            "id": 1385641230,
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
            "flag": 1540100,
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
              }
            ],
            "freeTrialPrivilege": {
              "resConsumable": false,
              "userConsumable": false
            }
          }
        }
      }
    ]
  }
}
```
</details>

## `search.song.list.page()`

<!--
```TOML ncm
summary = "分页搜索单曲"
path = "/api/search/song/list/page"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/song/list/page"
http.method = "GET"

[params.keyword]
default = ""

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0

[params.scene]
default = "normal"
default_on_falsy = true
```
-->

* `keyword` `string` (optional) - 搜索关键词，默认空字符串。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。
* `scene` `string` (optional) - 搜索场景，省略或传入空字符串时使用 `normal`。

**Returns** `Promise<unknown>`

分页搜索单曲。`resources` 数组包含歌曲信息和高亮词 `hlWords`，`hasMore` 表示是否还有下一页。

<details>
<summary>Example: 失败响应</summary>

上游以 `code = 400` 和 `message = "搜索结果空，请稍后重试"` 拒绝了当前的分页单曲搜索，`data` 为 `null`。暂时拿不到成功响应，因此先记录失败响应，响应结构保持 `unknown`。

```json
{
  "code": 400,
  "data": null,
  "debugInfo": null,
  "failData": null,
  "message": "搜索结果空，请稍后重试"
}
```
</details>

## `search.suggest()`

<!--
```TOML ncm
summary = "获取旧版搜索建议"
path = "/api/search/suggest/web"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/suggest"
http.method = "GET"

[params.keyword]
wire = "s"
default = ""

[response]
model = "SearchSuggestData"
payload = "top"
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<SearchSuggestData>`

获取旧版搜索建议，可包含单曲、歌手和歌单。对应 api-enhanced 的 `/search/suggest` 默认分支。

<details>
<summary>Example: 搜索建议</summary>

```json
{
  "code": 200,
  "result": {
    "songs": [
      {
        "id": 3445943822,
        "name": "奔向刹那之后（刹那のその先へ）",
        "duration": 210285,
        "fee": 8,
        "mvid": 0,
        "mark": 17717002240,
        "status": 0,
        "rtype": 0,
        "copyrightId": 0,
        "alias": [],
        "artists": [
          {
            "id": 12531080,
            "name": "R!N/Gemie",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          },
          {
            "id": 36058808,
            "name": "网易阴阳师手游",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          }
        ],
        "album": {
          "id": 402981386,
          "name": "奔向刹那之后（刹那のその先へ）",
          "picId": 109951174082495840,
          "publishTime": 1791604800000,
          "size": 2,
          "status": 1,
          "mark": 0,
          "copyrightId": 0,
          "artist": {
            "id": 0,
            "name": "",
            "alias": [],
            "albumSize": 0,
            "musicSize": 0,
            "picId": 0,
            "img1v1": 0,
            "img1v1Url": "https://p4.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
          }
        }
      }
    ],
    "albums": [
      {
        "id": 402981386,
        "name": "奔向刹那之后（刹那のその先へ）",
        "picId": 109951174082495840,
        "publishTime": 1791604800000,
        "size": 2,
        "status": 1,
        "mark": 0,
        "copyrightId": 0,
        "artist": {
          "id": 12531080,
          "name": "R!N/Gemie",
          "alias": [
            "坂本理沙"
          ],
          "albumSize": 19,
          "musicSize": 117,
          "picId": 109951163124213955,
          "picUrl": "https://p3.music.126.net/57YtLIar-Sy4YNT5Uh1Myg==/109951163124213955.jpg",
          "img1v1": 0,
          "img1v1Url": "https://p3.music.126.net/6y-UleORITEDbvrOLV0Q8A==/5639395138885805.jpg"
        }
      }
    ],
    "order": [
      "songs",
      "albums"
    ]
  }
}
```
</details>

## `search.suggest.legacy.mobile()`

<!--
```TOML ncm
summary = "获取旧版移动端搜索建议"
path = "/api/search/suggest/keyword"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/suggest/legacy/mobile"
http.method = "GET"

[params.keyword]
wire = "s"
default = ""

[response]
model = "SearchSuggestLegacyData"
payload = "top"
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<SearchSuggestLegacyData>`

获取旧版移动端搜索建议，对应 api-enhanced 的 `/search/suggest?type=mobile`。本项目的本地路由为 `/search/suggest/legacy/mobile`。

<details>
<summary>Example: 旧版移动端建议</summary>

```json
{
  "code": 200,
  "result": {
    "allMatch": [
      {
        "alg": "alg_suggest_other_Consume;Song;Album___{}",
        "feature": "",
        "keyword": "奔向刹那之后",
        "lastKeyword": "",
        "type": 1
      },
      {
        "alg": "alg_suggest_other_Song+Artist___{}",
        "feature": "",
        "keyword": "奔向刹那之后 网易阴阳师手游",
        "lastKeyword": "",
        "type": 1
      },
      {
        "alg": "alg_suggest_other_Song+Artist___{}",
        "feature": "",
        "keyword": "奔向刹那之后 R!N/Gemie",
        "lastKeyword": "",
        "type": 1
      }
    ]
  }
}
```
</details>

## `search.suggest.pc()`

<!--
```TOML ncm
summary = "获取桌面端搜索建议"
path = "/api/search/pc/suggest/keyword/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/suggest/pc"
http.method = "GET"

[params.keyword]
default = ""

[response]
model = "SearchSuggestKeywordData"
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<SearchSuggestKeywordData>`

获取桌面端搜索框的关键词建议。

<details>
<summary>Example: 桌面端搜索建议</summary>

```json
{
  "code": 200,
  "data": {
    "demote": false,
    "recTitle": "相关搜索",
    "recs": [],
    "suggests": [
      {
        "keyword": "奔向刹那之后",
        "alg": "alg_suggest_phone_Song;Album;Consume___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      },
      {
        "keyword": "奔向刹那之后 网易阴阳师手游",
        "alg": "alg_suggest_phone_Song+Artist___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true},{\"text\":\" 网易阴阳师手游\",\"highLighted\":false}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      },
      {
        "keyword": "奔向刹那之后 R!N/Gemie",
        "alg": "alg_suggest_phone_Song+Artist___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true},{\"text\":\" R!N/Gemie\",\"highLighted\":false}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      }
    ]
  }
}
```
</details>

## `search.suggest.mobile()`

<!--
```TOML ncm
summary = "获取移动端搜索建议"
path = "/api/search/suggest/keyword/get"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/search/suggest/mobile"
http.method = "GET"

[params.keyword]
default = ""

[response]
model = "SearchSuggestKeywordData"
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<SearchSuggestKeywordData>`

获取移动端搜索框的联想结果，可包含歌曲卡片、联想词和高亮位置。

<details>
<summary>Example: 移动端搜索建议</summary>

```json
{
  "code": 200,
  "data": {
    "demote": false,
    "recTitle": "相关搜索",
    "recs": [],
    "suggests": [
      {
        "keyword": "奔向刹那之后",
        "alg": "alg_suggest_phone_Song;Album;Consume___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      },
      {
        "keyword": "奔向刹那之后 网易阴阳师手游",
        "alg": "alg_suggest_phone_Song+Artist___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true},{\"text\":\" 网易阴阳师手游\",\"highLighted\":false}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      },
      {
        "keyword": "奔向刹那之后 R!N/Gemie",
        "alg": "alg_suggest_phone_Song+Artist___{}",
        "bizQueryInfo": "null",
        "highLightInfo": "[{\"text\":\"奔向刹那之后\",\"highLighted\":true},{\"text\":\" R!N/Gemie\",\"highLighted\":false}]",
        "iconUrl": "https://p6.music.126.net/obj/wonDlsKUwrLClGjCm8Kx/78866569396/bc5b/b70d/d770/c64240b6fe6b80c7e91f29734c12c258.png",
        "resourceId": ""
      }
    ]
  }
}
```
</details>
