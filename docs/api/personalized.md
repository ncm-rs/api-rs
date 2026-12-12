# personalized

## `personalized.get()`

<!--
```TOML ncm
summary = "推荐歌单"
path = "/api/personalized/playlist"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/get"
http.method = "GET"

[fixed_params]
total = true
n = 1000

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[response]
model = "PersonalizedPlaylistData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。

**Returns** `Promise<PersonalizedPlaylistData>`

推荐歌单。

<details>
<summary>Example: 推荐歌单</summary>

```json
{
  "code": 200,
  "category": 0,
  "hasTaste": false,
  "result": [
    {
      "id": 7435354236,
      "alg": "byplaylist_play_ol_swing",
      "canDislike": true,
      "copywriter": "",
      "highQuality": false,
      "name": "小众爵士乐 | 瞬间撩到你的纯音乐",
      "picUrl": "https://p4.music.126.net/c6gKCZKuP_z6LmrtPoSHnA==/109951167417723075.jpg",
      "playCount": 1358506,
      "trackCount": 213,
      "trackNumberUpdateTime": 1756781352915,
      "type": 0
    }
  ]
}
```
</details>

## `personalized.djprogram()`

<!--
```TOML ncm
summary = "推荐电台"
path = "/api/personalized/djprogram"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/djprogram"
http.method = "GET"

[response]
model = "PersonalizedDjProgramData"
payload = "top"
```
-->

**Returns** `Promise<PersonalizedDjProgramData>`

推荐电台。

<details>
<summary>Example: 推荐电台节目</summary>

```json
{
  "code": 200,
  "category": 4,
  "result": [
    {
      "id": 3735709681,
      "alg": "featured",
      "canDislike": false,
      "copywriter": "编辑推荐：黑猫侦探社",
      "name": "华人的命也是命！梁杰财案背后的美国残酷真相（S4E28加更）",
      "picUrl": "http://p4.music.126.net/LVnVy1fEbQHXgJPt5w3xEw==/109951172856311464.jpg",
      "trackNumberUpdateTime": null,
      "type": 1
    }
  ]
}
```
</details>

## `personalized.mv()`

<!--
```TOML ncm
summary = "推荐 MV"
path = "/api/personalized/mv"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/mv"
http.method = "GET"

[response]
model = "PersonalizedMvData"
payload = "top"
```
-->

**Returns** `Promise<PersonalizedMvData>`

推荐 MV。

<details>
<summary>Example: 推荐 MV</summary>

```json
{
  "code": 200,
  "category": 3,
  "result": [
    {
      "id": 10973299,
      "alg": "featured",
      "artistId": 12098023,
      "artistName": "孟美岐",
      "artists": [
        {
          "id": 12098023,
          "name": "孟美岐"
        }
      ],
      "canDislike": false,
      "copywriter": "编辑推荐：孟美岐全新个人EP主打歌《Mute》",
      "duration": 184000,
      "name": "Mute",
      "picUrl": "https://p3.music.126.net/T62FhTyq2Y-SY558NvME8g==/109951165498033031.jpg",
      "playCount": 3374434,
      "subed": false,
      "trackNumberUpdateTime": null,
      "type": 5
    }
  ]
}
```
</details>

## `personalized.newsong()`

<!--
```TOML ncm
summary = "推荐新歌"
path = "/api/personalized/newsong"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/newsong"
http.method = "GET"

[fixed_params]
type = "recommend"

[params.limit]
wire_type = "integer"
default = 10
default_on_falsy = true

[params.area_id]
wire = "areaId"
wire_type = "integer"
default = 0
default_on_falsy = true

[response]
model = "PersonalizedNewSongData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `area_id` `number` (optional) - 查询条件，默认 `0`；传入数值 `0` 时使用默认值。

**Returns** `Promise<PersonalizedNewSongData>`

推荐新歌。

<details>
<summary>Example: 推荐新歌</summary>

```json
{
  "code": 200,
  "category": 5,
  "result": [
    {
      "id": 3462903358,
      "alg": "server_doudi",
      "canDislike": false,
      "copywriter": null,
      "name": "成全",
      "picUrl": "http://p1.music.126.net/KEyTobXu64eE_5XKe1Wtsw==/109951174306188045.jpg",
      "song": {
        "id": 3462903358,
        "name": "成全",
        "privilege": {
          "id": 3462903358,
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
        "no": 1,
        "publishTime": 1795190400000,
        "mark": 0
      }
    }
  ]
}
```
</details>

## `personalized.privatecontent()`

<!--
```TOML ncm
summary = "独家放送"
path = "/api/personalized/privatecontent"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/privatecontent"
http.method = "GET"

[response]
model = "PrivateContentData"
payload = "top"
```
-->

**Returns** `Promise<PrivateContentData>`

独家放送。

<details>
<summary>Example: 独家放送</summary>

```json
{
  "code": 200,
  "name": "独家放送",
  "result": [
    {
      "id": 14514232,
      "alg": "featured",
      "copywriter": "《超级面对面》第254期 keshi：我的音乐永远新鲜",
      "name": "《超级面对面》第254期 keshi：我的音乐永远新鲜",
      "picUrl": "https://p4.music.126.net/ZfQoqzo0rTqe3sFKkDnGuw==/109951167211930348.jpg",
      "sPicUrl": "https://p4.music.126.net/xLa1qgy1Mu3wRXFZ3GNLiA==/109951167211942016.jpg",
      "type": 5,
      "url": ""
    }
  ]
}
```
</details>

## `personalized.privatecontent.list()`

<!--
```TOML ncm
summary = "独家放送列表"
path = "/api/v2/privatecontent/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/personalized/privatecontent/list"
http.method = "GET"

[fixed_params]
total = "true"

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.limit]
wire_type = "integer"
default = 60
default_on_falsy = true

[response]
model = "PrivateContentListData"
payload = "top"
```
-->

* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `limit` `number` (optional) - 返回数量，默认 `60`；传入数值 `0` 时使用默认值。

**Returns** `Promise<PrivateContentListData>`

独家放送列表。

<details>
<summary>Example: 独家放送分页列表</summary>

```json
{
  "code": 200,
  "more": true,
  "offset": 1,
  "result": [
    {
      "id": 14514232,
      "copywriter": "《超级面对面》第254期 keshi：我的音乐永远新鲜",
      "name": "《超级面对面》第254期 keshi：我的音乐永远新鲜",
      "picUrl": "https://p3.music.126.net/ZfQoqzo0rTqe3sFKkDnGuw==/109951167211930348.jpg",
      "sPicUrl": "https://p3.music.126.net/xLa1qgy1Mu3wRXFZ3GNLiA==/109951167211942016.jpg",
      "time": 1648546294107,
      "type": 5,
      "url": ""
    }
  ]
}
```
</details>
