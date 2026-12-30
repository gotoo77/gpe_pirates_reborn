const { chromium } = require(process.env.PLAYWRIGHT_MODULE);
(async () => {
  const browser = await chromium.launch({
    headless: true,
    args: ['--enable-unsafe-webgpu', '--use-angle=swiftshader', '--use-vulkan=swiftshader', '--enable-features=Vulkan'],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1500, height: 950 } });
    const errors = [];
    page.on('pageerror', e => errors.push(String(e)));
    page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
    await page.addInitScript(() => {
      globalThis.__audio = { contexts: [], starts: 0, stops: 0, resumes: 0 };
      const AC = window.AudioContext;
      if (AC) {
        window.AudioContext = class extends AC {
          constructor(...args) { super(...args); globalThis.__audio.contexts.push(this); }
          resume() { globalThis.__audio.resumes += 1; return super.resume(); }
        };
      }
      const start = AudioBufferSourceNode.prototype.start;
      AudioBufferSourceNode.prototype.start = function (...args) { globalThis.__audio.starts += 1; return start.apply(this, args); };
      const stop = AudioBufferSourceNode.prototype.stop;
      AudioBufferSourceNode.prototype.stop = function (...args) { globalThis.__audio.stops += 1; return stop.apply(this, args); };
    });
    await page.goto('http://127.0.0.1:8765');
    await page.waitForTimeout(1200);
    const before = await page.evaluate(() => ({
      starts: globalThis.__audio.starts,
      stops: globalThis.__audio.stops,
      resumes: globalThis.__audio.resumes,
      states: globalThis.__audio.contexts.map(c => c.state),
    }));
    const canvas = page.locator('canvas');
    await canvas.click();
    await page.waitForTimeout(600);
    const afterClick = await page.evaluate(() => ({
      starts: globalThis.__audio.starts,
      stops: globalThis.__audio.stops,
      resumes: globalThis.__audio.resumes,
      states: globalThis.__audio.contexts.map(c => c.state),
    }));
    await page.keyboard.press('Enter');
    await page.waitForTimeout(400);
    const afterEnter = await page.evaluate(() => ({
      starts: globalThis.__audio.starts,
      stops: globalThis.__audio.stops,
      resumes: globalThis.__audio.resumes,
      states: globalThis.__audio.contexts.map(c => c.state),
    }));
    console.log(JSON.stringify({ before, afterClick, afterEnter, errors }, null, 2));
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });
