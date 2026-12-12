#!/usr/bin/env python3
"""End-to-end smoke test: generated UniFFI bindings -> Rust pipeline -> local HTTP.

Requires the generated ncm_ffi.py and the native library on the Python path.
See docs/ffi.md for build instructions.
"""

from __future__ import annotations

import asyncio
import gzip
import json
import re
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
DEVICE_LIST_PATH = "/eapi/middle/user/device/list"
DEVICE_NAME_PATH = "/eapi/deviceinfo/center/upload"
SCROBBLE_PATH = "/eapi/feedback/weblog"
NCBL_PATH = "/api/clientlog/encrypt/upload?multiupload=true"
DATA_ROUTES = {
    "/weapi/comment/default/text": (
        "comment_default_text",
        (ncm_ffi.CommentDefaultTextArgs(thread_id="A_EV_2_17_33"),),
    ),
    "/weapi/comment/hotwall/today/squareinfo/get": ("comment_hotwall_square_info", ()),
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
    "/eapi/artist/head/info/get": (
        "artist_detail",
        (ncm_ffi.ArtistDetailArgs(artist_id=37),),
    ),
    "/eapi/v1/artist/songs": (
        "artist_songs",
        (ncm_ffi.ArtistSongsArgs(artist_id=37, order=None, offset=None, limit=None),),
    ),
    "/weapi/album/detail/dynamic": (
        "album_detail_dynamic",
        (ncm_ffi.AlbumDetailDynamicArgs(album_id=3),),
    ),
    "/weapi/user/level": ("user_level", ()),
    "/weapi/v1/play/record": (
        "user_record",
        (ncm_ffi.UserRecordArgs(user_id=37, period=ncm_ffi.FfiListeningPeriod.WEEK),),
    ),
    "/weapi/play-record/song/list": (
        "playback_recent_songs",
        (ncm_ffi.PlaybackRecentSongsArgs(limit=None),),
    ),
}
SEARCH_ROUTES = {
    "/eapi/search/get": (
        "search_get",
        (ncm_ffi.SearchGetArgs(
            keyword="海", search_type=ncm_ffi.FfiSearchType.SONG, limit=5, offset=None
        ),),
    ),
    "/eapi/cloudsearch/pc": (
        "search_cloud",
        (ncm_ffi.SearchCloudArgs(keyword="海", search_type=None, limit=None, offset=None),),
    ),
    "/eapi/search/voice/get": (
        "search_voice",
        (ncm_ffi.SearchVoiceArgs(keyword="海", limit=7, offset=2),),
    ),
    "/eapi/search/defaultkeyword/get": ("search_default", ()),
    "/eapi/search/hot": ("search_hot", ()),
    "/weapi/hotsearchlist/get": ("search_hot_detail", ()),
    "/weapi/search/suggest/multimatch": (
        "search_multimatch",
        (ncm_ffi.SearchMultimatchArgs(keyword="海", search_type=100),),
    ),
    "/weapi/search/resource/lyric": (
        "search_lyric",
        (ncm_ffi.SearchLyricArgs(keyword="天青色", limit=None, offset=None),),
    ),
    "/weapi/search/song/list/page": (
        "search_song_list_page",
        (ncm_ffi.SearchSongListPageArgs(keyword="海", limit=7, offset=3, scene="normal"),),
    ),
    "/weapi/search/suggest/web": ("search_suggest", (ncm_ffi.SearchSuggestArgs(keyword=None),)),
    "/weapi/search/suggest/keyword": (
        "search_suggest_legacy_mobile",
        (ncm_ffi.SearchSuggestLegacyMobileArgs(keyword="海"),),
    ),
    "/eapi/search/pc/suggest/keyword/get": (
        "search_suggest_pc",
        (ncm_ffi.SearchSuggestPcArgs(keyword="海"),),
    ),
    "/weapi/search/suggest/keyword/get": (
        "search_suggest_mobile",
        (ncm_ffi.SearchSuggestMobileArgs(keyword="海"),),
    ),
}


class Handler(BaseHTTPRequestHandler):
    def do_POST(self) -> None:  # noqa: N802
        length = int(self.headers.get("Content-Length", "0"))
        payload = self.rfile.read(length)
        if self.path == NCBL_PATH:
            boundary = self.headers["Content-Type"].split("boundary=", 1)[1].encode()
            head, data = payload.split(b"\r\n\r\n", 1)
            assert head.startswith(b"--" + boundary + b"\r\n")
            assert data.startswith(b"NCBL\x03\x00\x00\x00")
            assert data.endswith(b"\r\n--" + boundary + b"--\r\n")
            match = re.search(rb'name="file"; filename="(op_[0-9]+_0_[0-9]+)"', head)
            assert match
            assert "MUSIC_U=fixture+token/=" in self.headers["Cookie"]
            file_name = match.group(1).decode()
            self.server.ncbl_files.append(file_name)
            accepted = file_name if next(self.server.ncbl_accept) else "unrelated-file"
            raw = gzip.compress(json.dumps({"code": 200, "data": {"successfiles": [accepted]}}).encode())
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Encoding", "gzip")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)
            return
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
        elif self.path == SCROBBLE_PATH:
            if "MUSIC_U=fixture-user" in self.headers.get("Cookie", ""):
                body = next(self.server.scrobble_replies)
            else:
                body = {"code": 301, "msg": "need login"}
        elif self.path in (DEVICE_LIST_PATH, DEVICE_NAME_PATH):
            if "MUSIC_U=fixture-user" not in self.headers.get("Cookie", ""):
                body = {"code": 301, "msg": "need login"}
            elif self.path == DEVICE_LIST_PATH:
                body = {"code": 200, "data": [{"deviceName": "书房 PC"}]}
            else:
                body = next(self.server.device_name_replies)
        elif self.path in DATA_ROUTES:
            body = {"code": 200, "data": {"fixturePath": self.path}}
        elif self.path == "/weapi/hotsearchlist/get":
            body = {"code": 200, "data": [{"fixturePath": self.path}]}
        elif self.path in SEARCH_ROUTES:
            body = {"code": 200, "result": {"fixturePath": self.path}}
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
        resource_type=2, resource_id="17", content="fixture", anti_cheat_token="fixture"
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


async def check_device_management(client) -> None:
    anonymous = client.new_session()
    state = json.loads(anonymous.to_json())
    state["cookies"]["MUSIC_U"] = "fixture-user"
    session = ncm_ffi.NcmSession.from_json(json.dumps(state).encode())
    devices = json.loads(await client.device_list(session))
    assert devices == [{"deviceName": "书房 PC"}], devices
    denied = await client.device_list_raw(anonymous)
    assert denied.status == 200 and json.loads(denied.json)["code"] == 301, denied

    args = ncm_ffi.DeviceInfoCenterUploadArgs
    try:
        await client.device_info_center_upload(session, args(device_name="\ufeff \u2029"))
    except ncm_ffi.FfiError.Client as error:
        assert "device_name" in str(error), error
    else:
        raise AssertionError("expected a local error for a blank device name")

    assert await client.device_info_center_upload(session, args(device_name=" 书房 PC ")) == "null"
    updated = json.loads(await client.device_info_center_upload(session, args(device_name="Desk")))
    assert updated == {"updated": True}, updated
    try:
        await client.device_info_center_upload(anonymous, args(device_name="Desk"))
    except ncm_ffi.FfiError.Api as error:
        assert error.code == 301, error
    else:
        raise AssertionError("expected FfiError.Api for an unauthenticated upload")


async def check_scrobble(client) -> None:
    anonymous = client.new_session()
    state = json.loads(anonymous.to_json())
    state["cookies"]["MUSIC_U"] = "fixture-user"
    session = ncm_ffi.NcmSession.from_json(json.dumps(state).encode())
    receipt = await client.scrobble(session, "0009", "0037", "12.5")
    assert json.loads(receipt.startplay) == {"code": 200, "start": 1}
    assert json.loads(receipt.play) == {"code": 200, "end": 2}

    try:
        await client.scrobble(session, "9", "37")
    except ncm_ffi.FfiScrobbleError.Failed as error:
        assert error.stage == "play", error
        assert json.loads(error.first_response) == {"code": 200, "start": 3}
        assert error.first_file_name is None
        assert json.loads(error.response) == {"code": 403, "msg": "denied"}
    else:
        raise AssertionError("expected a rejected play with the accepted startplay")

    try:
        await client.scrobble(anonymous, "9", "37")
    except ncm_ffi.FfiScrobbleError.Failed as error:
        assert error.stage == "startplay", error
        assert error.first_response is None and error.first_file_name is None
        assert json.loads(error.response) == {"code": 301, "msg": "need login"}
    else:
        raise AssertionError("expected a rejected startplay for the anonymous session")


async def check_ncbl(client, server) -> None:
    state = json.loads(client.new_session().to_json())
    state["cookies"]["MUSIC_U"] = "fixture+token/="
    session = ncm_ffi.NcmSession.from_json(json.dumps(state).encode())
    args = ncm_ffi.ScrobbleV1Args(
        song_id=9, played_seconds=31.5, total_seconds=30.25, source_id="0037",
        source="playlist", bitrate=320, level="exhigh", pld_context='{"end":"playend"}',
    )
    try:
        await client.scrobble_v1(session, ncm_ffi.ScrobbleV1Args(song_id=9, played_seconds=1,
                                                                  pld_context="[]"))
    except ncm_ffi.FfiScrobbleError as error:
        assert "pld_context" in error.message
        assert not server.ncbl_files
    else:
        raise AssertionError("expected invalid event context to fail before PLV")
    receipt = await client.scrobble_v1(session, args)
    assert [receipt.plv.file_name, receipt.pld.file_name] == server.ncbl_files
    assert receipt.plv.file_name != receipt.pld.file_name
    for uploaded in (receipt.plv, receipt.pld):
        assert json.loads(uploaded.response)["data"]["successfiles"] == [uploaded.file_name]
    try:
        await client.scrobble_v1(session, args)
    except ncm_ffi.FfiScrobbleError as error:
        assert error.stage == "PLD", error
        assert error.first_file_name == server.ncbl_files[2], error
        assert json.loads(error.first_response)["data"]["successfiles"] == [error.first_file_name]
        assert json.loads(error.response)["data"]["successfiles"] == ["unrelated-file"], error
    else:
        raise AssertionError("expected PLD acknowledgement to reject the unrelated file name")
    assert len(server.ncbl_files) == 4


async def main() -> None:
    server = HTTPServer(("127.0.0.1", 0), Handler)
    server.comment_replies = iter(COMMENT_REPLIES)
    server.ncbl_files = []
    server.ncbl_accept = iter((True, True, True, False))
    server.device_name_replies = iter(({"code": 200}, {"code": 200, "data": {"updated": True}}))
    server.scrobble_replies = iter((
        {"code": 200, "start": 1},
        {"code": 200, "end": 2},
        {"code": 200, "start": 3},
        {"code": 403, "msg": "denied"},
    ))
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
        await check_device_management(client)
        await check_scrobble(client)
        await check_ncbl(client, server)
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
        details = await client.song_detail(session, ncm_ffi.SongDetailArgs(ids=ids))
        assert [song.id for song in details.songs] == ids, details
        assert [privilege.id for privilege in details.privileges] == [4], details

        for path, (name, args) in (DATA_ROUTES | SEARCH_ROUTES).items():
            payload = await getattr(client, name)(session, *args)
            if isinstance(payload, str):
                assert json.loads(payload) == {"fixturePath": path}, (name, payload)
            elif isinstance(payload, list):
                assert payload, (name, payload)
            else:
                assert payload is not None, (name, payload)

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
