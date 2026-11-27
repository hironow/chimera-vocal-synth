#!/usr/bin/env bun
/**
 * Export the embedding example as a handover (private/other-web/dist/ + zip) in one command:
 * `bun build-other-web.ts`
 *
 * The kit's sources are tracked (index.html, main.ts with its __voice handle, smoke.ts, the docs);
 * this script is what turns them into the handover, and it refuses to run against a broken kit —
 * a missing source is a broken checkout, not something to skip silently. The handover carries the
 * readable kit too: the sources ride along in dist/reference/ next to the minified bundle, so a
 * recipient of dist/ alone can still read how the embedding works.
 *
 * Steps: check the kit's sources are present, rebuild the engine wasm, sync the dictionaries (with
 * their licence files) the example fetches, vite-build the example, copy the reference sources
 * into dist, smoke the built page, zip the result.
 *
 * Size rule: the kit folder keeps exactly one copy of the dictionary (in dist/). The zip lands
 * beside the kit (private/chimera-embed.zip), and the build-time copy under the example's public/
 * is removed after the build — so zipping the whole private/other-web/ folder for a full handover
 * (sources + docs + dist) stays near 24 MB instead of doubling the 10.5 MB data.
 *
 * The trap this exists for: dist/ is only as fresh as its inputs — a stale src/wasm/chimera.wasm
 * or a drifted public/data dictionary would ship silently. So the script rebuilds and re-syncs
 * both before the build, and the smoke runs against the built page, not the dev server.
 */
import { $ } from "bun";
import fs from "node:fs";

const root = import.meta.dir;
const ex = `${root}/private/other-web`;
const fail = (m: string): never => {
  console.error(`build-other-web: ${m}`);
  process.exit(1);
};

// the kit's sources are the script's tracked inputs; from a fresh clone they are here, and if one
// is gone the build must say so instead of packaging a half kit
console.log("0/6 the kit's sources");
const kitSources = ["index.html", "main.ts", "vite.config.ts", "smoke.ts", "README.md", "PROMPT.md"];
// the two designs the kit's windows rest on: the SFX mapping and the speech reading. The handover
// must be self-sufficient — a recipient following the README's pointers must find the documents
const kitDesigns = ["docs/designs/sfx.md", "docs/designs/japanese-kana.md"];
for (const f of [...kitSources.map((f) => `private/other-web/${f}`), ...kitDesigns])
  if (!(await Bun.file(`${root}/${f}`).exists())) fail(`${f} is missing (git restore)`);

// an old preview or dev server of the example would let the smoke pass against stale files
await $`pkill -f "vite preview --config private/other-web"`.quiet().nothrow();
await $`pkill -f "vite --config private/other-web"`.quiet().nothrow();

console.log("1/5 engine wasm");
await $`bun run wasm`.cwd(root).quiet();

console.log("2/5 dictionaries the example fetches (with their licence files)");
await $`mkdir -p ${ex}/public/data/lindera-ipadic`.quiet();
for (const f of ["cmudict.txt.gz", "CMUDICT-LICENSE.txt", ...fs.readdirSync("public/data/lindera-ipadic").map((n) => `lindera-ipadic/${n}`)]) {
  if (!(await Bun.file(`${root}/public/data/${f}`).exists())) fail(`public/data/${f} is missing (run tools/build-*.ts)`);
  await $`cp ${root}/public/data/${f} ${ex}/public/data/${f}`.quiet();
}
await $`rm -f ${ex}/public/data/japanese.txt.gz ${ex}/public/data/JMDICT-LICENSE.txt`.quiet();

console.log("3/6 vite build");
await $`bunx vite build --config private/other-web/vite.config.ts`.cwd(root).quiet();

console.log("4/6 the reference sources into dist");
await $`mkdir -p ${ex}/dist/reference/designs`;
for (const f of kitSources) await $`cp ${ex}/${f} ${ex}/dist/reference/${f}`.quiet();
for (const f of kitDesigns) await $`cp ${root}/${f} ${ex}/dist/reference/designs/${f.split("/").pop()}`.quiet();

console.log("5/6 smoke the built page (not the dev server)");
const preview = Bun.spawn(["bunx", "vite", "preview", "--config", "private/other-web/vite.config.ts"], {
  cwd: root,
  stdout: "pipe",
  stderr: "pipe",
});
let up = false;
for (let i = 0; i < 60 && !up; i++) {
  await Bun.sleep(200);
  up = await fetch("http://127.0.0.1:5321/", { signal: AbortSignal.timeout(400) })
    .then((r) => r.ok)
    .catch(() => false);
}
if (!up) {
  preview.kill();
  fail("the preview server did not come up on 127.0.0.1:5321");
}
const smoke = Bun.spawnSync(["bun", `${ex}/smoke.ts`], { cwd: root, stdout: "inherit", stderr: "inherit" });
preview.kill();
if (smoke.exitCode !== 0) fail("the smoke test failed against the build (see the output above)");

console.log("6/6 zip the dist beside the kit, drop the build-time data copy");
const zipPath = `${root}/private/chimera-embed.zip`;
await $`rm -f ${ex}/chimera-embed.zip ${zipPath} && cd ${ex} && zip -rq ${zipPath} dist -x "*.DS_Store"`.quiet().nothrow();
await $`rm -rf ${ex}/public`.quiet();

console.log((await $`du -sh ${ex}/dist`.quiet()).stdout.toString().trim());
const zip = Bun.file(zipPath);
if (await zip.exists()) console.log(`zip: ${(zip.size / 1e6).toFixed(1)} MB (private/chimera-embed.zip)`);
console.log("done: hand over private/other-web/dist/ — the readable kit is in dist/reference/, and the licence files inside are part of the deal");
