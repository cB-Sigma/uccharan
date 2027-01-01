"""Language packs: the data that is not inside the wheel.

The wheel carries American English and Hindi. Everything else is a pack, a
``.ucd`` file attached to the GitHub release of the same version: British
English (``en-gb``), the word tables of the other languages (``de``, ``fr``,
``ur``, ``sd`` … one per language tag) and
the Kokoro English dictionaries (``kokoro-en-us``, ``kokoro-en-gb``) and the
Japanese dictionary (``ja``, BSD-3-Clause, 8.4 MB). A pack
is fetched the first time its language is used, checked against the SHA-256
sums below (which are part of the wheel), and kept in a cache directory, so
each is downloaded once.

Where a pack comes from, first match wins:

1. ``$UCCHARAN_DATA_DIR/<name>.ucd`` (for offline machines and containers;
   several directories may be given, separated like ``PATH``);
2. the cache, ``$XDG_CACHE_HOME/uccharan/<version>/`` or
   ``~/.cache/uccharan/<version>/``;
3. the release download (skipped when ``UCCHARAN_OFFLINE=1``).

Every file is checked against its SHA-256 sum before it is used. When a pack
cannot be had, the call raises :class:`PackError`, which names the pack and
its URL; a language is never read without its word table.

For a machine without network access, fetch the packs somewhere else and
point ``UCCHARAN_DATA_DIR`` at them::

    python -m uccharan.packs --dir /opt/uccharan-data de fr ur   # or --all
    UCCHARAN_DATA_DIR=/opt/uccharan-data UCCHARAN_OFFLINE=1 python app.py

Without ``--dir`` the packs go to the cache. ``python -m uccharan.packs``
alone lists the packs and whether each is installed.

Optional packs are never fetched automatically. ``wikipron-en-us``,
``wikipron-en-gb`` and ``wikipron-hi`` hold pronunciations from Wiktionary
(via WikiPron) under **CC BY-SA 4.0**, not Apache-2.0: load one with
``uccharan.load_pack("wikipron-en-us")`` only if that licence suits your use.
They are used by the improved mode for words outside uccharan's own lexicon.
The transliteration packs ``xlit-hi``, ``xlit-mr``, ``xlit-bn``, ``xlit-ta``,
``xlit-te``, ``xlit-gu``, ``xlit-pa``, ``xlit-kn`` and ``xlit-ml`` (romanised
text into native script, see :mod:`uccharan.translit`) are **CC BY-SA 4.0** as
well and are loaded the same way: ``uccharan.load_pack("xlit-hi")``. The
stress packs ``stress-ru`` and ``stress-uk`` (the stressed syllable of 929 k
Russian and 361 k Ukrainian word forms from Wiktionary's inflection tables,
via kaikki.org) are **CC BY-SA 4.0** too: ``uccharan.load_pack("stress-ru")``;
without them Russian and Ukrainian are read with uccharan's own lists of
frequent words and stress rules.
``uccharan.load_pack(path)`` loads any ``.ucd`` file directly, unchecked.
"""

from __future__ import annotations

import hashlib
import os
import sys
import tempfile
import urllib.request
from pathlib import Path

from .. import _native

URL = "https://github.com/cB-Sigma/uccharan/releases/download/v{version}/{name}.ucd"

# name -> (sha256, size in bytes); written by tools/packs.py.
PACKS: dict[str, tuple[str, int]] = {
    # @@PACKS@@
    "ca": ("f4ce614a5f32891156b6a2dd2b24ac597acd309e9c1029db2a5f24ccf80f77d0", 174136),
    "cmn": ("8ee6849ba391bff7a2872332b02daad1a823707130278fc073d913f288e1df41", 1924853),
    "cs": ("bf76e7b0a5fa8a4febdf70c4405eba39da65c481a42bef58ae43c67e6c976b8b", 61583),
    "da": ("92145db05effa0ee02812b8636ca272a576488d0e19a3388f5184a84c716a219", 505045),
    "de": ("afc08bae4378514b79d2b711fa84c5e18aa5b6a1e45bf3755b856e1cb3291022", 316473),
    "en-gb": ("9d52f3a68591c01cc117d08eeb2d3d5ecf59fa78e799957d6bc3eea97d7796cd", 497591),
    "en-us": ("91aeb5b2ca8a0f606af95c6af87266cb9022190b163ffc01ebfab0d31a3b68e6", 508077),
    "fa": ("c01fa4af202ab42de1c7caf4f5ec70cfd07d093955392516c89c42880d8333bc", 506481),
    "fi": ("5284c0254dd0f1735acbd8e3d31805834923b4bf5e866f03f2053793cd8f7018", 115709),
    "fr": ("da6ca453118c9c6eeb1a491f24226add517e789c39c0a86ac6c600459869a602", 148806),
    "he": ("a6af4973bd32fb98cc92603c146a5b4e66d0fe0dfa62a0575fbd4c5066f1e45d", 8316),
    "hi": ("970df73a97f846c7089d8794acce6f54f745ffcbfa208b77a5710ad84a2e3a31", 2964),
    "hu": ("61e569523ec21d132d2a1cd9f00909aed16ac5b553cee2d795a36eca373964a1", 37913),
    "it": ("25e1eae2acda40321df201e1679f52b62a25f31fb257503f952e65c13d32abb0", 164930),
    "kokoro-en-gb": ("a03c175a9d9c180d05589e2c1e900e9051a41346ce61fe1840b921ba60f07d76", 663093),
    "kokoro-en-us": ("500df6f60791d7c6fbc4da6765451871bd86eee95437e53d718affec0c1dfbcb", 620320),
    "nb": ("c0df803b465d2fbfdf08103495d4486b7673cb68e8c3b06c100527441f2ef250", 302582),
    "nl": ("5d03fdfe94617adb1c9dda8af62866e4743a0953c29f4323d3691a58d38e05de", 211971),
    "pl": ("b3eb8dc6b2905fb931c2422fcbfa46ca22d6f45b85242595e2462128912c2711", 153399),
    "pt": ("a2ef282ad719adc3cc743409dae5a3dfe8245b0193fe2147c682bfc926d94f8b", 201179),
    "pt-br": ("a9a70b43e58c8c05e334695e1e9c1622d8b9e41359775b6ba4cbb041a8a35161", 163254),
    "ro": ("340995ce555c2905a0ae8201a1b183533a5e0b42bc5f4b598b899f01f05f6158", 252029),
    "sd": ("373d230ca57f748a1859e642d5c1dfa7754efe5e54f631c975757f1e583eccfe", 81510),
    "sv": ("ad4c183cfd10d4ce0c0e2effc0000089ade57d778cf0be5b0edd65d2150a2d2d", 144818),
    "th": ("6edbf39b12c0e0ba7af81f223ddb8f1b916ef0b98e37006262a9566f3c26b115", 894708),
    "tr": ("5746c28689c0c9ea15511ace871a341740e5a66d9eec1fa8367d74c276d6c66c", 156653),
    "ur": ("906b024f8214bea5d705e0d491024f57636374db1edc0ce6203a18150c036b80", 234610),
    "yue": ("4998cdfde71d87a6d51d1e090b152585280dde980b76e2d3584d810dde5ca1b6", 1239511),
    "ja": ("5f37d145cdd39bbaf6515a262755305074f3b8aca3035fcc0b637edf963d7a06", 8446227),
    "stress-ru": ("9f5e47054974320fc73f6a2bd18311ee74a1f8957479f77b869ce9cf02ec03e2", 2527520),
    "stress-uk": ("16db62bd9d03894b2189e7a565e17a378b5d82556ad3eb70eef82d34ea26efba", 1002849),
    "wikipron-en-gb": ("11763bcc002b69fcc186b6cdba0fd3848a1680e2cb0e9a2bb4de0da680c9ac05", 277790),
    "wikipron-en-us": ("ebfe20ad73c285e063c120110a3ace62eff55a190703e2e2d628d32476f72fcc", 281908),
    "wikipron-hi": ("06f5b8b6366368050f36c9c59c2308bfd8d75810f54df0ce95877ffce1c8a500", 91141),
    "xlit-bn": ("0273a468778c752d8a070852abfb39cd0cd0a61b2148a58c20626a06e99fded1", 7836025),
    "xlit-gu": ("4f5c4e575c3d465643b8a3ef2ade0b4b1206736d156914f99213558c9cfd0e39", 5951140),
    "xlit-hi": ("59e5dde0354e4d4c55530baedc3034d5ed7eff0a382056a1d269d012b0c9ca52", 8666025),
    "xlit-kn": ("1ecd0a56e9d6fe4729554b25994c417d96fe98464f35d008a6f66482dfaca6b5", 6651694),
    "xlit-ml": ("cb87b660c5c662510ec5d690465072c84b782e56b31483a48e089576fcfa493c", 6378093),
    "xlit-mr": ("623f1a488324d18819d84177f21f3a900bd47025904fb80d5f7dbda2efb4bec8", 7355539),
    "xlit-pa": ("4938d0597c56d7de5e91d791ab2819ef8a3e402f14324ba76c75c479c521f5c4", 3132326),
    "xlit-ta": ("4cc9b3ea2400ee9ad689a09023ee8dd9286861819827e38fda7d8a3cc9048dc8", 7039209),
    "xlit-te": ("c6d63469c0184646d0ff4f12198313f409a536f2fbf269a127648ad488e59c83", 7025004),
    # @@END@@
}

# The CC BY-SA 4.0 (share-alike) packs, named one by one; written by tools/packs.py. They are never
# part of ``--all`` and are fetched only when asked for by name.
SHARE_ALIKE: frozenset[str] = frozenset(
    {
        # @@SHARE_ALIKE@@
        "stress-ru",
        "stress-uk",
        "wikipron-en-gb",
        "wikipron-en-us",
        "wikipron-hi",
        "xlit-bn",
        "xlit-gu",
        "xlit-hi",
        "xlit-kn",
        "xlit-ml",
        "xlit-mr",
        "xlit-pa",
        "xlit-ta",
        "xlit-te",
        # @@END_SHARE_ALIKE@@
    }
)


class PackError(RuntimeError):
    """A pack could not be found, downloaded or verified."""


# Packs that are not published, and the script in the uccharan repository that builds each.
WITHDRAWN = {"diac-ar": "tools/model_packs/libtashkeel.py", "diac-he": "tools/model_packs/nakdimon.py"}


def withdrawn_message(name: str) -> str:
    return (
        f"the model pack {name!r} is not published: the licence of the text its model was trained on is "
        f"unclear. Build it yourself with {WITHDRAWN[name]} from the uccharan repository (see "
        f"docs/architecture.md, \"Model packs\") and load the file by its path: "
        f"uccharan.load_pack('/path/to/{name}.ucd')"
    )


def cache_dir() -> Path:
    base = os.environ.get("XDG_CACHE_HOME") or os.path.join(os.path.expanduser("~"), ".cache")
    return Path(base) / "uccharan" / _native.__version__


def _data_dirs() -> list[Path]:
    return [Path(d) for d in os.environ.get("UCCHARAN_DATA_DIR", "").split(os.pathsep) if d]


def _verify(name: str, blob: bytes, where: str) -> bytes:
    want, size = PACKS[name]
    got = hashlib.sha256(blob).hexdigest()
    if got != want or len(blob) != size:
        raise PackError(f"{where}: SHA-256 {got} does not match pack {name!r} of uccharan {_native.__version__}")
    return blob


def fetch(name: str) -> bytes:
    """The verified bytes of a pack, from the data directory, the cache or the release."""
    if name in WITHDRAWN:
        raise PackError(withdrawn_message(name))
    if name not in PACKS:
        raise PackError(f"unknown pack {name!r}; packs: {', '.join(sorted(PACKS))}")
    for p in (d / f"{name}.ucd" for d in _data_dirs()):
        if p.is_file():
            return _verify(name, p.read_bytes(), str(p))
    cached = cache_dir() / f"{name}.ucd"
    if cached.is_file():
        try:
            return _verify(name, cached.read_bytes(), str(cached))
        except PackError:
            cached.unlink(missing_ok=True)
    url = URL.format(version=_native.__version__, name=name)
    if os.environ.get("UCCHARAN_OFFLINE") == "1":
        raise PackError(
            f"pack {name!r} is not available offline: download {url} into $UCCHARAN_DATA_DIR "
            "or unset UCCHARAN_OFFLINE"
        )
    try:
        with urllib.request.urlopen(url, timeout=60) as r:  # noqa: S310 (fixed https URL)
            blob = r.read(PACKS[name][1] + 1)
    except OSError as e:
        raise PackError(f"could not download pack {name!r} from {url}: {e}") from e
    _verify(name, blob, url)
    try:
        cached.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(dir=cached.parent, delete=False) as tmp:
            tmp.write(blob)
        os.replace(tmp.name, cached)
    except OSError:
        pass  # a read-only home still works, just without a cache
    return blob


def installed(name: str) -> bool:
    """True when a verified copy of the pack is in the data directory or the cache."""
    for d in [*_data_dirs(), cache_dir()]:
        f = d / f"{name}.ucd"
        if f.is_file():
            try:
                _verify(name, f.read_bytes(), str(f))
            except PackError:
                continue
            return True
    return False


def download(names: "list[str] | tuple[str, ...]", directory: "str | os.PathLike[str] | None" = None) -> list[Path]:
    """Fetch packs for later, offline use: into ``directory`` (to be named by
    ``UCCHARAN_DATA_DIR``) or, without one, into the cache. Returns the files."""
    out = []
    for name in names:
        blob = fetch(name)
        target = (Path(directory) if directory is not None else cache_dir()) / f"{name}.ucd"
        if not target.is_file() or target.read_bytes() != blob:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(blob)
        out.append(target)
    return out


def _optional(name: str) -> bool:
    return name in SHARE_ALIKE


def main(argv: "list[str] | None" = None) -> int:
    import argparse

    ap = argparse.ArgumentParser(
        prog="python -m uccharan.packs",
        description="List uccharan's language packs, or download some for offline use.",
    )
    ap.add_argument("names", nargs="*", help="packs to download (language tags such as de, fr, ur; kokoro-en-us; xlit-hi)")
    ap.add_argument(
        "--all",
        action="store_true",
        help="every pack except the CC BY-SA 4.0 ones (wikipron-*, xlit-*, stress-ru, stress-uk), which are fetched only when named",
    )
    ap.add_argument("--dir", help="directory to write to (default: the cache); name it in UCCHARAN_DATA_DIR later")
    args = ap.parse_args(argv)
    names = list(args.names) + ([n for n in PACKS if not _optional(n)] if args.all else [])
    if not names:
        for n, (_, size) in PACKS.items():
            state = "installed" if installed(n) else "not installed"
            note = "  (CC BY-SA 4.0)" if _optional(n) else ""
            print(f"{n:16} {size:>9} bytes  {state}{note}")
        return 0
    try:
        for f in download(names, args.dir):
            print(f)
    except PackError as e:
        print(f"uccharan: {e}", file=sys.stderr)
        return 1
    return 0


def ensure(lang: str, profile: str = "espeak-ipa") -> None:
    """Load whatever packs ``lang`` with ``profile`` needs and are not loaded yet."""
    for name in _native.missing_packs(lang, profile):
        _native.load_pack(fetch(name))

