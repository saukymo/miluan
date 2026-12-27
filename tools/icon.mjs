// Run only when changing the app mark. Builds use the checked-in icon files.
import fs from 'node:fs'
import { chromium } from 'playwright-core'

const svg = fs.readFileSync('data/miluan.svg', 'utf8')
const browser = await chromium.launch({ channel: process.platform === 'win32' ? 'msedge' : 'chrome', headless: true })
try {
  const page = await browser.newPage()
  const render = async size => {
    const base64 = await page.evaluate(async ({ svg, size }) => {
      const source = new Image()
      source.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg)
      await source.decode()
      const canvas = document.createElement('canvas')
      canvas.width = canvas.height = size
      const ctx = canvas.getContext('2d')
      ctx.drawImage(source, 0, 0, size, size)
      return canvas.toDataURL('image/png').split(',')[1]
    }, { svg, size })
    return Buffer.from(base64, 'base64')
  }
  const sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
  const header = Buffer.alloc(6 + sizes.length * 16)
  header.writeUInt16LE(1, 2)
  header.writeUInt16LE(sizes.length, 4)
  const images = []
  let offset = header.length
  for (const [index, size] of sizes.entries()) {
    const image = await render(size)
    const pos = 6 + index * 16
    header[pos] = header[pos + 1] = size === 256 ? 0 : size
    header.writeUInt16LE(1, pos + 4)
    header.writeUInt16LE(32, pos + 6)
    header.writeUInt32LE(image.length, pos + 8)
    header.writeUInt32LE(offset, pos + 12)
    offset += image.length
    images.push(image)
  }
  fs.writeFileSync('data/miluan.ico', Buffer.concat([header, ...images]))
  fs.writeFileSync('data/icons/miluan.png', images[sizes.indexOf(64)])
  fs.writeFileSync('data/miluan.png', await render(1024))
} finally {
  await browser.close()
}
