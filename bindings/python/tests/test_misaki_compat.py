"""uccharan.compat.misaki: stand-ins for misaki's espeak-ng classes.

The expected strings are what misaki 0.9.4's EspeakG2P / EspeakFallback give
for the same input (checked once with tools/eval/misaki_compat_eval.py); the
tests that need misaki itself are skipped when it is not installed.
"""

import sys
import types

import pytest

from uccharan.compat.misaki import KOKORO_ESPEAK_LANGUAGES, UccharanFallback, UccharanG2P, install, use_uccharan


def test_no_import_time_dependency():
    import subprocess

    code = "import sys, uccharan.compat.misaki; assert not {'misaki', 'kokoro', 'phonemizer'} & set(sys.modules)"
    subprocess.run([sys.executable, "-c", code], check=True)


@pytest.mark.parametrize(
    "language, text, expected",
    [
        ("es", "¡Hola! ¿Qué tal? «Sí» (no) — dijo… Hay muchos chicos y ciudades.",
         "¡ˈola! ¿kˈe tˈal? “sˈi” (nˈo) — dˈixo… ˈI mˈuʧos ʧˈikos i θjuðˈaðes."),
        ("fr-fr", "Bonjour, un enfant brun. Le match du weekend avec Windows.",
         "bɔ̃ʒˈuʁ, œ̃n ɑ̃fˈɑ̃ bʁˈœ̃. lə mˈatʃ dy wiːkˈɛnd avˌɛk wˈɪndQz."),
        ("hi", "नमस्ते चाचा जी, आप कैसे हैं? Facebook", "nəmˈʌsteː cˈaːcaː ɟˈi, ˌaːp kˈɛːseː hɛ̃? fˈAsbʊk"),
        ("it", "Ciao, piazza gioia. Essere basso, dei, aumento.", "ʧˈao, pjˈaʦːa ʤˈɔia. ˈɛSere bˈaSo, dˌA, aʊmˈento."),
        ("pt-br", "Não, pão e mãe. Vida, diagnóstico.", "nˈɐ̃ʊ̃, pˈɐ̃ʊ̃ i mˈɐ̃y. vˈidæ, ʤˌiaɡnˈɔsʧikʊ."),
    ],
)
def test_g2p_matches_espeak_g2p(language, text, expected):
    import unicodedata

    ps, rating = UccharanG2P(language=language)(text)
    assert rating is None
    assert unicodedata.normalize("NFD", ps) == unicodedata.normalize("NFD", expected)


def test_g2p_interface():
    g2p = UccharanG2P("es")
    assert g2p.language == "es" and g2p.version is None
    assert g2p("") == ("", None)
    assert set(KOKORO_ESPEAK_LANGUAGES.values()) == {"es", "fr-fr", "hi", "it", "pt-br"}
    # Kokoro 2.0's nasal-vowel symbols
    assert UccharanG2P("fr-fr", version="2.0")("Bonjour.")[0] == "bCʒˈuʁ."
    with pytest.raises(ValueError):
        UccharanG2P("xx")


@pytest.mark.parametrize(
    "word, us, gb",
    [("tomato", "təmˈATO", "təmˈɑːtQ"), ("squared", "skwˈɛɹd", "skwˈAəd"), ("Zyzzyva", "zˈɪzɪvə", "zˈɪzɪvə"), ("mennad", "mˈɛnæd", "mˈɛnad")],
)
def test_fallback_matches_espeak_fallback(word, us, gb):
    token = types.SimpleNamespace(text=word)
    assert UccharanFallback(british=False)(token) == (us, 2)
    assert UccharanFallback(british=True)(token) == (gb, 2)
    assert UccharanFallback()(word) == (us, 2)


def test_use_uccharan_on_a_pipeline_object():
    class EspeakG2P:
        language = "it"
        version = None

    pipe = types.SimpleNamespace(lang_code="i", g2p=EspeakG2P())
    assert isinstance(use_uccharan(pipe).g2p, UccharanG2P) and pipe.g2p.language == "it"
    en = types.SimpleNamespace(lang_code="b", g2p=types.SimpleNamespace(fallback=None))
    assert use_uccharan(en).g2p.fallback.british is True
    ja = types.SimpleNamespace(lang_code="j", g2p=object())
    g = ja.g2p
    assert use_uccharan(ja).g2p is g


def test_install_and_misaki_g2p(monkeypatch):
    pytest.importorskip("misaki")
    pytest.importorskip("spacy")
    import importlib.util

    if importlib.util.find_spec("en_core_web_sm") is None:
        pytest.skip("spaCy's en_core_web_sm is not installed")
    import misaki

    # start from a misaki whose espeak module has not been imported; undone after the test
    monkeypatch.setitem(sys.modules, "misaki.espeak", None)
    monkeypatch.setattr(misaki, "espeak", None, raising=False)
    mod = install()
    from misaki import en, espeak

    assert espeak is mod and espeak.EspeakFallback is UccharanFallback and espeak.EspeakG2P is UccharanG2P
    g2p = en.G2P(trf=False, british=False, fallback=espeak.EspeakFallback(british=False), unk="")
    ps, tokens = g2p("Zyzzyva is a word.")
    assert ps.startswith("zˈɪzɪvə ")


@pytest.mark.parametrize(
    "lang, name, text",
    [
        ("es", "es", "¡Hola! ¿Qué tal? «Sí» (no) — dijo… Hay muchos chicos y ciudades."),
        ("fr", "fr-fr", "Bonjour, un enfant brun. Le match du weekend avec Windows."),
        ("hi", "hi", "नमस्ते चाचा जी, आप कैसे हैं? Facebook"),
        ("it", "it", "Ciao, questa pizza è buonissima: un pit-stop per gli ex-studenti."),
        ("pt-br", "pt-br", "Olá, tudo bem? Não sei, mas acho que sim; o leite e a noite."),
    ],
)
def test_kokoro_profile_is_the_same_front_end(lang, name, text):
    """phonemize(…, "kokoro") gives what UccharanG2P gives, less the symbols Kokoro has no id for."""
    import uccharan

    kept = "".join(c for c in UccharanG2P(name)(text)[0] if len(uccharan.kokoro_ids(c)) == 3)
    assert uccharan.phonemize(text, lang, "kokoro", normalize="espeak") == " ".join(kept.split())


def test_kokoro_profile_mandarin():
    import uccharan

    assert uccharan.phonemize("你好，我是中国人。", "cmn", "kokoro") == "ni↓xau↓, wo↓ ʂɨ↘ ꭧʊ→ŋkwo↗ ɻə↗n."
    assert uccharan.phonemize("我的朋友有一些东西。", "zh", "kokoro") == "wo↓ tɤ pʰə↗ŋjou↓ jou↓ i→ɕje→ tʊ→ŋɕi→."
    ids = uccharan.kokoro_ids(uccharan.phonemize("你好", "cmn", "kokoro"))
    assert ids[0] == ids[-1] == 0 and len(ids) == 9


def test_kokoro_profile_mandarin_reads_latin_words_as_english():
    import uccharan

    assert uccharan.phonemize("我用Windows。", "cmn", "kokoro") == "wo↓ jʊ↘ŋ wˈɪndOz."
