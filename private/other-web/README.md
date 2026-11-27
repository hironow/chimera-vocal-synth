# CHIMERA を別の web frontend に組み込む（private/other-web/）

このディレクトリは**動く証拠と手順書**。ソース（index.html・main.ts・smoke.ts・この文書）は
git管理下にあり、`build-other-web.ts` がそこから配布物（dist/ と zip — gitignore対象）を作る。
React を一切使わない第二のフロントエンドが、このリポジトリのエンジン（wasm）と音声層だけを借りて
発話し、実機で検証済み（2026-11-27:
`桜。` → `/sakɯɾa/`、rms 0.071、コンソールエラー 0 — `bun private/other-web/smoke.ts`）。

```
private/other-web/
├── index.html      ページ（テキストボックス + Speak/Stop + 転写表示）
├── main.ts         埋め込み本体（3ステップ。下記「手順」と「知るべきこと」＋声プリセットのチップ行）
├── vite.config.ts  単独で動く設定（この例専用の data だけをビルドに載せる）
├── smoke.ts        スモークテスト（起動 → クリック → 転写と rms を主張）
├── dist/           他者にそのまま渡せるビルド成果物（下記「配布物」）
├── PROMPT.md       正確に読める日本語を渡すための指示文（下記「使うシーン」）
└── README.md       この文書
```

（`public/data/` はビルド中だけ `build-other-web.ts` が作る辞書の同期用コピーで、終了後に消える。
辞書の実体は `dist/data/` とリポジトリの `public/data/` の2箇所だけ — フォルダ内で3重に持たない。）

## 配布物（dist/ — 他者にそのまま渡せる）

**`bun build-other-web.ts`（リポジトリのroot）一括で作る**: エンジンwasmの再構築 → 例が取得する
2辞書（とライセンスファイル）の同期 → vite build → **ビルド物そのものへのsmoke** → zip。作り直さずに
手でやるなら `bunx vite build --config private/other-web/vite.config.ts`（ただし wasm と辞書は手動同期）。
成果は **自己完結 約12 MB**（wasm 1.5 MB + 形態素辞書 約10.5 MB）で、zip は**キットの隣
`private/chimera-embed.zip`**（約11.4 MB）に置かれる:

```
dist/
├── index.html
├── assets/  chimera.wasm (1.5 MB) + AudioEngine/engine/processor/index の js 計 28 KB 程度
├── data/    cmudict.txt.gz + lindera-ipadic/（形態素辞書の9コンポーネント + NOTICE.txt）
│            + それぞれのライセンスファイル
└── reference/  このキットの読めるソース一式（main.ts・smoke.ts・この文書ほか6ファイル）。
               minify後のバンドルと並べて、組み込み方の参照コードとして届く
```

JS 全体が約 28 KB なのが依存の証明でもある（React も three も入らない）。静的サーバに
`dist/` を置くだけで動く（`vite preview` でもどのサーバでも）。**辞書のライセンスファイルが
入ったまま配布すること**（上の「商用利用」の義務）。中身を更新したら再度 `bun build-other-web.ts`
を回す（wasm と辞書を同期してからビルドし、ビルド物を smoke してくれる。wire の対更新は
「知るべきこと」5）。

**キット全体（ソース・文書・実行物）を1つのzipにして渡す**ときは、このフォルダをそのまま
zip にする。辞書の実体が dist/ にしかないので **フォルダ約12 MB ＋ zip約11.5 MB ≒ 23.5 MB** に
収まる（32 MB の目安内。昔のように public/data と dist と zip に辞書が3重にあると、zipした瞬間に
35 MB を超えていた）。

配布物は例が実際に取得する2辞書に絞ってある（アプリの public/ 全体は fonts や plugin インストー
ラを含むので載せない。Mandarin の歌詞辞書が必要になったら `public/data/mandarin.txt.gz` と
`MANDARIN-PINYIN-LICENSE.txt` を足す）。

検証済み（2026-11-27）: `vite preview` + smoke → `桜。` → `/sakɯɾa/`、rms 0.038、エラー 0。

## 声のプリセット（アプリと共有）

`src/wasm/voice-presets.ts` の12の内蔵声はアプリとこの例で同じもの。**People**（Young man /
Middle-aged man / Elderly man / Young woman / Mature woman / Child）と **Voices**（Whisper /
Falsetto / Deep bass / Husky woman / Nasal / Adolescent boy）の2ファミリーで、その分類はプリセット自身の
`group` 順が持っている。ページはチップ行で全12声を見せ、1タップで切り替える（selectは12声を
1クリックの奥に隠すので採用しなかった）。先頭の Adult male が既定の声への帰り道。

適用は `engine.setBody` → `setSource` → `setArtic` の順で生きている声に乗る（順序は
wasm/voice-presets.ts の文書のとおり。setBody が気道を作り直して既定 f0 を出し直すので、
プリセットの f0 は後に上書きする）。計画にも同じプリセットの body と f0 を渡す。自分のアプリでは
チップ1個ずつがそのまま使える。

### プリセットの一覧を知る手段

| 立ち位置 | 手段 |
|---|---|
| ページを見る人 | チップ行に全12声が見える（マウスを乗せると `note` が説明になる） |
| コードを書く人（ソースがある） | `import { VOICE_PRESETS } from "src/wasm/voice-presets.ts"` — name / group / note / body / source の入った型付き配列。純データなのでエンジンのロードなしで import できる |
| ソース無しで dist だけ受け取った人 | ページの `window.__voice.presets` に同じ配列がある（`__voice.voice` が今の声、`__voice.applyVoice(p)` がチップと同じ適用経路）。コンソールの一行: `__voice.presets.map(p => p.group + " / " + p.name)` |

## 効果音の窓口（仮SE、セリフとは別）

効果音は**セリフのテキストボックスとは別の窓口**（`#sfxText` + `Play effect`）。ここではかなは
言葉ではなく**音のスコア** — 辞書も韻律も語彙表も無く、モーラの音韻特徴がそのまま鳴る。
**指示の仕方（マッピング全体）**:

| かなの特徴 | 鳴り |
|---|---|
| 破裂音（k/t/p） | バースト（解放はスナップ） |
| 濁点（g/d/b） | ブーム — 閉鎖の背後で呟き、体は深く落ちる（無声より重い） |
| 摩擦音（s/sh/h） | 持続ブレスノイズ（濁点は下でハム） |
| 鼻音（n/m）・ん | 鼻からハム |
| 母音 | 大きさ: a 大きく低い → i 小さく高い（持続・ピッチ・音量） |
| ー | 直前の音を延長（9割モーラずつ） |
| っ | 硬カット＋声門封鎖（バーストの前なら溜めの閉鎖） |
| 同じモーラの反復 | ヒット間に間隔（ゴゴゴのロール） |
| すべての体 | アタック→減衰の音量輪郭とピッチ輪郭（衝撃は下降、小さい高い母音+ーは上昇） |

設計の全文は同梱の `reference/designs/sfx.md`。

埋め込む側のコードは1行の計画と既存のscheduleだけ:

```ts
const plan = eng.sfxPlan(text, body);   // かな列 → 自由タイミングのジェスチャ
engine.schedule({ gestures: plan.gestures, segments: plan.segments, end: plan.end });
```

声のチップ（BodyMix）は両方に効く（子供の体なら効果音も小さくなる）。かなが無い入力は沈黙し、
ステータスに案内が出る。

## 手順

```sh
# 0. 前提: リポジトリのルートで。ビルドから smoke まで一括
#    （辞書の同期、dist の再構築、ビルド物への smoke、zip をキットの隣に作るところまで）
bun build-other-web.ts

# 1. ビルド物を起動（ポート 5321。アプリの 5318 とは別）
bunx vite preview --config private/other-web/vite.config.ts

# 2. http://127.0.0.1:5321/ を開いて Speak（かな・漢字・英語が混ぜられる）
```

main.ts を編集して試すときも `bun build-other-web.ts` を回し直す。例の辞書（public/data/）は
ビルド後に消えるため、dev サーバ（`bunx vite`）には辞書が無く、かな・漢字が Not read になる。

## 借りている表面（この2層だけ。src/ui/ は使わない）

| 借りるもの | から | 役割 |
|---|---|---|
| `initChimera()`, `chimeraModule()` | `src/wasm/chimera.ts` | wasm のロードと JSON C ABI の `call()` |
| `EnglishG2P`, `JapaneseDict`, `japaneseUnread`, `hasHan`, `planPhrases` | `src/wasm/engine.ts` | 計画と G2P（かな・漢字はエンジン側で日本語として読む） |
| `engine`（AudioEngine シングルトン） | `src/audio/AudioEngine.ts` | AudioContext + worklet + `schedule()` |

例の流れ（アプリの Speak と同一）:

1. `await initChimera()` — **全てに先んじて**
2. `g2p.toPhrases(text)`（辞書は `load()` 遅延取得）→ `planPhrases(phrases, { body, t0: 0, rate, f0 })`
3. `engine.schedule({ gestures, segments, end })` — `await engine.start()` はユーザー操作の内側で

## 知るべきこと（落とし穴と約束事）

1. **起動順序が最も硬い規則。** facade（`src/wasm/engine.ts`）は import 時に engine を呼ぶ
   （module-level の `const CATALOG = call("catalog")`）。`initChimera()` が解決するまで
   facade を import しない。静的に import すると `engine not loaded` で即死する。
   例（`main.ts`）とアプリ（`src/main.tsx`）はどちらも then() の中で動的 import している。
2. **AudioContext はユーザー操作の内側で `start()`。** iOS Safari は後からの resume を拒否し
   （無音、エラーなし）、`build()` が resume を先に置いている理由。Speak ボタンのハンドラ内で。
3. **どのデバイスレートでも声は保つ。** AudioEngine は 48 kHz 固定で作り、ブラウザが
   リサンプルする（Bluetooth の 16 kHz でも Navier–Stokes の気道が破綻しない）。遅い端末は
   32 kHz に落とす内蔵の段がある。保証は `cargo test -p chimera --test engine the_voice_holds`。
4. **発話1回は 4,000 ジェスチャまで**（worklet の上限。かなの話し声で約 846 モーラ）。長文は
   分割して `schedule()` する。`replace`（既定 true）を false にすると直前の発話を切らずに
   積める（アプリは speak のたび replace 既定）。
5. **wire は対で変える。** TS の型（`src/wasm/wire.ts`）と wasm 側のレコード
   （`crates/chimera-wasm/src/lib.rs`）は同じ変更で更新し `LAYOUT_VERSION` を上げる。
   バラバラにすると転写や歌詞の解釈が静かに壊れる。
6. **辞書は遅延取得**（`/data/cmudict.txt.gz` 英語、`/data/mandarin.txt.gz` 中国語の歌詞、
   `/data/lindera-ipadic/` の9コンポーネント — 形態素読み（lindera + IPADIC）の辞書で、漢字を
   最初に読む時点で約10.5MBを一度だけ取得）。`load(url)` に URL を渡せば差し替え可。
   ライセンス: CMUdict（BSD系・Carnegie Mellon）、pinyin-data（MIT）、lindera（MIT）、
   **辞書 mecab-ipadic（© NAIST、ICOT Free Software 由来を含む）** —
   `public/data/lindera-ipadic/NOTICE.txt` を配布物にも同梱する。
7. **リアルタイムは worklet、計画は main スレッド。** engine の本体は worklet が自分の
   インスタンスで動かし（`chimeraModule()` を processorOptions で渡す）、main スレッドの
   `call()` は同期 JSON（計画・G2P・幾何）。音響スレッドから `call()` しない。
   エンジンの契約全般は `docs/rust-engine.md`（レンダリング中の割当禁止などは cargo test が強制）。
8. **facade が参照する src/ui/ は1つだけ**（`src/ui/creatureVisuals.ts` — import のない純データ）。
   React も three も引き込まない。
9. **ネイティブの先例がある。** `crates/chimera-plugin`（CLAP/VST3/AU）は同じ Rust エンジンを
   ホストに埋めている。web への埋め込みも同じ構図で、API の表面は上の表のとおり。

## 日本語の文章を用意するとき（PROMPT.md の出番）

組み込んだ声に読ませる日本語は、書き方で読みが決まる。**`PROMPT.md` はその指示文** —
サブエージェントやコンテンツ作者にそのまま渡せば、規則（フリガナ 漢字《かんじ》、二読み語の
注意、助詞）に沿って書き、デモページで検証してくる。

- **固定の文**（デモ・案内・ナレーション原稿）: 事前に PROMPT.md で用意して検証する。これが主の
  出番。読みが見える転写（`/…/`）と Not read 通知が確認の材料。
- **ユーザーが自由入力する場合**: テキストはそのまま渡す。読めない語は「Not read: …」の通知が
  ユーザーを案内する（読み上げを止める必要はない。周囲のかなは読める）。入力欄の近くに
  フリガナ記法の一行（漢字《かんじ》）を案内として置くのが親切。
- **芸術的読み・固有名詞**: 辞書に任せず、フリガナで明示する（運命《さだめ》、日本《にほん》）。
  二読み語（空く すく/あく）は必ずフリガナ。
- **かなだけの文**: は・へ は書いた通りに読まれるので、助詞は わ・え と書く（漢字を含む文では
  リーダーが ワ・エ に読むので不要）。

## 商用利用

**できる。** コードにもデータにも商用を禁止する条項はない。ただし義務が3種類ある:

| 素材 | ライセンス | 商用 | 組み込むときの義務 |
|---|---|---|---|
| エンジン（Rust/wasm）、TSファサード、音声層 | MIT（リポジトリ） | ✅ | 著作権表示とMIT本文を配布物に同梱 |
| 英語辞書 `cmudict.txt.gz` | BSD系（Carnegie Mellon） | ✅ | 著作権表示・免責条項の保持（`CMUDICT-LICENSE.txt` の3条件） |
| 中国語ピンイン辞書 `mandarin.txt.gz` | MIT（mozillazg pinyin-data） | ✅ | MIT本文と (c) の保持 |
| 形態素ライブラリ lindera | MIT | ✅ | MIT本文の同梱 |
| 形態素辞書 mecab-ipadic（`lindera-ipadic/`） | © NAIST（ICOT Free Software 由来を含む） | ✅（商用・再配布可） | 著作権表示と無保証の段落を付けて配布（`lindera-ipadic/NOTICE.txt` を同梱すれば済む形） |

昔使っていた JMdict 由来の辞書（CC BY-SA 4.0）は、読みの役を lindera+IPADIC に譲って撤去済み
（歴史に残るのみ）。現行の構成で share-alike の付く素材はない。

合成音声そのものはMITコードがユーザーのテキストから生成する出力で、コードのライセンスは出力を
制限しない。逆に、辞書ファイルを改変して配布する場合だけその改変版がCC BY-SAになる
（字を足す/引くなど）。留保: これはリポジトリ内のライセンス文書に基づく整理であって法的助言では
ない。製品として出す直前に、同梱するライセンスファイル一式（3つのLICENSE.txt＋MIT）の最終
確認をすること。

## 本当に別リポジトリに持っていくには

持つもの（同一コミットから取ること — wire 5 の理由）:

- `target/wasm32-unknown-unknown/release/chimera_wasm.wasm`（= `src/wasm/chimera.wasm`）
- `src/wasm/chimera.ts`（必要なら `engine.ts`, `types.ts`, `wire.ts` — 歌詞も読むなら）
- `src/audio/AudioEngine.ts` とその依存（`session.ts`, `sampleAnalyser.ts`, `pluginBridge.ts`）
- `src/worklet/processor.ts` と `protocol.ts`
- `public/data/*.gz` と LICENSE ファイル

vite でないビルダの場合、`?url` import（worklet と wasm）だけ差し替える:
wasm は `fetch` → `initChimera(bytes)`、worklet は `addModule(new URL(...))`。

npm パッケージ化（exports の整備、`initChimera` 前提の明文化、CI での LAYOUT_VERSION 検査、
docs/embedding.md への昇格）は次の一段。規模は数日。必要になったら提案として出す。
