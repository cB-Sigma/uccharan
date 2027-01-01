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
    "ca": ("2c05a6d6baabfe06cc648d49bf037c9f6679fa6f7d8b3236fa55fa64454db2b3", 176094),
    "cmn": ("bca97b7bfb7119107dac57d24ae41645f8a6c6152e361688fc47dc7d32b8e176", 1934126),
    "cs": ("8871eb9e568b86224cb4bb82320c0861333d62fd6960ba82f9623f5e91ec8013", 62780),
    "da": ("27fc7e8e53dab8496d58adc37313d44dd46e1e53571bf0084f4217a491722015", 512954),
    "de": ("5b7fcc326257de193e70ce9aa25e8590e8be2ab9ed5cdeb1d94430850806a8b9", 320462),
    "en-gb": ("87a4fcde361250677e10b69939efa95d92cf98176040f9a1f109a95b81a36ea7", 509471),
    "en-us": ("36eb02f1ebc1c6f29bc3f32296631b410bb7b8af41aaa22f711e3552488de7d4", 520112),
    "fa": ("71ccbb94d5d10bb0baf3f9a1585392158548959a1e3ac90faef6726bdfacb080", 527410),
    "fi": ("e2bd5bdb36f26a78c6f42a60f4011e53f5f2818b9a8a7466fe0c4f7ea7773566", 117123),
    "fr": ("7b08a7e657212006c870f62ef49383f4d932ab045d2afbea049b3970a9bd2ba0", 151785),
    "he": ("77073b28ef9b4696b6c0e15a41bc753b5d2cbedb19686284524596489fea7776", 8516),
    "hi": ("970df73a97f846c7089d8794acce6f54f745ffcbfa208b77a5710ad84a2e3a31", 2964),
    "hu": ("b557580570a7493dd2ec095a04a4155d90993aa395d05711240c55f26316dad1", 38710),
    "it": ("08a7ffa3d3b8692fb86ba22fc658fb1463ef9b2cf30b6f2494013037750520a7", 167245),
    "kokoro-en-gb": ("80c573496613625aec526347be36942157cb725f655caee8559d8cf6a1c49d8e", 709127),
    "kokoro-en-us": ("33e399bb5db8a64eb318f23787cf5383eec7bd59d3e378936ed64caf1330f622", 663002),
    "nb": ("cceca1296dcd3b6cb53f94d09da4c5472faafcb2f2d625a43445dc5c50b020ae", 307798),
    "nl": ("a6979af73e15387fa118cb7dff2f9f187624b4de69b0e68b6e418f1ae603ab0e", 214789),
    "pl": ("1c660deeca4c73d31b8bc42347b23f332f71c5cc29c85542ed9f1d8fe70ba0e1", 157838),
    "pt": ("f10bc6323c8493dd9d3e64762215c16d47d25dbb59662cc1a54401f8c4b5b0c2", 202944),
    "pt-br": ("724023ee109a98afdd1fe27d3085b9d77e9d104c775ef22b190a7ceb5df74046", 164567),
    "ro": ("6bb34f584cc3a04072e035da77e0ee29f1144062a7e7526a081648c3250bae9d", 255591),
    "sd": ("9f07fb14eee21bf98f30db07d4b97428cb07520b653e4b2fcc8175a5830d2f62", 83248),
    "sv": ("54a9a07124e1f3954ee294510c3ac78606226986476338777cb89be3b153acfd", 146557),
    "th": ("6edbf39b12c0e0ba7af81f223ddb8f1b916ef0b98e37006262a9566f3c26b115", 894708),
    "tr": ("0500a41d6b505aa1423b84407d77aa2c7ccf2008569ef4c2f40cc87a93bae2da", 160634),
    "ur": ("ba318781443ddac342034d7d3f750f498a564c98dc80b827279df1e04f91f197", 246622),
    "yue": ("0c3ccd39ce1329b2edfdb54d0dc24d2e40db4c8586a02b58d6f380818fa6d535", 1248465),
    "ja": ("5f37d145cdd39bbaf6515a262755305074f3b8aca3035fcc0b637edf963d7a06", 8446227),
    "stress-ru": ("20eb24d983ce75ffe6bef09a872d777ae74a4f3ec5987ae241e750e512530daa", 5523390),
    "stress-uk": ("53d85a232af9da0391529742a3648e15175e043f8285dfd4f9cc4f64d1607b89", 2139316),
    "wikipron-en-gb": ("04683c84c64aa3daefe99ab66582e541995cc3cfa2d2e58193c36bf0fdaefb61", 728103),
    "wikipron-en-us": ("8bd3db37d343c862a93b8350d9b6525a3989ed8e679be79ceb761ebcb612dacf", 741599),
    "wikipron-hi": ("8f5d330038f296d4e712d3a17a0837268bd2a91033d7b029d8fad0952b10a889", 321723),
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

