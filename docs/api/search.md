# search

接受关键词的 Rust 搜索接口统一使用 `keyword`。api-enhanced 的普通搜索、云搜索、多重匹配和旧版搜索建议使用参数名 `keywords`。歌词搜索、分页单曲搜索和新版移动端建议同时接受 `keyword` 和 `keywords`，优先使用非空的 `keyword`。

分页参数接收整数。省略 `limit` 或传入数值 `0` 都使用默认页大小。api-enhanced 模块通过 HTTP 收到非空字符串 `"0"` 时会原样发送。

Rust 搜索 builder 的 `execute()` 返回 `ApiResponse<serde_json::Value>`。`into_result()` 校验业务码后返回 `data` 或 `result`，两者都有内容时优先返回 `data`。成功响应同时省略这两个键且含有其他业务字段时，载荷是由这些顶层业务字段组成的对象。FFI 搜索方法返回业务载荷的 JSON 字符串。需要连同业务码读取完整 JSON 时，可从 Rust `execute_raw()` 返回值的 `json` 字段读取。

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
```
-->

* `keyword` `string` - 关键词
* `search_type` `string` - 搜索资源类型，单曲传 `SearchType::Song`。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<unknown>`

按资源类型搜索单曲、专辑、歌手、歌单、用户、MV、歌词、电台、视频或综合结果。声音搜索使用 `search.voice()`。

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
```
-->

* `keyword` `string` - 搜索关键词。
* `search_type` `string` (optional) - 搜索类型，默认 `1`（单曲）。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<unknown>`

云搜索使用 `SearchType` 中的资源类别，默认查询单曲。单曲列表位于业务载荷的 `songs` 字段，其他类别使用各自的结果字段。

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
```
-->

* `keyword` `string` - 声音搜索关键词。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<unknown>`

搜索声音，对应 api-enhanced 的 `/search?type=2000`。本项目通过独立入口 `search.voice()` 与本地路由 `/search/voice` 提供该查询。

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
```
-->

**Returns** `Promise<unknown>`

获取搜索框的默认关键词。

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
```
-->

**Returns** `Promise<unknown>`

获取热门搜索关键词的简表。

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
```
-->

**Returns** `Promise<unknown>`

获取热搜榜及各关键词的热度信息。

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
```
-->

* `keyword` `string` (optional) - 搜索关键词，默认空字符串。
* `search_type` `number` (optional) - 搜索类型，省略或传入 `0` 时使用 `1`。

**Returns** `Promise<unknown>`

获取与关键词匹配的多种资源。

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
```
-->

* `keyword` `string` (optional) - 要匹配的歌词片段，默认空字符串。
* `limit` `number` (optional) - 每页结果数，省略或传入 `0` 时使用 `30`。
* `offset` `number` (optional) - 跳过的结果数，默认 `0`。

**Returns** `Promise<unknown>`

按歌词片段搜索歌曲。`resources` 中包含匹配的歌词行和歌曲信息。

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
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<unknown>`

获取旧版搜索建议，可包含单曲、歌手和歌单。对应 api-enhanced 的 `/search/suggest` 默认分支。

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
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<unknown>`

获取旧版移动端搜索建议，对应 api-enhanced 的 `/search/suggest?type=mobile`。本项目的本地路由为 `/search/suggest/legacy/mobile`。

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
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<unknown>`

获取桌面端搜索框的关键词建议。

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
```
-->

* `keyword` `string` (optional) - 搜索框中已输入的内容，默认空字符串。

**Returns** `Promise<unknown>`

获取移动端搜索框的联想结果，可包含歌曲卡片、联想词和高亮位置。
