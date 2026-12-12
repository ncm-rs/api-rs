# FFI（实验性）

`ncm-ffi` 提供由文档生成的类型化异步 facade：API 方法导出为 Python `await`、Kotlin `suspend`、Swift `async`。HTTP 栈仍用 reqwest + Tokio，由 UniFFI 的 `async_runtime = "tokio"` 桥接；`NcmClient` 不持有 runtime。绑定不提交进仓库，由生成器产出。

```bash
cargo build -p ncm-ffi
cargo run -p ncm-ffi --bin uniffi-bindgen -- generate \
    --library target/debug/libncm_ffi.so --language python --out-dir bindings/python
cp target/debug/libncm_ffi.so bindings/python/
python3 tests/python/smoke_test.py
```

Windows 使用 `target/debug/ncm_ffi.dll`，macOS 使用 `target/debug/libncm_ffi.dylib`。将对应的库复制到 `bindings/python`，再用本机的 Python 运行测试。

```python
import asyncio
import ncm_ffi

async def main():
    client = ncm_ffi.NcmClient("pc")
    session = client.new_session()
    await client.ensure_anonymous(session)

    items = await client.song_url(
        session, ncm_ffi.SongUrlArgs(id=[33894312], br=None)
    )
    print(items[0].url)

    saved = session.to_json()
    restored = ncm_ffi.NcmSession.from_json(saved)
    items = await client.song_url(
        restored, ncm_ffi.SongUrlArgs(id=[33894312], br=None)
    )

    login_session = client.new_session()
    await client.login_cellphone_password(
        login_session, "13800000000", "your-password"
    )
    saved_login = login_session.to_json()

asyncio.run(main())
```

登录 flow 接收明文密码并在请求前计算 MD5。短信验证码可使用 `login_cellphone_captcha`，邮箱可使用 `login_email`。登录返回的 Cookie 保存在传入的 `NcmSession` 中。

FFI 的 enums、Args、响应模型、typed 方法和 `_raw` 变体由 `ncm-gen` 生成；手写部分只剩 client、session、transport、flow 和错误映射。

每个 API 都有一个 `_raw` 变体，返回 `FfiRawResponse`：

```python
raw = await client.song_url_raw(
    session, ncm_ffi.SongUrlArgs(ids=[33894312], br=None)
)
print(raw.status, raw.headers, len(raw.body), raw.json, raw.location)
```

`NcmClient` 只管配置，`NcmSession` 才是身份。一个 client 可以创建任意多个 session，宿主可以把同一个 session 并发传给多个调用；不同 session 完全独立。`NcmSession` 的 `to_json` / `replace_json` / `from_json` 仍是同步方法。

## 自定义 Transport

宿主可以用 `FfiTransport` 替换内置 reqwest：

```python
class HostTransport(ncm_ffi.FfiTransport):
    async def execute(self, request):
        # request.method / url / headers / body
        # return ncm_ffi.FfiResponse(status=..., headers=..., body=...)
        ...

# 让 async transport 回调能在 asyncio 事件循环上运行
ncm_ffi.uniffi_set_default_event_loop(asyncio.get_running_loop())

client = ncm_ffi.NcmClient.with_transport("pc", HostTransport())
```

实现必须遵守 `ncm_core::Transport` 的契约：

- 原样发送请求，不合并 cookie、不跟随重定向、不自动解压、不重试；
- 返回状态码、响应头和原始 body；
- 用 header 列表而不是 map，保留重复的 `Set-Cookie`；
- 实现必须线程安全，因为同一个 client 可能被并发调用。

`with_base_url_and_transport` 可以在测试或代理场景下同时指定 origin。FFI 面是精选的，且仍是 pre-1.0，尚未覆盖全部接口。
