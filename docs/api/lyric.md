# lyric

## `lyric.get()`

<!--
```TOML ncm
summary = "获取歌词"
path = "/api/song/lyric"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/lyric/get"
http.method = "GET"

[fixed_params]
tv = -1
lv = -1
rv = -1
kv = -1
_nmclfl = 1

[response]
model = "LyricData"
payload = "top"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<LyricData>`

获取歌词。

<details>
<summary>Example: 歌词响应</summary>

```json
{
  "code": 200,
  "briefDesc": null,
  "lrc": {
    "lyric": "[00:00.00]暂无歌词",
    "version": 1
  },
  "needDesc": true,
  "qfy": false,
  "sfy": false,
  "sgc": false,
  "uncollected": true
}
```
</details>

## `lyric.new()`

<!--
```TOML ncm
summary = "获取新版歌词（含逐字歌词）"
path = "/api/song/lyric/v1"
envelope = "eapi"
platforms = ["pc"]
auth = "unknown"
http.route = "/lyric/new"
http.method = "GET"

[fixed_params]
cp = false
tv = 0
lv = 0
rv = 0
kv = 0
yv = 0
ytv = 0
yrv = 0

[response]
model = "LyricData"
payload = "top"
```
-->

* `id` `number` - 查询条件。

**Returns** `Promise<LyricData>`

获取新版歌词（含逐字歌词）。

<details>
<summary>Example: 新版歌词响应</summary>

```json
{
  "code": 200,
  "briefDesc": null,
  "lrc": {
    "lyric": "[00:00.00]暂无歌词",
    "version": 1
  },
  "needDesc": true,
  "qfy": false,
  "sfy": false,
  "sgc": false,
  "uncollected": true
}
```
</details>
