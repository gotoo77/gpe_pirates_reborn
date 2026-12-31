// Real-browser acceptance aid for pointer and touch interfaces.
// Requires package_web.py, Playwright and a localhost:8765 server on dist.
// Every interaction is a real DOM mouse or touch event on the WebGPU canvas;
// no game action is called from JavaScript. Helm holds are synchronized on
// rendered frames so every press is seen once regardless of software GPU speed.
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

const root = path.resolve(__dirname, '..');
const output = path.join(root, 'target/browser-pointer');
fs.mkdirSync(output, { recursive: true });
const url = process.env.GAME_URL || 'http://127.0.0.1:8765';

const args = [
  '--enable-unsafe-webgpu',
  '--use-angle=swiftshader',
  '--use-vulkan=swiftshader',
  '--enable-features=Vulkan',
];

function mapper(box) {
  return (lx, ly) => ({
    x: box.x + (lx / 960) * box.width,
    y: box.y + (ly / 540) * box.height,
  });
}

function decodePng(buffer) {
  let pos = 8;
  let width = 0;
  let height = 0;
  let colorType = 0;
  let bitDepth = 0;
  const idat = [];
  while (pos < buffer.length) {
    const len = buffer.readUInt32BE(pos);
    const type = buffer.toString('ascii', pos + 4, pos + 8);
    const data = buffer.subarray(pos + 8, pos + 8 + len);
    pos += 12 + len;
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
    } else if (type === 'IDAT') {
      idat.push(data);
    } else if (type === 'IEND') {
      break;
    }
  }
  if (bitDepth !== 8 || (colorType !== 6 && colorType !== 2)) {
    throw new Error('unsupported PNG for pixel probe');
  }
  const bpp = colorType === 6 ? 4 : 3;
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const stride = width * bpp;
  const out = Buffer.alloc(width * height * bpp);
  let prev = Buffer.alloc(stride);
  let offset = 0;
  for (let y = 0; y < height; y += 1) {
    const filter = raw[offset];
    offset += 1;
    const row = raw.subarray(offset, offset + stride);
    offset += stride;
    const cur = Buffer.alloc(stride);
    for (let i = 0; i < stride; i += 1) {
      const a = i >= bpp ? cur[i - bpp] : 0;
      const b = prev[i];
      const c = i >= bpp ? prev[i - bpp] : 0;
      let value = row[i];
      if (filter === 1) value = (value + a) & 255;
      else if (filter === 2) value = (value + b) & 255;
      else if (filter === 3) value = (value + ((a + b) >> 1)) & 255;
      else if (filter === 4) {
        const pa = Math.abs(b - c);
        const pb = Math.abs(a - c);
        const pc = Math.abs(a + b - 2 * c);
        value = (value + (pa <= pb && pa <= pc ? a : pb <= pc ? b : c)) & 255;
      }
      cur[i] = value;
    }
    cur.copy(out, y * stride);
    prev = cur;
  }
  return { width, height, bpp, data: out };
}

function sampleLogical(image, lx, ly) {
  const x = Math.min(image.width - 1, Math.max(0, Math.floor((lx / 960) * image.width)));
  const y = Math.min(image.height - 1, Math.max(0, Math.floor((ly / 540) * image.height)));
  const index = (y * image.width + x) * image.bpp;
  return [image.data[index], image.data[index + 1], image.data[index + 2]];
}

function nearColor(actual, expected, tolerance = 14) {
  return actual.every((value, index) => Math.abs(value - expected[index]) <= tolerance);
}

async function regionHash(canvas, lx0, ly0, lx1, ly1) {
  const image = decodePng(await canvas.screenshot());
  let hash = 2166136261 >>> 0;
  for (let ly = ly0; ly < ly1; ly += 2) {
    for (let lx = lx0; lx < lx1; lx += 2) {
      const [r, g, b] = sampleLogical(image, lx, ly);
      hash ^= r; hash = Math.imul(hash, 16777619) >>> 0;
      hash ^= g; hash = Math.imul(hash, 16777619) >>> 0;
      hash ^= b; hash = Math.imul(hash, 16777619) >>> 0;
    }
  }
  return hash;
}

// The anchored port panel fills logical (20, 200) with INK when docked. At sea
// this point is water/island; used to prove real arrival without calling any
// game action from JavaScript.
async function portPanelVisible(canvas) {
  const image = decodePng(await canvas.screenshot());
  return nearColor(sampleLogical(image, 20, 200), [12, 30, 39], 14);
}

async function waitFrames(page, count) {
  const start = await page.evaluate(() => globalThis.__frameCount);
  await page.waitForFunction(target => globalThis.__frameCount >= target, start + count, { timeout: 10000 });
}

async function advance(page, _ms) {
  await waitFrames(page, 2);
}

async function newPage(context, errors) {
  const page = await context.newPage();
  page.on('pageerror', error => errors.push(String(error)));
  page.on('console', message => {
    if (message.type() === 'error') errors.push(message.text());
  });
  await page.addInitScript(() => {
    globalThis.__frameCount = 0;
    globalThis.__frameTimes = [];
    const submit = GPUQueue.prototype.submit;
    GPUQueue.prototype.submit = function (...callArgs) {
      globalThis.__frameCount += 1;
      if (globalThis.__frameTimes.length < 4000) globalThis.__frameTimes.push(performance.now());
      return submit.apply(this, callArgs);
    };
  });
  await page.goto(url);
  await page.waitForFunction(() => globalThis.__frameTimes.length > 30);
  return page;
}

async function desktopMouseFlow(browser) {
  const errors = [];
  const context = await browser.newContext({
    viewport: { width: 1500, height: 950 },
    deviceScaleFactor: 1,
  });
  const page = await newPage(context, errors);
  const box = await page.locator('canvas').boundingBox();
  const at = mapper(box);
  const canvas = page.locator('canvas');
  const shot = async name => await canvas.screenshot({ path: path.join(output, `mouse-${name}.png`) });
  const click = async (lx, ly) => {
    const p = at(lx, ly);
    await page.mouse.move(p.x, p.y);
    await waitFrames(page, 2);
    await page.mouse.click(p.x, p.y);
    await waitFrames(page, 2);
  };
  const hold = async (lx, ly) => {
    const p = at(lx, ly);
    await page.mouse.move(p.x, p.y);
    await page.mouse.down();
    await advance(page, 50);
    await page.mouse.up();
    await advance(page, 50);
  };

  await shot('01-menu');
  // Options -> Affichage -> show virtual helm for mouse-only play.
  await click(284, 410);
  await click(480, 268);
  await click(480, 342);
  await click(480, 384);
  await click(480, 352);
  await click(284, 368);
  await shot('02-briefing');
  await click(480, 313);
  await shot('03-world-virtual-controls');

  // Tavern: accept the Port-Brise -> Port-Phare contract.
  await click(191, 507);
  await shot('04-tavern-basile');
  await click(586, 264);
  await shot('05-tavern-mara-offer');
  await click(438, 485);
  await shot('06-tavern-contract-accepted');
  await click(876, 300);

  // Market: buy eight SUCRE with pointer buttons (+5, +, +).
  await click(69, 507);
  const marketBefore = await shot('07-market-before');
  await click(639, 197);
  await click(597, 197);
  await click(597, 197);
  await shot('08-market-quantity-8');
  await click(666, 269);
  const marketAfter = await shot('09-market-bought');
  assert.notEqual(Buffer.compare(marketBefore, marketAfter), 0, 'cargo cells did not change after purchase');
  await click(874, 38);

  // Mouse-only helm with the visible GPE touch controls.
  const UP = [52.5, 370];
  const DOWN = [52.5, 425];
  const LEFT = [25, 397.5];
  const RIGHT = [80, 397.5];
  await hold(...RIGHT);
  await hold(...RIGHT);
  await hold(...UP);
  await page.waitForTimeout(5100);
  await hold(...DOWN);
  await hold(...LEFT);
  await hold(...LEFT);
  await hold(...UP);
  await page.waitForTimeout(7580);
  await hold(...DOWN);
  await hold(...LEFT);
  await hold(...LEFT);
  await hold(...LEFT);
  await hold(...LEFT);
  await hold(...UP);
  await page.waitForTimeout(5000);
  const mouseDocked = await portPanelVisible(canvas);
  await shot('12-port-phare-docked');
  assert.equal(mouseDocked, true, 'mouse helm did not dock at Port-Phare');

  // Deliver with the mouse; a second click accepts the new local offer, never
  // paying the previous reward again (Rust tests assert the single credit).
  await click(191, 507);
  await click(586, 264);
  const beforeDelivery = await shot('13-phare-mara-ready');
  await click(438, 485);
  const afterDelivery = await shot('14-phare-mara-delivered');
  assert.notEqual(Buffer.compare(beforeDelivery, afterDelivery), 0, 'delivery gave no visible result');
  await click(438, 485);
  await shot('15-phare-mara-second-offer');
  await click(876, 300);
  await shot('16-hud-after-delivery');

  // Journal and chart have visible return buttons.
  await click(402, 507);
  await shot('17-journal');
  await click(832, 43);
  await click(302, 507);
  await shot('18-chart');
  await click(721, 21);
  await shot('19-back-to-world');

  assert.deepEqual(errors, []);
  const frames = await page.evaluate(() => globalThis.__frameCount);
  await context.close();
  return { frames, errors };
}

async function mobileTouchFlow(browser) {
  const errors = [];
  const context = await browser.newContext({
    viewport: { width: 844, height: 390 },
    deviceScaleFactor: 2,
    hasTouch: true,
    isMobile: true,
  });
  const page = await newPage(context, errors);
  const box = await page.locator('canvas').boundingBox();
  const at = mapper(box);
  const canvas = page.locator('canvas');
  const shot = async name => await canvas.screenshot({ path: path.join(output, `touch-${name}.png`) });
  const client = await context.newCDPSession(page);
  // Real Chromium touch events: CDP Input.dispatchTouchEvent generates
  // pointerdown/up with pointerType "touch" and touchstart/end, which winit web
  // converts to GPE Input::touches. One finger per event here, two fingers for
  // the explicit multitouch check below.
  const dispatch = (type, points) => client.send('Input.dispatchTouchEvent', {
    type,
    touchPoints: points.map(point => ({
      x: point.x,
      y: point.y,
      id: point.id ?? 0,
      radiusX: 4,
      radiusY: 4,
      force: 1,
    })),
  });
  const tap = async (lx, ly) => {
    const p = at(lx, ly);
    await dispatch('touchStart', [p]);
    await waitFrames(page, 2);
    await dispatch('touchEnd', []);
    await waitFrames(page, 2);
  };

  await shot('01-menu');
  await tap(284, 368);
  await shot('02-briefing');
  await tap(480, 313);
  await shot('03-world-docked');

  // Tavern + contract + market by finger taps only.
  await tap(191, 507);
  await shot('04-tavern-basile');
  await tap(586, 264);
  const beforeContract = await shot('05-tavern-mara-offer');
  await tap(438, 485);
  const afterContract = await shot('06-tavern-contract-accepted');
  assert.notEqual(Buffer.compare(beforeContract, afterContract), 0, 'contract acceptance has no feedback');
  await tap(876, 300);
  await waitFrames(page, 2);
  await tap(69, 507);
  const marketBefore = await shot('07-market');
  await tap(639, 197);
  await tap(597, 197);
  await tap(597, 197);
  await shot('08-market-quantity-8');
  await tap(666, 269);
  const marketAfter = await shot('09-market-bought');
  assert.notEqual(Buffer.compare(marketBefore, marketAfter), 0, 'touch purchase did not update cargo');
  await tap(874, 38);
  await waitFrames(page, 2);

  const RIGHT = [80, 397.5];
  const UP = [52.5, 370];
  const DOWN = [52.5, 425];
  const LEFT = [25, 397.5];
  const FACE_J = [878, 318];

  // Finger-only helm: sail to Port-Phare using the GPE touch controls.
  // Virtual helm commands are edge-triggered, so one tap is one turn step.
  await tap(...RIGHT);
  await tap(...RIGHT);
  await tap(...UP);
  await page.waitForTimeout(5100);
  await tap(...DOWN);
  await tap(...LEFT);
  await tap(...LEFT);
  await tap(...UP);
  await page.waitForTimeout(7580);
  await tap(...DOWN);
  await tap(...LEFT);
  await tap(...LEFT);
  await tap(...LEFT);
  await tap(...LEFT);
  await tap(...UP);
  await page.waitForTimeout(5000);
  const touchDocked = await portPanelVisible(canvas);
  await shot('14-port-phare-docked');
  assert.equal(touchDocked, true, 'touch helm did not dock at Port-Phare');

  // Deliver by finger tap.
  await tap(191, 507);
  await tap(586, 264);
  const beforeDelivery = await shot('15-phare-mara-ready');
  await tap(438, 485);
  const afterDelivery = await shot('16-phare-mara-delivered');
  assert.notEqual(Buffer.compare(beforeDelivery, afterDelivery), 0, 'touch delivery gave no visible result');
  await tap(876, 300);
  await shot('17-hud-after-delivery');

  // Multitouch: steer right and tap journal in the same gesture. Modal must
  // open, then releasing everything must leave no helm input held.
  const rightPoint = { ...at(...RIGHT), id: 0 };
  const journalPoint = { ...at(...FACE_J), id: 1 };
  await dispatch('touchStart', [rightPoint]);
  await waitFrames(page, 2);
  await dispatch('touchStart', [rightPoint, journalPoint]);
  await waitFrames(page, 2);
  await shot('18-multitouch-journal');
  await dispatch('touchEnd', []);
  await waitFrames(page, 2);
  await shot('19-journal-from-multitouch');
  await tap(832, 43);
  await waitFrames(page, 2);
  const capBefore = await regionHash(canvas, 0, 452, 120, 500);
  await page.waitForTimeout(650);
  const capAfter = await regionHash(canvas, 0, 452, 120, 500);
  assert.equal(capBefore, capAfter, 'multitouch release left a helm action held');

  await tap(402, 507);
  await shot('20-journal');
  await tap(832, 43);
  await tap(302, 507);
  await shot('21-chart');
  await tap(721, 21);
  await shot('22-back-to-world');

  await page.setViewportSize({ width: 390, height: 844 });
  await waitFrames(page, 2);
  const portraitHint = await page.evaluate(() =>
    getComputedStyle(document.querySelector('#rotate')).display
  );
  assert.equal(portraitHint, 'flex', 'portrait rotation hint must be visible');
  await page.screenshot({ path: path.join(output, 'touch-23-portrait-hint.png') });

  assert.deepEqual(errors, []);
  const frames = await page.evaluate(() => globalThis.__frameCount);
  await context.close();
  return { frames, errors };
}

async function dprAndResizeCheck(browser) {
  const errors = [];
  const context = await browser.newContext({
    viewport: { width: 1100, height: 700 },
    deviceScaleFactor: 2,
  });
  const page = await newPage(context, errors);
  let box = await page.locator('canvas').boundingBox();
  let at = mapper(box);
  const menuShot = await page.locator('canvas').screenshot();
  await page.mouse.click(at(284, 368).x, at(284, 368).y);
  await waitFrames(page, 2);
  const briefing = await page.locator('canvas').screenshot();
  assert.notEqual(Buffer.compare(briefing, menuShot), 0, 'DPR 2 click did not open briefing');
  await page.setViewportSize({ width: 1000, height: 640 });
  await waitFrames(page, 2);
  box = await page.locator('canvas').boundingBox();
  at = mapper(box);
  await page.mouse.click(at(480, 313).x, at(480, 313).y);
  await waitFrames(page, 2);
  await page.locator('canvas').screenshot({
    path: path.join(output, 'dpr2-resized-world.png'),
  });
  assert.deepEqual(errors, []);
  await context.close();
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_EXECUTABLE || undefined, headless: process.env.HEADED !== '1', args });
  try {
    const mouse = await desktopMouseFlow(browser);
    const touch = await mobileTouchFlow(browser);
    await dprAndResizeCheck(browser);
    console.log(JSON.stringify({
      browser: browser.version(),
      mouse,
      touch,
      screenshots: output,
    }, null, 2));
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
