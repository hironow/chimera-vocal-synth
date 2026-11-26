/**
 * Build the Japanese front end's kanji dictionary shipped to the browser (and read by the CLI).
 * Usage: bun tools/build-japanese.ts   (downloads the pinned release below)
 * Output: public/data/japanese.txt.gz, lines "漢字<TAB>かんじ" — the kanji form (any mix of kanji
 * and kana, as JMdict writes it) and the kana reading it is sung as. The front end
 * (phonetics/japanese_kanji.rs) longest-matches whole words against these keys, so a reading is
 * the word's own, not a per-character guess: 車 is くるま and 面白い おもしろい. Inflected forms
 * the dictionary lacks (行った) stay unread — type kana or furigana (運命《さだめ》) for them.
 *
 * Source: scriptin/jmdict-simplified's conversion of JMdict_e (release pinned below; the JSON
 * carries the JMdict date it was built from). JMdict is © the Electronic Dictionary Research and
 * Development Group, CC BY-SA 4.0 — see public/data/JMDICT-LICENSE.txt; this derived file is
 * distributed under the same licence. Only entries marked common (JMdict's news/ichi/spec/gai/nf
 * priorities) are kept, each kanji form with the first kana reading that applies to it.
 */
import { gunzipSync, gzipSync } from "node:zlib";
import { writeFileSync } from "node:fs";

const RELEASE = "https://github.com/scriptin/jmdict-simplified/releases/download/3.6.2%2B20261123231529";
const DICT = `${RELEASE}/jmdict-eng-3.6.2%2B20261123231529.json.tgz`;
const JMDICT_DATE = "2026-11-23";

const isHan = (c: string) => /[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff]/.test(c);
/** A dictionary key: kanji (and kana in a mixed form), but nothing else — Latin letters, 〃, long
 * marks among katakana words are not claimable words. */
const isKey = (s: string) => s.length >= 1 && s.length <= 12 && [...s].every((c) => isHan(c) || /[\u3041-\u3096\u30FC]/.test(c));

const get = async (url: string) => {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  return r.arrayBuffer();
};

const tar = gunzipSync(Buffer.from(await get(DICT)));
// inside the tar: one file, 512-byte header, the plain JSON; the size sits at byte 124 as octal ASCII
const size = parseInt(tar.subarray(124, 136).toString("ascii").replace(/[^0-7]/g, ""), 8);
const json = JSON.parse(new TextDecoder().decode(tar.subarray(512, 512 + size)));
if (json.version !== "3.6.2" || json.dictDate !== JMDICT_DATE) {
  throw new Error(`unexpected dictionary version: ${JSON.stringify(json.version)} ${json.dictDate}`);
}

const lines: string[] = [];
const seen = new Set<string>();
for (const w of json.words as any[]) {
  const kanji = (w.kanji ?? []).filter((k: any) => k.common).map((k: any) => k.text as string);
  if (!kanji.length) continue;
  const kana = w.kana ?? [];
  for (const key of kanji) {
    if (!isKey(key) || seen.has(key)) continue;
    // the first reading that applies to this kanji form, common ones first
    const applies = (k: any) => k.appliesToKanji.includes("*") || k.appliesToKanji.includes(key);
    const reading =
      kana.find((k: any) => k.common && applies(k)) ?? kana.find((k: any) => applies(k));
    if (!reading) continue;
    seen.add(key);
    lines.push(`${key}\t${reading.text}`);
  }
}
lines.sort();
const out = lines.join("\n") + "\n";
const gz = gzipSync(out);
writeFileSync("public/data/japanese.txt.gz", gz);
console.log(`${lines.length} words, raw ${out.length} bytes, gz ${gz.length} bytes (JMdict ${JMDICT_DATE})`);
