// Node's Ed25519 implementation signs the exact UTF-8 payload verified by the app.
import { createHash, createPublicKey, generateKeyPairSync, sign, verify } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import assert from 'node:assert/strict'

const privatePath = path.join(os.homedir(), '.config', 'miluan', 'release-ed25519.pem')
const publicPath = 'data/update-public.keybin'
const publicBytes = key => Buffer.from(createPublicKey(key).export({ format: 'jwk' }).x, 'base64url')
if (process.argv[2] === 'keygen') {
  assert(!fs.existsSync(publicPath), 'Public key exists. Do not rotate it without a migration.')
  const { privateKey } = generateKeyPairSync('ed25519')
  fs.mkdirSync(path.dirname(privatePath), { recursive: true, mode: 0o700 })
  fs.writeFileSync(privatePath, privateKey.export({ type: 'pkcs8', format: 'pem' }), { flag: 'wx', mode: 0o600 })
  fs.writeFileSync(publicPath, publicBytes(privateKey), { flag: 'wx' })
  process.exit(0)
}

const version = fs.readFileSync('Cargo.toml', 'utf8').match(/^version = "([0-9]+\.[0-9]+\.[0-9]+)"$/m)?.[1]
assert(version && process.argv[2] === 'v' + version, 'The stable tag must match Cargo.toml')
const folder = process.argv[3] || 'dist'
const sums = []
function asset(name) {
  const bytes = fs.readFileSync(path.join(folder, name))
  assert(bytes.length > 0 && bytes.length < 128 * 1024 * 1024)
  const sha256 = createHash('sha256').update(bytes).digest('hex')
  sums.push(sha256 + '  ' + name)
  return { name, size: bytes.length, sha256 }
}
const payload = JSON.stringify({
  application: 'saukymo/miluan', version,
  windows: asset('Miluan.exe'), macos: asset('Miluan-macOS-arm64.zip')
})
const key = process.env.MILUAN_UPDATE_KEY || fs.readFileSync(privatePath)
assert(publicBytes(key).equals(fs.readFileSync(publicPath)), 'Signing key does not match the application')
const signature = sign(null, Buffer.from(payload), key)
assert(verify(null, Buffer.from(payload), createPublicKey(key), signature))
fs.writeFileSync(path.join(folder, 'update.json'), JSON.stringify({ payload, signature: signature.toString('base64') }) + '\n')
fs.writeFileSync(path.join(folder, 'SHA256SUMS.txt'), sums.join('\n') + '\n')
