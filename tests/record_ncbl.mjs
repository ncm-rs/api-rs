// node tests/record_ncbl.mjs /path/to/api-enhanced
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { runInNewContext } from 'node:vm'
import * as zlib from 'node:zlib'

const revision = '36b89371d093e687a8dd6c7181368b080181ecce'
const clone = process.argv[2]
if (!clone) throw new Error('Expected the path to an api-enhanced clone')
if (!zlib.zstdCompressSync) throw new Error('Expected Node with zstd support')
const source = execFileSync('git', ['-C', clone, 'show', revision + ':util/ncbl.js'], {
  encoding: 'utf8',
})

const key = Buffer.from(Array.from({ length: 32 }, (_, i) => i))
key[0] = 0xff
const uuid = Buffer.from(Array.from({ length: 16 }, (_, i) => 0xf0 + i))
const baseSeq = 65535
const seq = Buffer.alloc(2)
seq.writeUInt16LE(baseSeq)
const meta = JSON.stringify({ client: 'fixture', device: '书房', label: 'local'.repeat(8) })
const body = '1700000000\x01fixture\x01{"id":"9","name":"书房"}'

let draws = []
const module = { exports: {} }
const imports = {
  zlib,
  crypto: {
    randomBytes(size) {
      const next = draws.shift()
      if (next?.length !== size) throw new Error('Unexpected random byte request')
      return Buffer.from(next)
    },
  },
  axios: () => { throw new Error('Unexpected HTTP request') },
  './config.json': { APP_CONF: {} },
}
runInNewContext(source, {
  Buffer, module, require(name) {
    if (!Object.hasOwn(imports, name)) throw new Error('Unexpected import ' + name)
    return imports[name]
  },
}, { filename: 'util/ncbl.js' })

function seal(body) {
  draws = [key, uuid, seq]
  const packet = module.exports.encryptNCBL(meta, body)
  if (draws.length) throw new Error('Incomplete random byte consumption')
  return packet
}

const hashBlocks = 2200
const blocks = Array.from({ length: hashBlocks }, (_, i) => {
  const index = Buffer.alloc(4)
  index.writeUInt32LE(i)
  return createHash('sha256').update(index).digest()
})
const short = seal(body)
const multi = seal(Buffer.concat(blocks))
const vectors = {
  revision,
  key_hex: key.toString('hex'), uuid_hex: uuid.toString('hex'), base_seq: baseSeq,
  meta, body, packet_hex: short.toString('hex'),
  hash_blocks: hashBlocks, multi_packet_sha256: createHash('sha256').update(multi).digest('hex'),
}
writeFileSync(new URL('../crates/ncm-crypto/tests/ncbl.json', import.meta.url),
  JSON.stringify(vectors, null, 2) + '\n')
