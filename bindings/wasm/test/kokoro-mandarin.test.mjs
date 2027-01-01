// In a file (a process) of its own: it checks which data gets loaded.
import test from "node:test";
import assert from "node:assert/strict";
import * as uccharan from "../index.js";

test("Kokoro Mandarin loads only the English data its words need", async () => {
  const o = { lang: "cmn", profile: "kokoro" };
  assert.deepEqual(uccharan.languagesFor("我用Windows。", "cmn", "kokoro"), ["cmn"]);
  assert.deepEqual(uccharan.languagesFor("我用Windows。", "cmn"), ["cmn", "en-gb"]);
  // A word of the Kokoro dictionary: neither English table.
  assert.equal(await uccharan.phonemize("我用Windows。", o), "wo↓ jʊ↘ŋ wˈɪndOz.");
  assert.equal(uccharan.isLoaded("en-gb"), false);
  assert.equal(uccharan.isLoaded("en-us"), false);
  // One it does not list: American, as the other bindings read it.
  assert.throws(() => uccharan.phonemizeSync("Schwarzenegger来了", o), /en-us/);
  assert.equal(await uccharan.phonemize("Schwarzenegger来了", o), "ʃwˈɔɹzənˌAɡəɹ lai↗ lɤ");
  assert.equal(uccharan.phonemizeSync("Schwarzenegger来了", o), "ʃwˈɔɹzənˌAɡəɹ lai↗ lɤ");
  assert.equal(uccharan.isLoaded("en-gb"), false);
});
