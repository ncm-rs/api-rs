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


class Handler(BaseHTTPRequestHandler):
    def do_POST(self) -> None:  # noqa: N802
        length = int(self.headers.get("Content-Length", "0"))
        payload = self.rfile.read(length)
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
        elif self.path in ("/eapi/nuser/account/get", "/weapi/nuser/account/get"):
            body = {"code": 301, "msg": "need login"}
        else:
            body = {"code": 404, "msg": "not found"}

        raw = json.dumps(body).encode()
        self.send_response(200)  # HTTP is always 200; body.code is the judge
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def log_message(self, *_args) -> None:
        pass


async def main() -> None:
    server = HTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    base = f"http://127.0.0.1:{server.server_port}"

    try:
        client = ncm_ffi.NcmClient.with_base_url("pc", base)
        session = client.new_session()
        assert len(session.device_id()) == 52, session.device_id()

        items = await client.song_url(session, ncm_ffi.SongUrlArgs(id=[1, 2], br=None))
        assert len(items) == 1
        assert items[0].url == "http://cdn.example/a.mp3"
        assert items[0].br == 320000
        assert items[0].encode_type == "flac"
        assert items[0].free_trial_info is None
        print("song_url ->", items[0])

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
        items2 = await client.song_url(restored, ncm_ffi.SongUrlArgs(id=[1], br=None))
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
            host_session, ncm_ffi.SongUrlArgs(id=[1], br=None)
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
