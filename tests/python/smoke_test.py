#!/usr/bin/env python3
"""End-to-end smoke test: generated UniFFI bindings -> Rust pipeline -> local HTTP.

Requires the generated ncm_ffi.py and the native library on the Python path.
See the FFI instructions in the README.
"""

from __future__ import annotations

import asyncio
import json
import sys
import urllib.request
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
BINDINGS = REPO / "bindings" / "python"
sys.path.insert(0, str(BINDINGS))

import ncm_ffi  # noqa: E402


COMMENT_PATH = "/xeapi/resource/comments/add"
# xeapi response bodies are AES-128-ECB ciphertext with PKCS#7 padding.
COMMENT_REPLIES = (
    # {"code":200}
    bytes.fromhex("51b05e35c69b2f9ff4967735ded68881"),
    # {"code":200,"comment":{"id":17}}
    bytes.fromhex(
        "54bc03542836a3c4a54cec117d8a86f150fb8ad01051a21e8e62641bee698081"
        "6aa3b102fbe7296ab0db9ea5c46ad12b"
    ),
    # {"code":200,"data":{"id":18}}
    bytes.fromhex("dcc52b3013e9b66c038f8e027e580ece981f62137be09383885813d8a1874f5c"),
    # {"code":301,"msg":"need login"}
    bytes.fromhex("c529d4549ee481fdb24c00ef7531a4657edecc0a01a3519a67e915fa54a8e8ab"),
)
DYNAMIC_COVER_PATH = "/eapi/songplay/dynamic-cover"
DATA_ROUTES = {
    "/eapi/song/music/detail/get": (
        "song_music_detail",
        (ncm_ffi.SongMusicDetailArgs(song_id=9),),
    ),
    DYNAMIC_COVER_PATH: (
        "song_dynamic_cover",
        (ncm_ffi.SongDynamicCoverArgs(song_id=9),),
    ),
    "/eapi/song/play/about/block/page": (
        "song_wiki_summary",
        (ncm_ffi.SongWikiSummaryArgs(song_id=9),),
    ),
    "/eapi/playlist/catalogue": ("playlist_catlist", ()),
    "/weapi/playlist/hottags": ("playlist_hot", ()),
    "/weapi/user/level": ("user_level", ()),
}


class Handler(BaseHTTPRequestHandler):
    def do_POST(self) -> None:  # noqa: N802
        length = int(self.headers.get("Content-Length", "0"))
        payload = self.rfile.read(length)
        if self.path == COMMENT_PATH:
            assert payload.startswith(b"C=") and b"&S=" in payload and b"&R=" in payload
            assert self.headers.get("X-antiCheatToken") == "fixture"
            self.send_body(next(self.server.comment_replies), "application/octet-stream")
            return
        assert self.path.startswith(("/eapi/", "/weapi/")), self.path
        assert b"params=" in payload, payload[:80]

        if self.path == "/eapi/song/enhance/player/url":
            body = {
                "code": 200,
                "data": [
                    {
                        "id": 1,
                        "url": "http://cdn.example/a.mp3",
                        "br": 320000,
                        "size": 1024,
                        "fee": 0,
                        "level": "exhigh",
                        "encodeType": "flac",
                        "freeTrialInfo": None,
                    }
                ],
            }
        elif self.path == "/weapi/v3/song/detail":
            body = {
                "code": 200,
                "songs": [{"id": 9}, {"id": 4}, {"id": 9}],
                "privileges": [{"id": 4, "fee": 0}],
            }
        elif self.path == DYNAMIC_COVER_PATH:
            body = next(self.server.cover_replies)
        elif self.path in DATA_ROUTES:
            body = {"code": 200, "data": {"fixturePath": self.path}}
        elif self.path in ("/eapi/nuser/account/get", "/weapi/nuser/account/get"):
            body = {"code": 301, "msg": "need login"}
        else:
            body = {"code": 404, "msg": "not found"}

        self.send_body(json.dumps(body).encode(), "application/json")

    def send_body(self, raw: bytes, content_type: str) -> None:
        self.send_response(200)  # HTTP is always 200; body.code is the judge
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def log_message(self, *_args) -> None:
        pass


async def check_comment_add(client) -> None:
    state = json.loads(client.new_session().to_json())
    state["cookies"]["MUSIC_U"] = "fixture-user"
    state["xeapi"] = {
        "server_key": {"public_key": [7] * 32, "version": "fixture", "sk": "fixture"},
    }
    session = ncm_ffi.NcmSession.from_json(json.dumps(state).encode())
    args = ncm_ffi.CommentAddArgs(
        resource_type=2, resource_id=17, content="fixture", anti_cheat_token="fixture"
    )

    for expected in (None, {"comment": {"id": 17}}, {"id": 18}):
        value = await client.comment_add(session, args)
        assert isinstance(value, str) and json.loads(value) == expected, (value, expected)
    try:
        await client.comment_add(session, args)
    except ncm_ffi.FfiError.Api as error:
        assert error.code == 301, error
    else:
        raise AssertionError("expected FfiError.Api for a rejected comment")


async def main() -> None:
    server = HTTPServer(("127.0.0.1", 0), Handler)
    server.comment_replies = iter(COMMENT_REPLIES)
    server.cover_replies = iter((
        {"code": 200, "data": {"fixturePath": DYNAMIC_COVER_PATH}},
        {"code": 200, "data": None},
        {"code": 200},
        {"code": 301, "data": None, "msg": "need login"},
    ))
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    base = f"http://127.0.0.1:{server.server_port}"

    try:
        client = ncm_ffi.NcmClient.with_base_url("pc", base)
        await check_comment_add(client)
        session = client.new_session()
        assert len(session.device_id()) == 52, session.device_id()

        items = await client.song_url(session, ncm_ffi.SongUrlArgs(ids=[1, 2], br=None))
        assert len(items) == 1
        assert items[0].url == "http://cdn.example/a.mp3"
        assert items[0].br == 320000
        assert items[0].encode_type == "flac"
        assert items[0].free_trial_info is None
        print("song_url ->", items[0])

        raw = await client.song_url_raw(
            session, ncm_ffi.SongUrlArgs(ids=[1], br=None)
        )
        assert raw.status == 200
        assert raw.body
        raw_json = json.loads(raw.json)
        assert raw_json["code"] == 200, raw_json
        print("song_url_raw ->", raw.status, len(raw.body), raw.location)

        ids = [9, 4, 9]
        details = json.loads(await client.song_detail(session, ncm_ffi.SongDetailArgs(ids=ids)))
        assert details == {
            "songs": [{"id": song_id} for song_id in ids],
            "privileges": [{"id": 4, "fee": 0}],
        }, details

        for path, (name, args) in DATA_ROUTES.items():
            payload = json.loads(await getattr(client, name)(session, *args))
            assert payload == {"fixturePath": path}, (name, payload)

        assert json.loads(await client.song_dynamic_cover(session, ncm_ffi.SongDynamicCoverArgs(song_id=10))) is None
        assert json.loads(await client.song_dynamic_cover(session, ncm_ffi.SongDynamicCoverArgs(song_id=11))) is None
        try:
            await client.song_dynamic_cover(session, ncm_ffi.SongDynamicCoverArgs(song_id=12))
        except ncm_ffi.FfiError as error:
            assert "301" in str(error), error
        else:
            raise AssertionError("expected FfiError for a failed dynamic cover request")

        try:
            await client.user_account(session)
        except ncm_ffi.FfiError as error:
            message = str(error)
            assert "301" in message, message
            print("user_account raised ->", message)
        else:
            raise AssertionError("expected FfiError for code=301")

        raw = await client.raw_call(
            session, "/api/unknown", {"x": "1"}, ncm_ffi.FfiEnvelope.EAPI
        )
        assert json.loads(raw)["code"] == 404, raw
        print("raw_call ->", raw)

        saved = session.to_json()
        restored = ncm_ffi.NcmSession.from_json(saved)
        assert restored.device_id() == session.device_id()
        items2 = await client.song_url(restored, ncm_ffi.SongUrlArgs(ids=[1], br=None))
        assert items2[0].url == "http://cdn.example/a.mp3"
        print("session restore ->", restored.device_id())

        if hasattr(ncm_ffi, "uniffi_set_default_event_loop"):
            ncm_ffi.uniffi_set_default_event_loop(asyncio.get_running_loop())

        class HostTransport(ncm_ffi.FfiTransport):
            async def execute(self, request):
                def send():
                    req = urllib.request.Request(
                        request.url,
                        data=request.body,
                        method=request.method,
                        headers={h.name: h.value for h in request.headers},
                    )
                    with urllib.request.urlopen(req) as response:
                        return ncm_ffi.FfiResponse(
                            status=response.status,
                            headers=[
                                ncm_ffi.FfiHeader(name=name, value=value)
                                for name, value in response.headers.items()
                            ],
                            body=response.read(),
                        )
                try:
                    return await asyncio.to_thread(send)
                except Exception as error:
                    raise ncm_ffi.FfiTransportError.Failed(str(error))

        host_client = ncm_ffi.NcmClient.with_base_url_and_transport("pc", base, HostTransport())
        host_session = host_client.new_session()
        host_items = await host_client.song_url(
            host_session, ncm_ffi.SongUrlArgs(ids=[1], br=None)
        )
        assert host_items[0].url == "http://cdn.example/a.mp3"
        print("host transport ->", host_items[0].url)

        try:
            ncm_ffi.NcmClient("windows-phone")
        except ncm_ffi.FfiError as error:
            print("unknown profile raised ->", error)
        else:
            raise AssertionError("expected FfiError for unknown profile")
    finally:
        server.shutdown()

    print("python ffi smoke test: OK")


if __name__ == "__main__":
    asyncio.run(main())
