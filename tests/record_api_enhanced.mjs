// Run with Node and a local api-enhanced clone containing the pinned revision.
// node tests/record_api_enhanced.mjs /path/to/api-enhanced
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { posix } from 'node:path'
import { runInNewContext } from 'node:vm'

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

function load(file) {
  const module = { exports: {} }
  const require = name => {
    if (!imports.has(name)) throw new Error(`Unexpected dependency ${name} in ${file}`)
    return imports.get(name)
  }
  runInNewContext(blob(file), {
    module, require, process: { env: {} }, global: {}, __dirname: posix.dirname(file),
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
  ['search.voice', { keywords: 'fixture', type: '2000' }],
  ['playlist_detail', { id: '17' }, playlist],
  ['playlist_detail.explicit', { id: '17', s: 2 }, playlist],
  ['user_account', {}, reply({ code: 301, msg: 'fixture login required' })],
  ['comment_add', { id: '17', type: '2', content: 'fixture' }, reply({ code: 200 })],
  ['register_anonimous', {}, registration],
  ['register_anonimous.base64', {}, registration, '0'.repeat(52)],
]

const cases = {}
for (const [id, query, reply, caseDeviceId] of examples) {
  const file = `module/${id.split('.')[0]}.js`
  const result = { file, query, deviceId: caseDeviceId, request: null }
  utils.generateDeviceId = () => caseDeviceId ?? deviceId
  const invoke = load(file)
  const returned = await invoke({ ...query }, async (path, params, options) => {
    if (result.request) throw new Error(`Unexpected second request from ${file}`)
    // util/request.js resolves an empty crypto option using APP_CONF.encrypt.
    result.request = {
      path,
      params,
      envelope: options.crypto || (config.APP_CONF.encrypt ? 'eapi' : 'api'),
      antiCheat: options.checkToken || 'none',
      cookie: options.cookie ?? null,
    }
    return structuredClone(reply ?? { status: 200, body: { code: 200 }, cookie: [] })
  })
  if (reply) result.reply = reply
  if (reply || !result.request) {
    // Refer to the supplied reply once when the module preserves the full public response.
    result.returned = reply && JSON.stringify(returned) === JSON.stringify(reply) ? 'reply' : returned
  }
  cases[id] = result
}

const fixture = { source: 'https://github.com/NeteaseCloudMusicApiEnhanced/api-enhanced', revision, method, deviceId, cases }
writeFileSync(new URL('../crates/ncm-api/tests/fixtures/api_enhanced.json', import.meta.url),
  JSON.stringify(fixture, null, 2) + '\n')
