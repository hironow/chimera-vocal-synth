/**
 * Kanji the kana reader skips, so the page can say what wasn't read. The engine reads kana only
 * (docs/designs/japanese-kana.md); IME output is mostly kanji and kana mixed.
 */
export function kanjiRuns(text: string): string[] {
  return [...new Set(text.match(/\p{Script=Han}+/gu) ?? [])];
}
