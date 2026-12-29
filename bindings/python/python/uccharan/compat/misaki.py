"""Stand-ins for misaki's espeak-ng pieces, backed by uccharan.

misaki (the G2P of the Kokoro TTS models) calls espeak-ng in two places:

* ``misaki.espeak.EspeakFallback``: reads English words that are missing from
  misaki's dictionaries; it is passed as ``fallback=`` to ``misaki.en.G2P``;
* ``misaki.espeak.EspeakG2P``: the whole G2P for the languages Kokoro reads
  through espeak-ng (Spanish, French, Hindi, Italian, Brazilian Portuguese).

:class:`UccharanFallback` and :class:`UccharanG2P` have the same constructor
arguments, call signature and return values, and give their output in the same
symbols, using uccharan's compatible mode instead of espeak-ng::

    from misaki import en
    from uccharan.compat.misaki import UccharanFallback, UccharanG2P

    g2p = en.G2P(trf=False, british=False, fallback=UccharanFallback(british=False), unk="")
    phonemes, tokens = g2p("Zyzzyva is in no dictionary.")

    es = UccharanG2P(language="es")
    phonemes, _ = es("¡Hola, mundo!")          # ('¡ˈola, mˈundo!', None)

For Kokoro, call :func:`install` before importing ``kokoro``, so that every
``KPipeline`` builds these instead of the espeak-ng ones, or pass an existing
pipeline to :func:`use_uccharan`. This module imports neither misaki nor
kokoro until one of those two functions is called.

The symbol mappings follow misaki 0.9.4's ``misaki/espeak.py``
(https://github.com/hexgrad/misaki, Copyright hexgrad, Apache-2.0); see NOTICE.
"""

from __future__ import annotations

import re
import sys
import types
from typing import Any, Optional, Tuple

from .. import _native, _need
from . import _tie as _english_tie

__all__ = ["UccharanFallback", "UccharanG2P", "install", "use_uccharan", "KOKORO_ESPEAK_LANGUAGES"]

#: The languages Kokoro's ``KPipeline`` reads through ``EspeakG2P`` (kokoro 0.9.4):
#: lang_code → espeak language name.
KOKORO_ESPEAK_LANGUAGES = {"e": "es", "f": "fr-fr", "h": "hi", "i": "it", "p": "pt-br"}

# Punctuation that phonemizer keeps in place when misaki asks it to preserve
# punctuation; the text between the marks is phonemised piece by piece.
_MARKS = ';:,.!?¡¿—…"«»“”(){}[]'
# A mark between two digits belongs to the number ("9.000", "10:30"); misaki
# cuts there too, and reads nine, zero zero zero.
_MARK = "(?!(?<=\\d)[,.:]\\d)[" + re.escape(_MARKS) + "]"
_SPLIT = re.compile("(\\s*" + _MARK + "(?:\\s*" + _MARK + ")*\\s*)")
_FLAG = re.compile(r"\(([a-z-]+)\)")

# espeak voice names misaki uses → uccharan language codes.
_LANG = {"fr-fr": "fr", "en": "en-gb", "pt-pt": "pt", "es-es": "es", "it-it": "it", "hi-in": "hi", "en-gb-x-rp": "en-gb"}

# Multi-letter phonemes that are one unit (and so carry the tie mark) in the
# reference output, per language. Only the units that the symbol tables below
# rename matter: any other tie mark is deleted again. Chosen from each
# language's phoneme inventory: affricates everywhere; the falling diphthongs of
# Spanish and Portuguese (Portuguese o + ʊ is two vowels); Italian's geminate s
# and its z affricates, but not a + ʊ or o + ʊ; French has no native ones, so
# only the English diphthongs of loanwords are units.
_UNITS = {
    "es": ("tʃ", "dʒ", "aɪ", "aʊ", "eɪ"),
    "it": ("tʃ", "dʒ", "ts", "dz", "ss", "aɪ", "eɪ"),
    "pt-br": ("tʃ", "dʒ", "aɪ", "aʊ", "eɪ", "ɔɪ"),
    "pt": ("tʃ", "dʒ", "aɪ", "aʊ", "eɪ", "ɔɪ"),
    "fr": ("aɪ", "aʊ", "eɪ", "oʊ", "əʊ", "ɔɪ"),
    "hi": (),
}
_DEFAULT_UNITS = ("tʃ", "dʒ", "aɪ", "aʊ", "eɪ", "ɔɪ")
_ALLY = re.compile("(?<![\\^ˈˌ])əl(?=[iɪ]$)")
# A French word with one of these is an English loanword: its affricates are units too.
_ENGLISH_ONLY = set("ɪʊɹʌæɒɜθðɐ")

# misaki's espeak → misaki table for English words (EspeakFallback), applied
# longest key first. ^ is the tie mark between the letters of one phoneme.
_EN_TABLE = sorted(
    {
        "ʔˌn\u0329": "ʔn",
        "ʔn\u0329": "ʔn",
        "a^ɪ": "I",
        "a^ʊ": "W",
        "d^ʒ": "ʤ",
        "e^ɪ": "A",
        "e": "A",
        "t^ʃ": "ʧ",
        "ɔ^ɪ": "Y",
        "ə^l": "ᵊl",
        "ʲo": "jo",
        "ʲə": "jə",
        "ʲ": "",
        "ɚ": "əɹ",
        "r": "ɹ",
        "x": "k",
        "ç": "k",
        "ɐ": "ə",
        "ɬ": "l",
        "\u0303": "",
    }.items(),
    key=lambda kv: -len(kv[0]),
)
_EN_GB = (("e^ə", "ɛː"), ("iə", "ɪə"), ("ə^ʊ", "Q"))
_EN_US = (("o^ʊ", "O"), ("ɜːɹ", "ɜɹ"), ("ɜː", "ɜɹ"), ("ɪə", "iə"), ("ː", ""))

# misaki's espeak → Kokoro table for the other languages (EspeakG2P).
_G2P_TABLE = sorted(
    {
        "a^ɪ": "I",
        "a^ʊ": "W",
        "d^z": "ʣ",
        "d^ʒ": "ʤ",
        "e^ɪ": "A",
        "o^ʊ": "O",
        "ə^ʊ": "Q",
        "s^s": "S",
        "t^s": "ʦ",
        "t^ʃ": "ʧ",
        "ɔ^ɪ": "Y",
    }.items()
)
# Kokoro 2.0's single symbols for the nasal vowels.
_G2P_TABLE_2 = sorted(
    dict(
        _G2P_TABLE,
        **{"œ\u0303": "B", "ɔ\u0303": "C", "ɑ\u0303": "D", "ɛ\u0303": "E", "ʊ\u0303": "V", "u\u0303": "U", "o\u0303": "X", "ɐ\u0303": "Z"},
    ).items()
)
_SYLLABIC = re.compile("(\\S)\u0329")
# uccharan's British English is RP (espeak-ng's en-gb-x-rp conventions); misaki's
# fallback uses the en-gb voice, which writes the TRAP vowel as a and the final
# "happy" vowel as i (also before the -s and -ed endings).
_END = "(?:$|\\s|[" + re.escape(_MARKS) + "])"
_GB_HAPPY = re.compile(
    "(?<=[bcdfɡhjklmnŋpɹstvwxzðθʃʒ])ɪ(?=" + _END + ")"
    "|(?<=[bcdfɡhjklmnŋpɹtvwxðθ])ɪ(?=z" + _END + ")"
    "|(?<=[bcfɡhjklmnŋpɹsvwxzðθʃʒ])ɪ(?=d" + _END + ")"
)


def _code(language: str) -> str:
    lang = language.lower().replace("_", "-")
    return _LANG.get(lang, lang)


def _tie_units(s: str, units: tuple[str, ...]) -> str:
    if not units:
        return s
    out = []
    i = 0
    while i < len(s):
        for u in units:
            if s.startswith(u, i):
                out.append(u[0] + "^" + u[1:])
                i += len(u)
                break
        else:
            out.append(s[i])
            i += 1
    return "".join(out)


def _tie_word(word: str, lang: str) -> str:
    if lang.startswith("en"):
        word = _english_tie(word, "^", "en-us" if lang == "en-us" else "en-gb")
        # the syllabic l of "-ally" (fˈaɪnəli) is one phoneme too
        return _ALLY.sub("ə^l", word)
    units = _UNITS.get(lang, _DEFAULT_UNITS)
    if lang == "fr" and _ENGLISH_ONLY.intersection(word):
        units = units + ("tʃ", "dʒ")
    return _tie_units(word, units)


def _piece(text: str, lang: str) -> str:
    """One stretch of text without preserved punctuation, in espeak-style IPA with ties."""
    raw = _native.render(text, lang, "espeak-ipa", "espeak", False, False, False, True)
    # language-switch flags, "(en)wˈɪndoʊz(fr)": tie each word by its own language, then drop them
    out = []
    current = lang
    for i, part in enumerate(_FLAG.split(raw)):
        if i % 2:
            current = part
        else:
            out.append(" ".join(_tie_word(w, current) for w in part.split()))
    return " ".join(p for p in out if p)


def _phonemize(text: str, lang: str) -> str:
    """espeak-style IPA with tie marks, punctuation kept in place as misaki receives it."""
    _need(lang, "", text)
    out = []
    for i, part in enumerate(_SPLIT.split(text)):
        if i % 2:
            out.append(part)
        elif part.strip():
            out.append(_piece(part, lang))
    return "".join(out).strip()


class UccharanFallback:
    """Drop-in for ``misaki.espeak.EspeakFallback``: English out-of-dictionary words.

    ``fallback(token)`` takes a misaki ``MToken`` (or anything with a ``text``
    attribute, or a plain string) and returns ``(phonemes, 2)``, the rating
    misaki gives espeak-ng readings.
    """

    def __init__(self, british: bool = False, version: Optional[str] = None) -> None:
        self.british = british
        self.version = version
        self.language = "en-gb" if british else "en-us"

    def __call__(self, token: Any) -> Tuple[Optional[str], Optional[int]]:
        text = token if isinstance(token, str) else token.text
        ps = _phonemize(text, self.language)
        if self.british:
            ps = _GB_HAPPY.sub("i", ps.replace("æ", "a"))
        for old, new in _EN_TABLE:
            ps = ps.replace(old, new)
        ps = _SYLLABIC.sub("ᵊ\\1", ps).replace("\u0329", "")
        for old, new in _EN_GB if self.british else _EN_US:
            ps = ps.replace(old, new)
        ps = ps.replace("o", "ɔ")
        if self.version != "2.0":
            ps = ps.replace("ɾ", "T").replace("ʔ", "t")
        return ps.replace("^", ""), 2


class UccharanG2P:
    """Drop-in for ``misaki.espeak.EspeakG2P``: ``g2p(text)`` → ``(phonemes, None)``.

    ``language`` is an espeak language name as Kokoro passes it (``es``,
    ``fr-fr``, ``hi``, ``it``, ``pt-br``) or any other language uccharan
    reads in compatible mode (unmeasured against espeak-ng through this class).
    """

    def __init__(self, language: str, version: Optional[str] = None) -> None:
        code = _code(language)
        from .. import LANGUAGES

        if code not in LANGUAGES:
            raise ValueError(f"language {language!r} is not supported by uccharan")
        self.language = language
        self.version = version
        self._code = code
        self._table = _G2P_TABLE_2 if version == "2.0" else _G2P_TABLE

    def __call__(self, text: str) -> Tuple[str, None]:
        # misaki's bracket handling: guillemets become curly quotes, parentheses
        # travel as guillemets and come back as parentheses.
        text = text.replace("«", "\u201c").replace("»", "\u201d").replace("(", "«").replace(")", "»")
        ps = _phonemize(text, self._code)
        if not ps:
            return "", None
        for old, new in self._table:
            ps = ps.replace(old, new)
        ps = ps.replace("^", "")
        if self.version == "2.0":
            ps = ps.replace("\u0329", "").replace("\u032a", "")
            ps = _SYLLABIC.sub("ᵊ\\1", ps)
        else:
            ps = ps.replace("-", "")
        return ps.replace("«", "(").replace("»", ")"), None


def install() -> types.ModuleType:
    """Make ``misaki.espeak.EspeakFallback`` and ``EspeakG2P`` the uccharan classes.

    Call it before ``kokoro.KPipeline(...)``. If ``misaki.espeak`` has not been
    imported yet, a stand-in module is registered in its place, so espeak-ng,
    phonemizer and espeakng-loader are never imported (they need not be
    installed); if it has been imported, its two classes are replaced. Returns
    the module. Requires misaki to be installed.
    """
    import misaki  # type: ignore[import-not-found]

    mod = sys.modules.get("misaki.espeak")
    if mod is None:
        mod = types.ModuleType("misaki.espeak", "uccharan stand-in for misaki.espeak (no espeak-ng).")
        sys.modules["misaki.espeak"] = mod
        misaki.espeak = mod  # type: ignore[attr-defined]
    mod.EspeakFallback = UccharanFallback  # type: ignore[attr-defined]
    mod.EspeakG2P = UccharanG2P  # type: ignore[attr-defined]
    return mod


def use_uccharan(pipeline: Any) -> Any:
    """Switch an existing ``kokoro.KPipeline`` to the uccharan classes; returns it.

    English pipelines (lang_code ``a``, ``b``) get a :class:`UccharanFallback`;
    pipelines whose G2P is ``EspeakG2P`` get a :class:`UccharanG2P` for the same
    language. Japanese and Chinese pipelines are left alone.
    """
    lang_code = getattr(pipeline, "lang_code", None)
    g2p = getattr(pipeline, "g2p", None)
    if lang_code in ("a", "b") and g2p is not None and hasattr(g2p, "fallback"):
        old = g2p.fallback
        g2p.fallback = UccharanFallback(british=lang_code == "b", version=getattr(old, "version", None))
    elif type(g2p).__name__ in ("EspeakG2P", "UccharanG2P") or lang_code in KOKORO_ESPEAK_LANGUAGES:
        language = getattr(g2p, "language", None) or KOKORO_ESPEAK_LANGUAGES[lang_code]
        pipeline.g2p = UccharanG2P(language=language, version=getattr(g2p, "version", None))
    return pipeline
