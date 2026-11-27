/**
 * Smoke test for the embedding example (private/other-web/): boots the page, clicks Speak on a
 * kanji sentence, and asserts the transcription and that the voice actually sounded.
 * Run with the example's server already up: bun private/other-web/smoke.ts
 */
import { chromium } from "playwright-core";

const browser = await chromium.launch({ headless: true, args: ["--autoplay-policy=no-user-gesture-required"] });
const page = await browser.newPage({ viewport: { width: 720, height: 560 } });
const errors: string[] = [];
page.on("pageerror", (e) => errors.push(`pageerror: ${e.message}`));
page.on("console", (m) => m.type() === "error" && errors.push(`console: ${m.text()}`));
await page.goto("http://127.0.0.1:5321/", { waitUntil: "networkidle" });
await page.waitForFunction(
  () => (document.getElementById("status") as HTMLElement | null)?.textContent?.includes("ready"),
  null,
  { timeout: 15000 },
);
await page.locator("#text").fill("桜。");
await page.locator("#speak").click();
await page.waitForTimeout(300);
const rms = await page.evaluate(() => (window as unknown as { __voice: { engine: { latest: { t: { outRms: number } } | null } } }).__voice.engine?.latest?.t.outRms ?? -1);
const out = await page.locator("#out").textContent();
// the voice presets: pick one from the chip row (the elderly voice, the body blend + source
// furthest from the default), speak again, and the page must still transcribe and sound
await page.locator("#voices button", { hasText: "Elderly man" }).click();
await page.waitForTimeout(200);
await page.locator("#speak").click();
await page.waitForTimeout(300);
let rmsPreset = -1;
for (let i = 0; i < 6; i++) {
  await page.waitForTimeout(100);
  rmsPreset = Math.max(rmsPreset, await page.evaluate(() => (window as unknown as { __voice: { engine: { latest: { t: { outRms: number } } | null } } }).__voice.engine?.latest?.t.outRms ?? -1));
}
const outPreset = await page.locator("#out").textContent();
const presetOk = rmsPreset > 0.01 && !!outPreset?.includes("sakɯɾa");
console.log(`preset: rms ${rmsPreset.toFixed(4)}, out ${JSON.stringify(outPreset)}`);
// the sound-effect window: kana as a score, separate from the speech box. ドーン must sound
await page.locator("#sfxText").fill("ドーン!");
await page.locator("#sfx").click();
let rmsSfx = -1;
for (let i = 0; i < 6; i++) {
  await page.waitForTimeout(120);
  rmsSfx = Math.max(rmsSfx, await page.evaluate(() => (window as unknown as { __voice: { engine: { latest: { t: { outRms: number } } | null } } }).__voice.engine?.latest?.t.outRms ?? -1));
}
console.log(`sfx: rms ${rmsSfx.toFixed(4)}`);
const sfxOk = rmsSfx > 0.01;
const failed = !(rms > 0.01) || !out?.includes("sakɯɾa") || !presetOk || !sfxOk || errors.length > 0;
console.log(`out: ${JSON.stringify(out)}`);
console.log(`rms: ${rms.toFixed(4)}`);
console.log(`errors: ${errors.length ? errors : "none"}`);
console.log(failed ? "FAIL" : "PASS");
await browser.close();
process.exit(failed ? 1 : 0);
