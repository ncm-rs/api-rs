// Run with Node and a local api-enhanced clone containing the pinned revision.
// node tests/record_api_enhanced.mjs /path/to/api-enhanced
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { posix } from 'node:path'
import { runInNewContext } from 'node:vm'
import * as zlib from 'node:zlib'

const revision = '36b89371d093e687a8dd6c7181368b080181ecce'
const clone = process.argv[2]
if (!clone) throw new Error('Expected the path to an api-enhanced clone')
const deviceId = '0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123'

// Read committed blobs so a dirty checkout cannot change the reference.
function blob(file) {
  return execFileSync('git', ['-C', clone, 'show', `${revision}:${file}`], { encoding: 'utf8' })
}

const config = JSON.parse(blob('util/config.json'))
const method = /\blet settings\s*=\s*\{\s*method:\s*'([A-Z]+)'/.exec(blob('util/request.js'))?.[1]
if (!method) throw new Error('Expected the HTTP method in the upstream axios settings')
const logger = { info() {}, error() {} }
const imports = new Map(Object.entries({
  './logger': logger,
  '../util/logger.js': logger,
  '../util/config.json': config,
  // util/index reads the IP range table at load time. These calls do not use it.
  fs: { readFileSync: () => '' },
  path: posix,
  dotenv: { config() {} },
  // Only these CryptoJS primitives are used by register_anonimous.
  'crypto-js': {
    MD5: bytes => createHash('md5').update(bytes).digest(),
    enc: {
      Utf8: { parse: value => Buffer.from(value, 'utf8') },
      Base64: { stringify: bytes => bytes.toString('base64') },
    },
  },
  '@neteasecloudmusicapienhanced/unblockmusic-utils': {
    matchID: async () => ({ data: { url: 'https://media.invalid/fixture' } }),
  },
}))

function load(file, globals = {}) {
  const module = { exports: {} }
  const require = name => {
    if (!imports.has(name)) throw new Error(`Unexpected dependency ${name} in ${file}`)
    return imports.get(name)
  }
  runInNewContext(blob(file), {
    module, require, process: { env: {} }, global: {}, __dirname: posix.dirname(file), ...globals,
  }, { filename: file })
  return module.exports
}

const utils = load('util/index.js')
for (const name of ['./index', '../util/index', '../util/index.js']) imports.set(name, utils)
imports.set('../util/option.js', load('util/option.js'))

function reply(body, cookie = []) {
  return { status: 200, cookie, body }
}

const songUrls = reply({ code: 200, data: [{ id: 4 }, { id: 9 }] })
const playlist = reply({ code: 200, playlist: { id: 17, trackIds: [{ id: 9 }] } })
const registration = reply({ code: 200, token: 'fixture-token' }, ['fixture=one'])
const voiceResults = reply({ code: 200, data: { resources: [{ id: 81 }], hasMore: false } })
const lyricResults = reply({ code: 200, data: { resources: [{ songId: 9 }], totalCount: 1 } })
const songPage = reply({ code: 200, data: { resources: [{ id: 9 }], hasMore: false } })
const multiResults = reply({ code: 200, result: { orders: ['artist'], artist: [{ id: 31 }] } })
const webSuggestions = reply({ code: 200, result: { songs: [{ id: 9 }], order: ['songs'] } })
const pcSuggestions = reply({ code: 200, data: { suggests: [{ keyword: 'fixture' }] } })

const examples = [
  ['song_detail', { ids: '9, 9007199254740993, 9, 18446744073709551615' }, reply({
    code: 200, songs: [{ id: 9, name: 'Fixture song', ar: [{ id: 11 }] }],
    privileges: [{ id: 9, playMaxbr: 320000 }], fixtureExtra: 'top-level',
  })],
  ['song_music_detail', { id: '37' }, reply({
    code: 200, data: { songId: 37, h: { br: 320000, size: 4096 }, sq: null },
  })],
  ['song_dynamic_cover', { id: '37' }, reply({
    code: 200, data: { videoPlayUrl: 'https://media.invalid/cover' },
  })],
  ['song_wiki_summary', { id: '37' }, reply({
    code: 200, data: { blocks: [{ type: 'fixture', title: 'Song credits' }] },
  })],
  ['playlist_catlist', {}, reply({
    code: 200, all: { name: '全部歌单' }, sub: [{ name: '摇滚', category: 1 }], categories: { 1: '风格' },
  })],
  ['playlist_hot', {}, reply({ code: 200, tags: [{ id: 3, name: 'Fixture tag' }] })],
  ['user_level', {}, reply({ code: 200, data: { level: 7, progress: 0.75, nowPlayCount: 150 } })],
  ['song_url', { id: '9,4' }, songUrls],
  ['song_url.explicit', { id: '9,4', br: 320000 }, songUrls],
  ['song_url_v1.sky', { id: '9,4', level: 'sky', unblock: 'false' }, reply({
    code: 200, data: [{ id: 9, url: null, encodeType: 'flac', fixtureExtra: 7 }],
  })],
  ['song_url_v1.vivid', { id: '9', level: 'vivid' }],
  ['song_url_v1.unblock', { id: '9', level: 'standard', unblock: 'true' }],
  ['song_download_url_v1', { id: '9', level: 'vivid' }, reply({
    code: 200, data: { id: 9, url: 'https://media.invalid/download' },
  })],
  ['search', { keywords: 'fixture' }, reply({ code: 200, result: { songs: [{ id: 9 }], songCount: 1 } })],
  ['search.explicit', { keywords: 'fixture', type: 100, limit: 7, offset: 5 },
    reply({ code: 200, result: { artists: [{ id: 9 }], artistCount: 1 } })],
  ['search.zero', { keywords: 'fixture', limit: 0 }, reply({ code: 200, result: { songs: [] } })],
  ['search.voice', { keywords: 'fixture', type: '2000' }, voiceResults],
  ['search.voice.explicit', { keywords: '声音 + live', type: 2000, limit: 6, offset: 2, scene: 'ignored' }, voiceResults],
  ['cloudsearch', { keywords: 'fixture' }, reply({ code: 200, result: { songs: [{ id: 9 }], songCount: 1 } })],
  ['cloudsearch.explicit', { keywords: '海 + 山', type: 100, limit: 7, offset: 3, total: false },
    reply({ code: 200, result: { artists: [{ id: 31 }], artistCount: 1 } })],
  ['search_default', {}, reply({ code: 200, data: { showKeyword: 'fixture', realkeyword: 'fixture' } })],
  ['search_hot', { type: 1 }, reply({ code: 200, result: { hots: [{ first: 'fixture' }] } })],
  ['search_hot_detail', {}, reply({ code: 200, data: [{ searchWord: 'fixture', score: 42 }] })],
  ['search_multimatch', {}, multiResults],
  ['search_multimatch.explicit', { keywords: 'fixture', type: 100 }, multiResults],
  ['search_multimatch.zero', { keywords: 'fixture', type: 0 }, multiResults],
  ['search_lyric', {}, lyricResults],
  ['search_lyric.explicit', { keyword: '歌词 & +', keywords: 'ignored', limit: 7, offset: 5 }, lyricResults],
  ['search_lyric.http_strings', { keywords: 'fixture', limit: '0', offset: '5' }, lyricResults],
  ['search_song_list_page', { keywords: 'fixture' }, songPage],
  ['search_song_list_page.explicit', { keyword: 'fixture', keywords: 'ignored', scene: 'custom', limit: 3, offset: 2 }, songPage],
  ['search_song_list_page.falsy', { keyword: '', keywords: 'fallback', scene: '', limit: 0 }, songPage],
  ['search_suggest', { keywords: 'fixture', type: 'desktop' }, webSuggestions],
  ['search_suggest.mobile', { keywords: '移动 + 端', type: 'mobile' },
    reply({ code: 200, result: { allMatch: [{ keyword: 'fixture' }] } })],
  ['search_suggest_pc', { keyword: 'desktop', keywords: 'ignored' }, pcSuggestions],
  ['search_suggest_pc.only_alias', { keywords: 'ignored' }, pcSuggestions],
  ['search_suggest_mobile', { keyword: '', keywords: '新版建议' },
    reply({ code: 200, data: { suggests: [{ keyword: 'fixture' }] } })],
  ['playlist_detail', { id: '17' }, playlist],
  ['playlist_detail.explicit', { id: '17', s: 2 }, playlist],
  ['user_account', {}, reply({ code: 301, msg: 'fixture login required' })],
  ['user_record', { uid: '37' }, reply({ code: 200, allData: [{ song: { id: 9 }, playCount: 2 }] })],
  ['user_record.week', { uid: '37', type: 1 }, reply({ code: 200, weekData: [{ song: { id: 9 }, playCount: 1 }] })],
  ['record_recent_song', { limit: 0 }, reply({ code: 200, data: { total: 0, list: [] } })],
  ['record_recent_song.explicit', { limit: 6 }, reply({ code: 200, data: { total: 1, list: [{ resourceId: '9' }] } })],
  ['device_list', { excStatus: 1 }, reply({ code: 200, data: [{ deviceName: 'fixture', deviceKey: 'fixture-device' }] })],
  ['deviceinfo_center_upload', { deviceName: '\uFEFF 书房 PC \u00A0\u2029', name: 'ignored' }, reply({ code: 200 })],
  ['deviceinfo_center_upload.alias', { deviceName: '', name: ' \u0085Desk\u0085 ' }, reply({ code: 200, data: { updated: true } })],
  ['comment_add', { id: '17', type: '2', content: 'fixture' }, reply({ code: 200 })],
  ...[0, 1, 3, 4, 5, 6, 7].map(type => [
    `comment_add.type${type}`,
    { id: '18446744073709551615', type, content: '字 + &=/%', threadId: 'ignored', expressionPicId: 'ignored' },
    reply({ code: 200 }),
  ]),
  ['comment_default_text', { threadId: 'A_EV_2_0017' }, reply({ code: 200, data: { text: 'fixture' } })],
  ['comment_hotwall_square_info', {}, reply({ code: 200, data: [{ content: 'fixture', commentId: 19 }] })],
  ['register_anonimous', {}, registration],
  ['register_anonimous.base64', {}, registration, '0'.repeat(52)],
]

const cases = {}
function capture(path, params, options) {
  return {
    path,
    params,
    // util/request.js resolves an empty crypto option using APP_CONF.encrypt.
    envelope: options.crypto || (config.APP_CONF.encrypt ? 'eapi' : 'api'),
    antiCheat: options.checkToken || 'none',
    cookie: options.cookie ?? null,
    ...(options.domain && { domain: options.domain }),
  }
}

for (const [id, query, reply, caseDeviceId] of examples) {
  const file = `module/${id.split('.')[0]}.js`
  const result = { file, query, deviceId: caseDeviceId, request: null }
  utils.generateDeviceId = () => caseDeviceId ?? deviceId
  const invoke = load(file)
  const returned = await invoke({ ...query }, async (path, params, options) => {
    if (result.request) throw new Error(`Unexpected second request from ${file}`)
    result.request = capture(path, params, options)
    return structuredClone(reply ?? { status: 200, body: { code: 200 }, cookie: [] })
  })
  if (reply) result.reply = reply
  if (reply || !result.request) {
    // Refer to the supplied reply once when the module preserves the full public response.
    result.returned = reply && JSON.stringify(returned) === JSON.stringify(reply) ? 'reply' : returned
  }
  cases[id] = result
}

// The module rejects a blank name before calling its request function.
{
  const file = 'module/deviceinfo_center_upload.js'
  const query = { deviceName: '\uFEFF\t\u2028', name: 'ignored' }
  const invoke = load(file)
  const rejected = await invoke(query, () => { throw new Error('Unexpected device upload') })
    .then(() => { throw new Error('Expected a local rejection') }, error => {
      if (error.status !== 400) throw error
      return error
    })
  cases['deviceinfo_center_upload.blank'] = { file, query, request: null, rejected }
}

const playback = { id: '518066366', sourceid: '36780169', time: '291', cookie: { MUSIC_U: 'fixture-user' } }
const started = reply({ code: 200, marker: 'start' })
const played = reply({ code: 200, marker: 'end' })
const denied = { status: 403, body: { code: 403, msg: 'fixture denied' }, cookie: [] }
const expired = { status: 301, body: { code: 301, msg: 'fixture login required' }, cookie: [] }
for (const [id, query, replies] of [
  ['scrobble', playback, [started, played]],
  ['scrobble.no_time', { id: '0009', sourceid: '0037', cookie: { MUSIC_U: 'fixture-user', os: 'pc' } }, [started, played]],
  ['scrobble.rejected', playback, [started, denied]],
  ['scrobble.unauthenticated', { id: '9', sourceid: '37' }, [expired]],
]) {
  const file = 'module/scrobble.js'
  const requests = []
  const result = { file, query, requests, replies }
  try {
    result.returned = await load(file)({ ...query }, async (path, params, options) => {
      const response = replies[requests.length]
      if (!response) throw new Error('Unexpected extra scrobble request')
      requests.push(capture(path, params, options))
      if (response.status !== 200) throw structuredClone(response)
      return structuredClone(response)
    })
    if (replies.at(-1).status !== 200) throw new Error('Expected scrobble to propagate rejection')
  } catch (error) {
    if (error.status !== replies.at(-1).status || error.status === 200) throw error
    result.rejected = error
  }
  if (requests.length !== replies.length) throw new Error(`Missing scrobble request in ${id}`)
  cases[id] = result
}

// Exercise the NCBL module through its axios boundary with fixed time and entropy.
// Only the injected clock, random inputs and the HTTP response are synthetic.
if (!zlib.zstdCompressSync) throw new Error('Recording modern NCBL requires Node with zstd support')
const ncblTime = 1700000000123
const globals = {
  Buffer,
  Date: class extends Date { static now() { return ncblTime } },
  Math: Object.assign(Object.create(Math), { random: () => 0.25 }),
}
imports.set('crypto', {
  randomBytes: size => Buffer.alloc(size, 0x11),
  randomUUID: () => '11111111-1111-4111-9111-111111111111',
})
imports.set('zlib', zlib)
imports.set('./config.json', config)
const desktop = { id: '9', time: '31.5', total: '30.25', sourceid: '0037', source: 'playlist',
  bitrate: '999', level: 'lossless', name: 'unused', artist: 'unused', vip: 'true',
  cookie: { MUSIC_U: 'fixture+token/=', NMTID: 'fixture-nmtid', __csrf: 'fixture-csrf',
    deviceId: 'fixture-device', os: 'android', WNMCID: 'fixture-client', appver: '3.2.0',
    versioncode: '123456', vipType: '11', mobilename: 'fixture-model' } }
for (const [id, query, failAt] of [
  ['scrobble_v1', desktop],
  ['scrobble_v1.defaults', { id: '37', time: '12', cookie: { MUSIC_U: 'fixture-user', sDeviceId: 'fixture-alt' } }],
  ['scrobble_v1.no_auth', { id: '9', time: '10', cookie: { MUSIC_A: 'fixture-anonymous' } }],
  ['scrobble_v1.invalid', { id: '9', time: '0', cookie: { MUSIC_U: 'fixture-user' } }],
  ['scrobble_v1.plv_rejected', desktop, 'PLV'],
  ['scrobble_v1.pld_rejected', desktop, 'PLD'],
]) {
  const file = 'module/scrobble_v1.js'
  const uploads = []
  const contexts = query === desktop
    ? { PLV: { mode: 'order', status: 'front' }, PLD: { end: 'playend', status: 'front' } }
    : {}
  imports.set('axios', async ({ method, url, headers, data }) => {
    const upload = uploads.at(-1)
    const boundary = headers['Content-Type'].split('boundary=')[1]
    const start = data.indexOf('\r\n\r\n')
    const match = /name="file"; filename="([^"]+)"/.exec(data.subarray(0, start).toString())
    const footer = Buffer.from(`\r\n--${boundary}--\r\n`)
    if (!match || !data.subarray(-footer.length).equals(footer)) throw new Error('Invalid NCBL multipart')
    const payload = data.subarray(start + 4, -footer.length)
    const fileName = match[1]
    const response = { code: 200, data: { successfiles: failAt === upload.stage ? ['another-file'] : [fileName] } }
    if (id === 'scrobble_v1.defaults' || failAt === upload.stage) response.data.rate = 0
    Object.assign(upload, { method, url, headers, fileName, size: payload.length,
      sha256: createHash('sha256').update(payload).digest('hex'), response })
    return { status: 200, data: structuredClone(response) }
  })
  const codec = load('util/ncbl.js', globals)
  imports.set('../util/ncbl', { ...codec, doUpload: async (ctx, meta, record, cookie, stage) => {
    // The host reports the playback it observed. Use the original module's
    // track fields and timestamps, plus only the supplied player context.
    const [timestamp, action, json] = record.split('\x01')
    const original = JSON.parse(json)
    const trackKeys = ['id', 'type', 'sourceId', 'source', 'sourcetype', 'resource_time', 'bitrate', 'bitrate_level', 'channel']
    if (original.vipType) trackKeys.push('vipType')
    if (stage === 'PLD') trackKeys.push('time', 'realtime')
    const fields = { ...contexts[stage], ...Object.fromEntries(trackKeys.map(k => [k, original[k]])) }
    const sorted = Object.fromEntries(Object.entries(fields).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
    const hostRecord = [timestamp, action, JSON.stringify(sorted)].join('\x01')
    const hostPacket = codec.encryptNCBL(meta, hostRecord)
    uploads.push({ stage, hostRecord, hostSize: hostPacket.length,
      hostSha256: createHash('sha256').update(hostPacket).digest('hex') })
    return codec.doUpload(ctx, meta, record, cookie, stage)
  } })
  const returned = await load(file, globals)(structuredClone(query), () => { throw new Error('Unexpected API request') })
  cases[id] = { file, query, contexts, timeMs: ncblTime, uploads, returned }
}

const fixture = { source: 'https://github.com/NeteaseCloudMusicApiEnhanced/api-enhanced', revision, method, deviceId, cases }
writeFileSync(new URL('../crates/ncm-api/tests/fixtures/api_enhanced.json', import.meta.url),
  JSON.stringify(fixture, null, 2) + '\n')
