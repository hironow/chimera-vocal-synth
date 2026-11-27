/**
 * The morphological reader's dictionary: lindera's prebuilt IPADIC, downloaded from the pinned
 * release, its nine components gzipped into public/data/lindera-ipadic/ (the one place the
 * browser's lazy fetch and the CLI's loader both read). The components are a build product —
 * committed, because the tests and the gates need them on a fresh clone; regenerate when lindera
 * or the dictionary moves (the reader validates the format version, so a mismatch fails loudly).
 *
 * Licences that travel with it: lindera (MIT), the dictionary mecab-ipadic
 * (© NAIST, with ICOT Free Software entries — use/reproduction/distribution permitted with the
 * notice and the no-warranty paragraphs attached; NOTICE.txt ships alongside the components).
 *
 * Usage: bun tools/build-lindera.ts
 */
import { $ } from "bun";

const RELEASE = "https://github.com/lindera/lindera/releases/download/v7.0.0/lindera-ipadic-7.0.0.zip";
const DIR = "public/data/lindera-ipadic";
const COMPONENTS = [
  "metadata.json",
  "dict.trie",
  "dict.valsidx",
  "dict.vals",
  "dict.wordsidx",
  "dict.words",
  "matrix.mtx",
  "char_def.bin",
  "unk.bin",
] as const;

const work = "target/lindera-ipadic-work";
await $`rm -rf ${work} && mkdir -p ${work} ${DIR}`.quiet();

console.log(`fetching ${RELEASE}`);
const zip = `${work}/ipadic.zip`;
await $`curl -sL -o ${zip} ${RELEASE}`;
const got = await $`ls -la ${zip}`.quiet();
console.log(got.text().trim());

await $`unzip -oq ${zip} -d ${work}`;
// the zip's inner directory name follows the release: lindera-ipadic-7.0.0/lindera-ipadic/…
const inner = (await $`find ${work} -name metadata.json`.quiet()).text().trim().split("\n")[0];
if (!inner) throw new Error("the release zip has no metadata.json where expected");
const built = inner.replace("/metadata.json", "");
console.log(`built dictionary: ${built}`);

for (const name of COMPONENTS) {
  await $`gzip -c ${built}/${name} > ${DIR}/${name}.gz`;
}
await $`cp ${built}/NOTICE.txt ${DIR}/NOTICE.txt 2>/dev/null || true`;

let total = 0;
for (const name of COMPONENTS) {
  const f = Bun.file(`${DIR}/${name}.gz`);
  if (!(await f.exists())) throw new Error(`${name}.gz was not written`);
  total += f.size;
  console.log(`  ${name}.gz  ${(f.size / 1e6).toFixed(2)} MB`);
}
console.log(`total ${(total / 1e6).toFixed(2)} MB in ${DIR}/ (compressed; ~45 MB as bytes)`);
await $`rm -rf ${work}`.quiet();
