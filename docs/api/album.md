# album

专辑动态信息及当前账号收藏的专辑。

## `album.detail.dynamic()`

<!--
```TOML ncm
summary = "获取专辑动态信息"
path = "/api/album/detail/dynamic"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/detail/dynamic"
http.method = "GET"

[params.album_id]
wire = "id"

[response]
model = "AlbumDynamicInfo"
payload = "top"
```
-->

* `album_id` `number` - 专辑 id。

**Returns** `Promise<AlbumDynamicInfo>`

获取专辑动态信息。

<details>
<summary>Example: 专辑动态信息</summary>

```json
{
  "code": 200,
  "albumGameInfo": null,
  "isSub": false,
  "likedCount": 0,
  "shareCount": 10,
  "subCount": 99,
  "subTime": 0
}
```
</details>

## `album.sublist()`

<!--
```TOML ncm
summary = "获取收藏专辑列表"
path = "/api/album/sublist"
envelope = "weapi"
platforms = ["pc"]
auth = "authenticated"
http.route = "/album/sublist"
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

获取当前登录用户收藏的专辑。

## `album.detail()`

<!--
```TOML ncm
summary = "数字专辑详情"
path = "/api/vipmall/albumproduct/detail"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/detail"
http.method = "GET"

[params.album_id]
wire = "id"
```
-->

* `album_id` `number` - 专辑 id。

**Returns** `Promise<unknown>`

数字专辑详情。

## `album.list()`

<!--
```TOML ncm
summary = "数字专辑-新碟上架"
path = "/api/vipmall/albumproduct/list"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/list"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.area]
default = "ALL"
default_on_falsy = true

[response]
model = "AlbumProductsData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `area` `string` (optional) - 地区分类，默认 `ALL`；传入空串时使用默认值。
* `type` `string` - 类型。

**Returns** `Promise<AlbumProductsData>`

数字专辑-新碟上架。

<details>
<summary>Example: 数字专辑商品列表</summary>

```json
{
  "code": 200,
  "products": [
    {
      "albumId": 408029595,
      "albumName": "SHOCK",
      "albumType": 1,
      "area": 16,
      "artistName": "TREASURE",
      "coverUrl": "http://p4.music.126.net/eqepuN_3QJoj7EQy01ogeQ==/109951174398483292.jpg",
      "newAlbum": true,
      "price": 4,
      "productId": 0,
      "pubTime": 1796227200692,
      "saleNum": 378,
      "saleType": 0,
      "status": 0
    }
  ]
}
```
</details>

## `album.list.style()`

<!--
```TOML ncm
summary = "数字专辑-语种风格馆"
path = "/api/vipmall/appalbum/album/style"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/list/style"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 10
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.area]
default = "Z_H"
default_on_falsy = true

[response]
model = "AlbumStyleProductsData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `10`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `area` `string` (optional) - 地区分类，默认 `Z_H`；传入空串时使用默认值。

**Returns** `Promise<AlbumStyleProductsData>`

数字专辑-语种风格馆。

<details>
<summary>Example: 语种风格馆数字专辑列表</summary>

```json
{
  "code": 200,
  "albumProducts": [
    {
      "albumId": 409231106,
      "albumName": "OVERTONE",
      "artistName": "曹恩齐",
      "artistNames": [
        "曹恩齐"
      ],
      "bought": false,
      "coverUrl": "https://p3.music.126.net/ND08-FMUclUAhpA4aq0G3Q==/109951174265080918.jpg",
      "price": 12,
      "saleDisplayType": 0,
      "sales": 2260,
      "type": 1
    }
  ]
}
```
</details>

## `album.new()`

<!--
```TOML ncm
summary = "全部新碟"
path = "/api/album/new"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/new"
http.method = "GET"

[fixed_params]
total = true

[params.limit]
wire_type = "integer"
default = 30
default_on_falsy = true

[params.offset]
wire_type = "integer"
default = 0
default_on_falsy = true

[params.area]
default = "ALL"
default_on_falsy = true

[response]
model = "AlbumReleasesData"
payload = "top"
```
-->

* `limit` `number` (optional) - 返回数量，默认 `30`；传入数值 `0` 时使用默认值。
* `offset` `number` (optional) - 分页偏移量，默认 `0`；传入数值 `0` 时使用默认值。
* `area` `string` (optional) - 地区分类，默认 `ALL`；传入空串时使用默认值。

**Returns** `Promise<AlbumReleasesData>`

全部新碟。

<details>
<summary>Example: 全部新碟</summary>

```json
{
  "code": 200,
  "albums": [
    {
      "id": 414654350,
      "name": "风华",
      "artist": {
        "id": 59655434,
        "name": "洛天依",
        "alias": []
      },
      "artists": [
        {
          "id": 59655434,
          "name": "洛天依",
          "alias": []
        }
      ],
      "blurPicUrl": "https://p4.music.126.net/IN3QCX2aiXnQiTLD1gFQdg==/109951174429568438.jpg",
      "picUrl": "https://p4.music.126.net/IN3QCX2aiXnQiTLD1gFQdg==/109951174429568438.jpg",
      "publishTime": 1798732800000,
      "size": 1,
      "type": "Single"
    }
  ],
  "total": 500
}
```
</details>

## `album.newest()`

<!--
```TOML ncm
summary = "最新专辑"
path = "/api/discovery/newAlbum"
envelope = "weapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/newest"
http.method = "GET"

[response]
model = "AlbumReleasesData"
payload = "top"
```
-->

**Returns** `Promise<AlbumReleasesData>`

最新专辑。

<details>
<summary>Example: 最新专辑</summary>

```json
{
  "code": 200,
  "albums": [
    {
      "id": 414468692,
      "name": "女也 2",
      "artist": {
        "id": 7063,
        "name": "黄丽玲",
        "alias": [
          "A-Lin"
        ]
      },
      "artists": [
        {
          "id": 7063,
          "name": "黄丽玲",
          "alias": []
        }
      ],
      "blurPicUrl": "https://p3.music.126.net/r-rGINwPbXzFTL_0ldsHjA==/109951174424537078.jpg",
      "picUrl": "https://p3.music.126.net/r-rGINwPbXzFTL_0ldsHjA==/109951174424537078.jpg",
      "publishTime": 1796832000000,
      "size": 4,
      "type": "EP"
    }
  ]
}
```
</details>

## `album.privilege()`

<!--
```TOML ncm
summary = "获取专辑歌曲的音质"
path = "/api/album/privilege"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/album/privilege"
http.method = "GET"

[params.album_id]
wire = "id"

[response]
model = "Privilege"
list = true
```
-->

* `album_id` `number` - 专辑 id。

**Returns** `Promise<Privilege[]>`

获取专辑歌曲的音质。

<details>
<summary>Example: 专辑歌曲音质</summary>

```json
{
  "code": 200,
  "data": [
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
    }
  ]
}
```
</details>
