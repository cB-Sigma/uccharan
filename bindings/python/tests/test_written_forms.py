"""Times, units, signs, money and dates are read as they were.

`data/written_forms.json` holds what version 1.4.4 said in the languages whose
data the wheel carries. A change that is meant changes the file too:
`python bindings/python/tests/test_written_forms.py` writes it again.
"""

import json
from pathlib import Path

import uccharan

FILE = Path(__file__).parent / "data" / "written_forms.json"
READ = {
    "plain": lambda text, lang: uccharan.phonemize(text, lang),
    "improved": lambda text, lang: uccharan.phonemize(text, lang, improved=True),
    "normalize": lambda text, lang: uccharan.normalize(text, lang).text,
}


def test_written_forms():
    wrong = []
    for lang, texts in json.loads(FILE.read_text(encoding="utf-8")).items():
        for text, want in texts.items():
            got = {k: READ[k](text, lang) for k in want}
            if got != want:
                wrong.append((lang, text, got, want))
    assert not wrong, wrong[:5]


if __name__ == "__main__":
    forms = json.loads(FILE.read_text(encoding="utf-8"))
    for lang, texts in forms.items():
        for text in texts:
            texts[text] = {k: f(text, lang) for k, f in READ.items()}
    FILE.write_text(json.dumps(forms, ensure_ascii=False, indent=0) + "\n", encoding="utf-8")
