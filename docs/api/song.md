# song

歌曲详情、播放与下载地址、音质信息、动态封面和百科摘要。

## `song.detail()`

<!--
```TOML ncm
summary = "批量获取歌曲详情"
path = "/api/v3/song/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/detail"
http.method = "GET"

[params.ids]
wire = "c"
encoding = "json_object_array:id"

[response]
model = "SongDetailData"
payload = "top"
```
-->

* `ids` `number[]` - 音乐 id，每次查询建议不超过 1000 首。

**Returns** `Promise<SongDetailData>`

按 id 批量查询歌曲详情。返回对象保留同级的 `songs` 和 `privileges` 字段，分别包含歌曲详情和播放权限。

<details>
<summary>Example: 歌曲详情</summary>

```json
{
  "code": 200,
  "songs": [
    {
      "id": 3445943822,
      "name": "奔向刹那之后（刹那のその先へ）",
      "mainTitle": "奔向刹那之后（刹那のその先へ）",
      "additionalTitle": "《阴阳师》十周年印象曲",
      "ar": [
        {
          "alias": [],
          "id": 12531080,
          "name": "R!N/Gemie",
          "tns": []
        },
        {
          "alias": [],
          "id": 36058808,
          "name": "网易阴阳师手游",
          "tns": []
        }
      ],
      "al": {
        "id": 402981386,
        "name": "奔向刹那之后（刹那のその先へ）",
        "pic": 109951174082495840,
        "picUrl": "https://p3.music.126.net/eHXWF4eAUii1bxAfYL35GA==/109951174082495840.jpg",
        "pic_str": "109951174082495840",
        "tns": []
      },
      "alia": [],
      "dt": 210285,
      "fee": 8,
      "mv": 0,
      "cd": "01",
      "no": 1,
      "publishTime": 0,
      "mark": 17717002240,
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
  ],
  "privileges": [
    {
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
          "chargeMessage": null,
          "chargeType": 0,
          "chargeUrl": null,
          "rate": 128000
        },
        {
          "chargeMessage": null,
          "chargeType": 0,
          "chargeUrl": null,
          "rate": 192000
        },
        {
          "chargeMessage": null,
          "chargeType": 0,
          "chargeUrl": null,
          "rate": 320000
        },
        {
          "chargeMessage": null,
          "chargeType": 1,
          "chargeUrl": null,
          "rate": 999000
        },
        {
          "chargeMessage": null,
          "chargeType": 1,
          "chargeUrl": null,
          "rate": 1999000
        }
      ],
      "freeTrialPrivilege": {
        "cannotListenReason": null,
        "freeLimitTagType": null,
        "listenType": null,
        "playReason": null,
        "resConsumable": false,
        "userConsumable": false
      }
    }
  ]
}
```
</details>

## `song.url()`

<!--
```TOML ncm
summary = "按码率获取播放地址"
path = "/api/song/enhance/player/url"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.method = "GET"

[params.ids]
wire = "ids"
encoding = "json_array"

[params.br]
wire_type = "integer"
default = 999000

[response]
model = "SongUrlItem"
list = true
sort_by_requested_ids = "ids"
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `br` `number` (optional) - 码率，默认 `999000`。

**Returns** `Promise<SongUrlItem[]>`

按码率获取播放地址，结果按请求中的歌曲 id 顺序返回。

## `song.url.v1()`

<!--
```TOML ncm
summary = "按音质获取播放地址"
path = "/api/song/enhance/player/url/v1"
envelope = "xeapi"
platforms = ["android"]
auth = "anonymous"
http.method = "GET"

[params.ids]
encoding = "json_array"

[params.level]
ty = "enum:Level"

[params.immerse_type]
wire = "immerseType"
ty = "enum:ImmerseType"
default = "c51"
only_when = { param = "level", equals = "sky" }

[params.encode_type]
wire = "encodeType"
default = "flac"
override_when = { param = "level", equals = "vivid", value = "mp3" }

[response]
model = "SongUrlItem"
list = true
```
-->

* `ids` `number[]` - 音乐 id，可传多个。
* `level` `string` - 音质等级：`standard`、`exhigh`、`lossless`、`hires`、`jyeffect`、`dolby`、`vivid`、`jymaster`、`sky`。
* `immerse_type` `string` (optional) - `level=sky` 时使用的空间音频类型，默认 `c51`。其他音质不发送此参数。
* `encode_type` `string` (optional) - 编码类型，默认 `flac`；`level=vivid` 时强制使用 `mp3`。

**Returns** `Promise<SongUrlItem[]>`

按音质等级获取播放地址。

<details>
<summary>Example: 按音质播放地址</summary>

```json
{
  "code": 200,
  "data": [
    {
      "accompany": null,
      "auEff": null,
      "beatType": 0,
      "br": 128000,
      "canExtend": false,
      "channelLayout": null,
      "closedGain": -6.0,
      "closedPeak": 0.9843,
      "code": 200,
      "effectTypes": null,
      "encodeType": "mp3",
      "expi": 1200,
      "fee": 8,
      "flag": 4165632,
      "freeTimeTrialPrivilege": {
        "remainTime": 0,
        "resConsumable": false,
        "type": 0,
        "userConsumable": false
      },
      "freeTrialInfo": null,
      "freeTrialPrivilege": {
        "cannotListenReason": null,
        "freeLimitTagType": null,
        "listenType": null,
        "playReason": null,
        "resConsumable": false,
        "userConsumable": false
      },
      "gain": -9.8765,
      "id": 3445943822,
      "immerseType": null,
      "level": "standard",
      "levelConfuse": null,
      "md5": "f8eeccd3f4806e908b16b106f1f1924e",
      "message": null,
      "musicId": "17367884580",
      "payed": 0,
      "peak": 1.0,
      "podcastCtrp": null,
      "rightSource": 0,
      "size": 3365421,
      "sr": 48000,
      "time": 210285,
      "type": "mp3",
      "uf": null,
      "url": "http://m801.music.126.net/20261211211707/ae0de74fb2035466fa8a3f4e88ca6fef/jdymusic/obj/wo3DlMOGwrbDjj7DisKw/83508314423/3ce7/8bb5/71b0/f8eeccd3f4806e908b16b106f1f1924e.mp3?vuutv=4cYDWqDcbECMkvL7qX1IGNLtz3Lujzln/NF2u08qchexP1h8Ipb+RoTpCIYS+7cj0hAqFEHyU3JQ4Ou2ZyE599qEcxUdeMJ0t7PG0geGXybXCjmIT/mr7np+8sFon41OwWdWIZeGwVaKRvSMdWrCOdh0mx9N4AbC3dncIIF/XW0=",
      "urlSource": 0,
      "vividType": null
    }
  ]
}
```

</details>

## `song.download.url()`

<!--
```TOML ncm
summary = "获取歌曲下载地址"
path = "/api/song/enhance/download/url/v1"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.method = "GET"
platform_override_when = { param = "level", equals = "vivid", value = "android" }
user_agent_override_when = { param = "level", equals = "vivid", value = "NeteaseMusic 9.0.90/5038 (iPhone; iOS 16.2; zh_CN)" }
cookie_overrides_when = { param = "level", equals = "vivid", values = { os = "android", appver = "9.5.61" } }

[fixed_params]
immerseType = "c51"

[params.song_id]
wire = "id"

[params.level]
ty = "enum:Level"

[response]
model = "SongUrlItem"
list = false
```
-->

* `song_id` `number` - 音乐 id，只允许单个。
* `level` `string` - 音质等级。`vivid` 会覆盖请求 Cookie 中的 `os=android`、`appver=9.5.61`，并使用上游 EAPI User-Agent。
**Returns** `Promise<SongUrlItem>`

获取单曲下载地址。

## `song.music.detail()`

<!--
```TOML ncm
summary = "获取歌曲音频信息"
path = "/api/song/music/detail/get"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/music/detail"
http.method = "GET"

[params.song_id]
wire = "songId"

[response]
model = "SongMusicDetailData"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<SongMusicDetailData>`

获取指定歌曲各音质对应的音频文件信息。`h`、`sq`、`hr` 等字段可能为 `null`。

<details>
<summary>Example: 音频信息</summary>

```json
{
  "code": 200,
  "data": {
    "songId": 3445943822,
    "h": {
      "br": 320000,
      "fid": 0,
      "size": 8413485,
      "sr": 48000
    },
    "hr": {
      "br": 1791779,
      "fid": 0,
      "size": 47102081,
      "sr": 48000
    },
    "je": {
      "br": 3056720,
      "fid": 0,
      "size": 80356366,
      "sr": 96000
    },
    "jm": {
      "br": 5200949,
      "fid": 0,
      "size": 136718941,
      "sr": 192000
    },
    "l": {
      "br": 128000,
      "fid": 0,
      "size": 3365421,
      "sr": 48000
    },
    "m": {
      "br": 192000,
      "fid": 0,
      "size": 5048109,
      "sr": 48000
    },
    "sq": {
      "br": 1027175,
      "fid": 0,
      "size": 27003912,
      "sr": 48000
    },
    "sk": {
      "br": 992763,
      "fid": 0,
      "size": 26099370,
      "sr": 44100,
      "it": "ste2"
    },
    "vi": {
      "br": 832042,
      "fid": 0,
      "size": 21871043,
      "sr": 44100,
      "it": "vi"
    },
    "sks": [
      {
        "br": 661559,
        "fid": 0,
        "size": 17399922,
        "sr": 44100,
        "it": "aac2"
      },
      {
        "br": 992763,
        "fid": 0,
        "size": 26099370,
        "sr": 44100,
        "it": "ste2"
      },
      {
        "br": 1793297,
        "fid": 0,
        "size": 47146385,
        "sr": 48000,
        "it": "ste3"
      },
      {
        "br": 768068,
        "fid": 0,
        "size": 20233737,
        "sr": 48000,
        "it": "c513"
      },
      {
        "br": 2373420,
        "fid": 0,
        "size": 62390920,
        "sr": 44100,
        "it": "c512"
      }
    ],
    "vis": [
      {
        "br": 832042,
        "fid": 0,
        "size": 21871043,
        "sr": 44100,
        "it": "vi"
      },
      {
        "br": 832042,
        "fid": 0,
        "size": 21871043,
        "sr": 44100,
        "it": "vi2"
      },
      {
        "br": 1798050,
        "fid": 0,
        "size": 47271309,
        "sr": 48000,
        "it": "bi2"
      }
    ]
  }
}
```
</details>

## `song.dynamic.cover()`

<!--
```TOML ncm
summary = "获取歌曲动态封面"
path = "/api/songplay/dynamic-cover"
envelope = "eapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/song/dynamic/cover"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

登录后获取指定歌曲的动态封面。Rust 调用方使用 `into_optional_result()`，有封面时得到 `Some`，成功且载荷为空时得到 `None`，登录失效时得到 `Error::AuthRequired`。

## `song.wiki.summary()`

<!--
```TOML ncm
summary = "获取歌曲百科摘要"
path = "/api/song/play/about/block/page"
envelope = "eapi"
platforms = ["pc"]
auth = "anonymous"
http.route = "/song/wiki/summary"
http.method = "GET"

[params.song_id]
wire = "songId"

[response]
model = "SongWikiSummaryData"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<SongWikiSummaryData>`

获取指定歌曲的音乐百科摘要。返回对象的 `blocks` 列出本页内容。

<details>
<summary>Example: 百科摘要</summary>

```json
{
  "code": 200,
  "data": {
    "blocks": [
      {
        "id": "35999e58003240d3bff559b6bc1da946",
        "code": "SONG_PLAY_ABOUT_MUSIC_MEMORY",
        "channel": "SONG_PLAY_ABOUT_TAB_SIM_CHANNEL",
        "showType": "MUSIC_MEMORY_MULTI_TWO_GRID",
        "position": "5",
        "hasMore": false,
        "hideTitle": false,
        "canRefresh": false,
        "alg": ""
      },
      {
        "id": "71ddb6daff6944faba539d5a7addff3c",
        "code": "SONG_PLAY_ABOUT_SONG_BASIC",
        "channel": "SONG_PLAY_ABOUT_TAB_BASIC_CHANNEL",
        "showType": "SONG_PLAY_ABOUT_TAB_SONG_BASIC",
        "position": "10",
        "hasMore": false,
        "hideTitle": false,
        "canRefresh": false,
        "alg": ""
      }
    ],
    "cursor": "{\"SONG_PLAY_ABOUT_TAB_SIM_CHANNEL\":\"{\\\"blockCodes\\\":[\\\"SONG_PLAY_ABOUT_MUSIC_SONG_GRADE\\\",\\\"SONG_PLAY_ABOUT_MUSIC_MEMORY\\\",\\\"SONG_PLAY_ABOUT_SIMILAR_SONG\\\",\\\"SONG_PLAY_ABOUT_RELATED_PLAYLIST\\\"],\\\"offset\\\":4}\",\"SONG_PLAY_ABOUT_TAB_BASIC_CHANNEL\":\"{\\\"blockCodes\\\":[\\\"SONG_PLAY_ABOUT_SONG_BASIC\\\"],\\\"offset\\\":1}\"}",
    "hasMore": false
  }
}
```
</details>

## `song.downlist()`

<!--
```TOML ncm
summary = "会员下载歌曲记录"
path = "/api/member/song/downlist"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/song/downlist"
http.method = "GET"

[fixed_params]
total = "true"

[params.limit]
default = "20"
default_on_falsy = true

[params.offset]
default = "0"
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

会员下载歌曲记录。

## `song.monthdownlist()`

<!--
```TOML ncm
summary = "会员本月下载歌曲记录"
path = "/api/member/song/monthdownlist"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/song/monthdownlist"
http.method = "GET"

[fixed_params]
total = "true"

[params.limit]
default = "20"
default_on_falsy = true

[params.offset]
default = "0"
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

会员本月下载歌曲记录。

## `song.purchased()`

<!--
```TOML ncm
summary = "已购单曲"
path = "/api/single/mybought/song/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/song/purchased"
http.method = "GET"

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

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

已购单曲。

## `song.red.count()`

<!--
```TOML ncm
summary = "歌曲红心数量"
path = "/api/song/red/count"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/song/red/count"
http.method = "GET"

[params.song_id]
wire = "songId"
```
-->

* `song_id` `number` - 歌曲 id。

**Returns** `Promise<unknown>`

歌曲红心数量。

## `song.singledownlist()`

<!--
```TOML ncm
summary = "已购买单曲"
path = "/api/member/song/singledownlist"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/song/singledownlist"
http.method = "GET"

[fixed_params]
total = "true"

[params.limit]
default = "20"
default_on_falsy = true

[params.offset]
default = "0"
default_on_falsy = true
```
-->

* `limit` `number` (optional) - 返回数量，默认 `20`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<unknown>`

已购买单曲。
