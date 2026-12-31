"""uccharan: permissively licensed text-to-phoneme conversion for neural TTS.

>>> import uccharan
>>> uccharan.phonemize("Hello, world.")
'həlˈoʊ, wˈɜːld.'
>>> uccharan.phonemize("नमस्ते दुनिया", lang="hi", profile="sherpa-onnx")[0][:3]
[110, 601, 109]

Languages: ``en-us``, ``en-gb`` (RP) and ``hi`` (espeak voice names such as
``en-gb-x-rp`` are accepted). Profiles: ``espeak-ipa``, ``piper``, ``kokoro``,
``kitten``, ``matcha`` and ``sherpa-onnx``; see docs/profiles.md.
"""

from __future__ import annotations

import json
import os
import re
from collections.abc import Iterable, Mapping
from typing import Literal, NamedTuple, Union, overload

from . import _native
from . import packs as _packs
from .packs import PackError

__version__: str = _native.__version__

Lang = Literal["en-us", "en-gb", "hi", "bn", "mr", "te", "ne", "kn", "ta", "ml", "as", "gu", "bho", "mai", "pa", "or", "kok", "si", "sa", "ur", "sd", "mag", "doi", "brx", "sat", "mni", "ks", "fa", "es", "de", "nl", "fr", "it", "pt-br", "pt", "pl", "tr", "cs", "sv", "ca", "ro", "hu", "fi", "nb", "da", "fr-be", "fr-ch", "el", "id", "ms", "sw", "ru", "uk", "ar", "vi", "vi-vn-x-south", "ko", "cmn", "yue", "tl", "he", "th", "ja", "lv", "sr", "hr", "bs", "ka", "lt", "sk", "kk", "sl", "et", "cy", "is", "lb"]
Profile = Literal["espeak-ipa", "piper", "kokoro", "kitten", "matcha", "sherpa-onnx"]
NormalizeMode = Literal["natural", "espeak", "off"]

LANGUAGES: tuple[str, ...] = ("en-us", "en-gb", "hi", "bn", "mr", "te", "ne", "kn", "ta", "ml", "as", "gu", "bho", "mai", "pa", "or", "kok", "si", "sa", "ur", "sd", "mag", "doi", "brx", "sat", "mni", "ks", "fa", "es", "de", "nl", "fr", "it", "pt-br", "pt", "pl", "tr", "cs", "sv", "ca", "ro", "hu", "fi", "nb", "da", "fr-be", "fr-ch", "el", "id", "ms", "sw", "ru", "uk", "ar", "vi", "vi-vn-x-south", "ko", "cmn", "yue", "tl", "he", "th", "ja", "lv", "sr", "hr", "bs", "ka", "lt", "sk", "kk", "sl", "et", "cy", "is", "lb")
PROFILES: tuple[str, ...] = ("espeak-ipa", "piper", "kokoro", "kitten", "matcha", "sherpa-onnx")

__all__ = [
    "LANGUAGES",
    "PROFILES",
    "PackError",
    "Word",
    "__version__",
    "analyze",
    "codepoints",
    "diacritise",
    "has_misaki",
    "kitten_ids",
    "load_misaki",
    "kokoro_ids",
    "load_pack",
    "matcha_ids",
    "phonemize",
    "phonemize_batch",
    "piper_ids",
    "sentences",
    "tone_numbers",
    "unmapped",
]


_ready: set[tuple[str, str]] = set()


_LATIN = re.compile(r"[A-Za-z]")
_MANDARIN = ("cmn", "zh", "zh-cn", "zh-hans", "zh-sg", "zh-tw", "zh-hant", "zho", "chi", "cmn-hans", "cmn-hant", "mandarin", "chinese")


def _need(lang: str, profile: str = "espeak-ipa", text: object = "") -> None:
    # en-gb and the Kokoro English data are packs, fetched on first use.
    # Indic languages read English words in Latin script with the en-gb data
    # (Latin-script languages such as Spanish read them themselves; Greek
    # and Vietnamese read them with the en-gb data too, Tagalog with the
    # en-us data that the wheel carries).
    key = (lang, "kokoro" if profile == "kokoro" else "")
    if key not in _ready:
        _packs.ensure(lang, profile)
        _ready.add(key)
    if profile == "kokoro" and lang.lower().replace("_", "-") in _MANDARIN:
        # Latin words inside Mandarin go through the Kokoro English front end.
        if ("en-us", "kokoro") not in _ready:
            texts = [text] if isinstance(text, str) else text
            if any(_LATIN.search(t) for t in texts):  # type: ignore[union-attr]
                _need("en-us", "kokoro")
        return
    if ("en-gb", "") not in _ready and lang.lower().replace("_", "-") not in ("en", "en-us", "en-gb", "en-gb-x-rp", "en-uk", "a", "b", "es", "es-es", "spa", "spanish", "de", "de-de", "deu", "german", "nl", "nl-nl", "nl-be", "nld", "dutch", "fr", "fr-fr", "fra", "french", "it", "it-it", "ita", "italian", "pt-br", "por-br", "brazilian", "pt", "pt-pt", "por", "portuguese", "pl", "pl-pl", "pol", "polish", "tr", "tr-tr", "tur", "turkish", "cs", "cs-cz", "ces", "cze", "sr", "srp", "sr-rs", "sr-latn", "sr-cyrl", "sr-latn-rs", "sr-cyrl-rs", "sr-me", "serbian", "hr", "hrv", "hr-hr", "croatian", "bs", "bos", "bs-ba", "bs-latn", "bs-cyrl", "bosnian", "sk", "slk", "slo", "sk-sk", "slovak", "sl", "slv", "sl-si", "slovenian", "slovene", "czech", "sv", "sv-se", "swe", "swedish", "ca", "ca-es", "cat", "catalan", "ro", "ro-ro", "ron", "rum", "romanian", "hu", "hu-hu", "hun", "hungarian", "fi", "fi-fi", "fin", "finnish", "nb", "nb-no", "no", "nob", "nor", "norwegian", "da", "da-dk", "dan", "danish", "fr-be", "fr-ch", "id", "id-id", "ind", "indonesian", "ms", "ms-my", "msa", "zsm", "may", "malay", "sw", "sw-ke", "sw-tz", "sw-cd", "swa", "swh", "swahili", "kiswahili", "ru", "uk", "tl", "tl-ph", "tgl", "fil", "fil-ph", "tagalog", "filipino", "lv", "lv-lv", "lav", "lvs", "latvian", "lt", "lt-lt", "lit", "lithuanian", "et", "et-ee", "est", "ekk", "estonian", "is", "is-is", "isl", "ice", "icelandic", "cy", "cy-gb", "cym", "wel", "welsh", "lb", "lb-lu", "ltz", "luxembourgish", "letzeburgesch"):
        texts = [text] if isinstance(text, str) else text
        if any(_LATIN.search(t) for t in texts):  # type: ignore[union-attr]
            _need("en-gb")


def load_pack(name_or_path: Union[str, "os.PathLike[str]"]) -> str:
    """Load a language pack: a pack name (``en-gb``, ``kokoro-en-us``,
    ``kokoro-en-gb``, ``xlit-hi``; fetched and checked as described in
    :mod:`uccharan.packs`) or the path of a ``.ucd`` file (used as is).
    Returns the pack's language. Packs are also loaded on first use."""
    name = os.fspath(name_or_path)
    if name in _packs.PACKS:
        return _native.load_pack(_packs.fetch(name))
    if name in _packs.WITHDRAWN and not os.path.exists(name):
        raise _packs.PackError(_packs.withdrawn_message(name))
    with open(name, "rb") as fh:
        return _native.load_pack(fh.read())


def diacritise(text: str, lang: str = "ar") -> str:
    """``text`` with its short-vowel marks restored by the diacritisation
    model of ``lang``, a model pack loaded from its file with
    ``load_pack("/path/to/diac-ar.ucd")`` (no pack is published; build one with
    ``tools/model_packs/libtashkeel.py`` for Arabic or ``nakdimon.py`` for Hebrew in
    the uccharan repository). Marks already written are kept. Raises
    ``ValueError`` when no model is loaded for the language. Without a
    model, Arabic and Hebrew are read with their rule layers alone."""
    out = _native.diacritise(text, lang)
    if out is None:
        raise ValueError(
            f"no diacritisation model is loaded for {lang!r}: build a model pack with tools/model_packs/ "
            f"in the uccharan repository and load it with load_pack('/path/to/diac-{lang}.ucd')"
        )
    return out


class Word(NamedTuple):
    """One analysed word."""

    text: str
    ipa: str
    lang: str
    glued: bool


@overload
def phonemize(
    text: str,
    lang: str = ...,
    profile: Literal["espeak-ipa", "kokoro", "kitten", "matcha"] = ...,
    *,
    normalize: NormalizeMode = ...,
    improved: bool = ...,
    hinglish: bool = ...,
    punctuation: bool = ...,
    language_flags: bool = ...,
    chotu_tone: bool = ...,
) -> str: ...
@overload
def phonemize(
    text: str,
    lang: str,
    profile: Literal["piper"],
    *,
    normalize: NormalizeMode = ...,
    improved: bool = ...,
    hinglish: bool = ...,
    punctuation: bool = ...,
    language_flags: bool = ...,
    chotu_tone: bool = ...,
) -> list[str]: ...
@overload
def phonemize(
    text: str,
    lang: str,
    profile: Literal["sherpa-onnx"],
    *,
    normalize: NormalizeMode = ...,
    improved: bool = ...,
    hinglish: bool = ...,
    punctuation: bool = ...,
    language_flags: bool = ...,
    chotu_tone: bool = ...,
) -> list[list[int]]: ...
def phonemize(
    text: str,
    lang: str = "en-us",
    profile: str = "espeak-ipa",
    *,
    normalize: str = "natural",
    improved: bool = False,
    hinglish: bool = False,
    punctuation: bool = True,
    language_flags: bool = False,
    chotu_tone: bool = False,
) -> Union[str, list[str], list[list[int]]]:
    """Convert text to phonemes.

    The return type depends on the profile:

    * ``espeak-ipa``: one IPA string, words separated by spaces. Clause
      punctuation is kept unless ``punctuation=False``.
    * ``piper``: a list with one NFD string per sentence, clause terminators
      included (feed each to :func:`piper_ids`).
    * ``sherpa-onnx``: a list with one list of Unicode codepoints per sentence,
      for ``GenerationConfig.phoneme_codepoints``.
    * ``kokoro``: the Kokoro token string (feed to :func:`kokoro_ids`).
    * ``kitten`` / ``matcha``: the phoneme string with punctuation (feed to
      :func:`kitten_ids` / :func:`matcha_ids`).

    ``normalize`` chooses how numbers and symbols are read (``natural``,
    ``espeak`` for the reference phonemizer's readings, ``off``).
    ``improved=True`` switches from reference-compatible output to the
    cleaner readings described in docs/improved-mode.md. ``hinglish=True``
    (Hindi only, experimental) detects romanised Hindi. ``language_flags=True``
    brackets words read by another language's rules with ``(en)``/``(hi)``
    markers in ``espeak-ipa`` output. ``chotu_tone=True`` opts into the
    experimental Chotu Mandarin training-label rules for the ``kokoro``
    profile (third-tone/一/不 sandhi, neutral words, Chotu number and range
    readings, 都会, and mixed-text English acronyms); it defaults to False.
    """
    _need(lang, profile, text)
    if profile == "piper":
        return _native.sentences(text, lang, normalize, improved, hinglish)
    if profile == "sherpa-onnx":
        return _native.codepoints(text, lang, normalize, improved, hinglish)
    return _native.render(text, lang, profile, normalize, improved, hinglish, punctuation, language_flags, chotu_tone)


def phonemize_batch(
    texts: Iterable[str],
    lang: str = "en-us",
    profile: str = "espeak-ipa",
    *,
    normalize: str = "natural",
    improved: bool = False,
    hinglish: bool = False,
    punctuation: bool = True,
    chotu_tone: bool = False,
) -> list[str]:
    """Phonemize many texts on all CPU cores (the GIL is released).

    Every result is a single string: for ``piper`` the sentences are joined by
    a space, for ``sherpa-onnx`` codepoints are written in decimal, separated
    by spaces, with `` | `` between sentences.
    """
    texts = list(texts)
    _need(lang, profile, texts)
    return _native.render_batch(texts, lang, profile, normalize, improved, hinglish, punctuation, chotu_tone)


def sentences(text: str, lang: str = "en-us", *, normalize: str = "natural", improved: bool = False, hinglish: bool = False) -> list[str]:
    """Piper-shaped sentence strings (same as ``phonemize(profile="piper")``)."""
    _need(lang, "", text)
    return _native.sentences(text, lang, normalize, improved, hinglish)


def codepoints(text: str, lang: str = "en-us", *, normalize: str = "natural", improved: bool = False, hinglish: bool = False) -> list[list[int]]:
    """Codepoint lists per sentence (same as ``phonemize(profile="sherpa-onnx")``)."""
    _need(lang, "", text)
    return _native.codepoints(text, lang, normalize, improved, hinglish)


def analyze(text: str, lang: str = "en-us", *, normalize: str = "natural", improved: bool = False, hinglish: bool = False) -> list[list[tuple[list[Word], str]]]:
    """Sentences → clauses → ``(words, terminator)``."""
    _need(lang, "", text)
    raw = _native.analyze(text, lang, normalize, improved, hinglish)
    return [[([Word(*w) for w in words], term) for words, term in sentence] for sentence in raw]


def piper_ids(sentence: str, voice_config: Union[str, "os.PathLike[str]", Mapping[str, object]]) -> tuple[list[int], list[str]]:
    """Phoneme ids for one sentence string in Piper's framing.

    ``voice_config`` is the voice's ``*.onnx.json``: a path, the JSON text, or
    the parsed dict. Returns ``(ids, missing)`` where ``missing`` lists symbols
    that are not in the voice's ``phoneme_id_map`` (Piper skips those).
    """
    if isinstance(voice_config, Mapping):
        text = json.dumps({"phoneme_id_map": voice_config.get("phoneme_id_map", voice_config)})
    else:
        candidate = os.fspath(voice_config)
        if candidate.lstrip().startswith("{"):
            text = candidate
        else:
            with open(candidate, encoding="utf-8") as fh:
                text = fh.read()
    return _native.piper_ids(sentence, text)


def kokoro_ids(tokens: str) -> list[int]:
    """Kokoro-82M input ids ``[0, …, 0]`` for a Kokoro token string."""
    return _native.kokoro_ids(tokens)


def kitten_ids(phonemes: str) -> list[int]:
    """Kitten TTS 0.8 input ids ``[0, …, 10, 0]`` for a phoneme string."""
    return _native.kitten_ids(phonemes)


def matcha_ids(phonemes: str) -> list[int]:
    """Matcha-TTS input ids (interspersed with the blank id 0)."""
    return _native.matcha_ids(phonemes)


def tone_numbers(ipa: str, lang: str = "vi", *, place: str = "end") -> str:
    """Vietnamese improved-mode output with each tone as one number.

    ngang 1, huyền 2, hỏi 3, ngã 4, sắc 5, nặng 6; in ``vi-vn-x-south`` hỏi
    and ngã are both 3. ``place="end"`` writes the number after the syllable
    (``mˈaː6``), ``place="vowel"`` before the vowel in place of the stress
    mark (``m6aː``)::

        tone_numbers(phonemize("mạ", "vi", improved=True))
    """
    return _native.tone_numbers(ipa, lang, place)


def unmapped(text: str, profile: str) -> list[str]:
    """Symbols of ``text`` that the profile's fixed symbol table cannot represent."""
    return _native.unmapped(text, profile)


def load_misaki(path: Union[str, "os.PathLike[str]", None] = None, lang: str = "en-us") -> None:
    """Replace the built-in copy of misaki's English dictionaries.

    uccharan ships misaki 0.9.4's dictionaries for the ``kokoro`` profile; use
    this to load another copy (for example a newer misaki release). ``path``
    is the directory holding ``us_gold.json`` / ``us_silver.json`` (``gb_*``
    for ``en-gb``); by default the ``data`` directory of an installed
    ``misaki`` package (nothing of it is imported). Can be called once per
    accent, before or after other calls.
    """
    if path is None:
        import importlib.util

        spec = importlib.util.find_spec("misaki")
        if spec is None or not spec.submodule_search_locations:
            raise FileNotFoundError("misaki is not installed; pass the directory that holds us_gold.json / us_silver.json")
        path = os.path.join(list(spec.submodule_search_locations)[0], "data")
    accent = "gb" if lang.lower().replace("_", "-") in ("en-gb", "en-gb-x-rp", "b") else "us"
    with open(os.path.join(path, f"{accent}_gold.json"), encoding="utf-8") as fh:
        gold = fh.read()
    with open(os.path.join(path, f"{accent}_silver.json"), encoding="utf-8") as fh:
        silver = fh.read()
    _native.load_misaki(lang, gold, silver)


def has_misaki(lang: str = "en-us") -> bool:
    """True when misaki's dictionaries are available for ``lang`` (built in or loaded)."""
    return _native.has_misaki(lang)



# Normalise-only mode and pronunciation word lists (see uccharan.textnorm).
from .textnorm import Normalized, Respelling, Span, WordList, normalize, phonemize_wordlists, respell  # noqa: E402

__all__ += ["Normalized", "Respelling", "Span", "WordList", "normalize", "phonemize_wordlists", "respell"]

# Sound-alike matching against a vocabulary (see uccharan.soundalike).
from .soundalike import Candidate, Change, Corrected, SoundIndex, match_terms  # noqa: E402

__all__ += ["Candidate", "Change", "Corrected", "SoundIndex", "match_terms"]

# Romanised text into native script (see uccharan.translit).
from .translit import Alternative, Transliterated, TranslitSpan, has_translit, transliterate  # noqa: E402

__all__ += ["Alternative", "Transliterated", "TranslitSpan", "has_translit", "transliterate"]
