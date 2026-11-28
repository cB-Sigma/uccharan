// Median µs per sentence of the npm package in Node, per language, for
// comparing two builds of it (used to choose the `wasm-release` profile's
// opt-level; docs/evaluation.md). Run once per build, alternating builds:
//   node tools/bench/wasm_opt_level.mjs <path to a built bindings/wasm>
// 400 held-out sentences per language, warmed up once (which also loads the
// packs), then timed 9 times; the median of the 9 per-sentence means.
import { existsSync, readFileSync } from "node:fs";
const pkg = process.argv[2];
const root = new URL("../..", import.meta.url).pathname.replace(/\/$/, "");
const u = await import(`${pkg}/index.js`);
const sets = { "en-us": "en", hi: "hi", cmn: "cmn", ar: "ar", th: "th" };
const N = 400, RUNS = 9;
const out = {};
for (const [lang, f] of Object.entries(sets)) {
  const path = `${root}/tools/eval/data/${f}_heldout.tsv`;
  if (!existsSync(path) || !u.LANGUAGES.includes(lang)) continue;
  const texts = readFileSync(path, "utf8").split("\n")
    .filter(Boolean).map((l) => l.split("\t")[1]).slice(0, N);
  await u.phonemize(texts[0], { lang });            // loads the language / pack
  for (const t of texts) await u.phonemize(t, { lang }); // loads what is needed; warm-up
  const runs = [];
  for (let r = 0; r < RUNS; r++) {
    const t0 = process.hrtime.bigint();
    for (const t of texts) u.phonemizeSync(t, { lang });
    runs.push(Number(process.hrtime.bigint() - t0) / 1e3 / texts.length);
  }
  runs.sort((a, b) => a - b);
  out[lang] = +runs[RUNS >> 1].toFixed(2);
}
console.log(JSON.stringify(out));
