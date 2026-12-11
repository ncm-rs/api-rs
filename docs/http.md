# HTTP 服务

`ncm-http` 把接口暴露成普通 HTTP 路由，适合本地调试、代理，或给非 Rust 客户端使用。

## 调用

每个接口只有一个方法，具体路径和方法以 API 文档或 OpenAPI 为准。方法不匹配返回 `405`。

- `GET`：参数放在 query string；
- `POST`：参数放在 JSON body 或 `application/x-www-form-urlencoded`；
- 查询串和表单支持重复键，例如 `ids=1&ids=2`；
- 未知参数返回 `400`，缺少必填参数返回 `400`。

```bash
curl 'http://127.0.0.1:3000/search?keyword=海阔天空&search_type=1'
curl 'http://127.0.0.1:3000/api/song/enhance/player/url?ids=33894312&br=320000'

curl -X POST 'http://127.0.0.1:3000/comment/add' \
  -H 'content-type: application/json' \
  -d '{"resource_type":0,"resource_id":33894312,"content":"hello"}'
```

上游业务成功和业务错误都返回 HTTP 200，区别在 JSON 的 `code` 字段。服务不做
`body.code` 到 HTTP status 的映射。

本地参数或传输错误返回：

```json
{"code": 400, "msg": "..."}
```

## 身份与转发

- 允许每个请求通过 `Cookie: MUSIC_U=...; MUSIC_A=...` 指定身份；
- 也接受 `MUSIC_U` / `MUSIC_A` 请求头；
- 不同身份使用独立的 session 缓存，不会互相覆盖 cookie；
- 没有身份 header 时使用 `--session` 或启动时生成的默认会话；
- `X-Forwarded-For` 和 `X-Real-IP` 会原样转发给上游，其他 header 不转发。

```bash
curl 'http://127.0.0.1:3000/search?keyword=海阔天空&search_type=1' \
  -H 'Cookie: MUSIC_U=...' \
  -H 'X-Forwarded-For: 203.0.113.10' \
  -H 'X-Real-IP: 203.0.113.10'
```

这些 header 由调用方控制，服务默认只监听 localhost。不要在没有额外鉴权的情况下暴露到公网。

## 启动

```bash
cargo run -p ncm-http -- --bind 127.0.0.1:3000
```

可选参数：

- `--session PATH`：读取导出的会话，复用身份；
- `--base-url ORIGIN`：指向代理或测试服务；
- `--bind ADDR`：监听地址，默认 `127.0.0.1:3000`。

## 本地 Scalar

`ncm-http` 有一个 dev-only 的 Scalar reference，release 构建不会包含：

```bash
just http-dev
# 打开 http://127.0.0.1:3000/api/reference
```

它和 API 同源，可以直接用 Test Request 发请求。生产构建默认不带这个路由和依赖。

## 当前边界

- 不会自动匿名注册；需要身份时用 `--session`；
- 需要易盾的接口在没有 provider 时会返回 `502`；
- 没有 CORS、鉴权、限流和健康检查；
- 不支持 path 参数。
