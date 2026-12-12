# `LyricSearchResource`

一条歌词匹配结果。

<!--
```TOML ncm
[fields.highlight_text]
wire = "highlightText"

[fields.matched_lyric]
wire = "matchedLyric"
```
-->

* `highlight_text` `string` (optional) - 高亮词
* `lyric` `string` (optional) - 完整歌词
* `matched_lyric` `string` (optional) - 命中的歌词片段
* `song` `Song` (optional) - 对应歌曲
