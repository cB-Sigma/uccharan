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
    "ca": ("f43c4166a27da16e50054ad17023a50441ce5ca667fe146e0caa98ad48ba3a32", 194839),
    "cmn": ("c02d6509aca04dc4b99ade4e9db0d0599d3de98e3ecbde78a46bb68978823596", 1970994),
    "cs": ("9f4da9b8fba91aa9f39270d07dec9a72cee4b8373d3d917191a686a2462bb1c8", 77151),
    "da": ("31ea15551be0bbaf1ceb8793acabf45d216041e742f1b4ddd45855f5a65ae78d", 657638),
    "de": ("5a604a6503873a2d7f1e53c647e39a463b7696d8a8b20baf6be4ad5c610ea9cf", 372646),
    "en-gb": ("c267d028790da5440ae90df87da7b131800f7932124afe356193e387aaab13ad", 707290),
    "en-us": ("337e2c2c25c3d1a376f857634c20e2a220bcc91e65876ec58623f2feaf997aac", 727189),
    "fa": ("fb9ec449eb8d5106aad8e1ce93058e1a0d72cc309f75d66e509b2d32825355d2", 1151366),
    "fi": ("68b0f8d7f6454db01a4874344e853dac5b5f54e0b9acbabc39d838a9bade2255", 136680),
    "fr": ("f09e6d36ebf29950099d3df4b4587ce9409b68f52085d700b6418ba11ca2dec9", 181277),
    "he": ("77073b28ef9b4696b6c0e15a41bc753b5d2cbedb19686284524596489fea7776", 8516),
    "hi": ("970df73a97f846c7089d8794acce6f54f745ffcbfa208b77a5710ad84a2e3a31", 2964),
    "hu": ("24a33b41ada5eccb82ede40f1dbe9677a367a679cc474866c071fdaba9c338da", 44777),
    "it": ("f500dc08197da28721172218146ba468939964a8e7265f7b81ae6cf6d4449819", 188304),
    "kokoro-en-gb": ("dcd66185dfe6f43c0d244287ffbd895a0f17465e533d1d0394a7d9ed9d7ccea0", 2066805),
    "kokoro-en-us": ("05a70e6f2314c04fcfc7b0a50387025a4919436551cb69a6074417df0641aa76", 1914413),
    "nb": ("5fc4c96d82e288050f78b6aaa94a96484ebe07f79f12b8a78b3f46d10eb4c8f1", 366499),
    "nl": ("74ac5c59314639fcc79c0b8880c25c5036c27c5acea4e762ce6cf1e876bd6ca0", 242384),
    "pl": ("bbd723181b9923b6aa567f59100c37bf60682f3b520122b2abdaf6c0a957a84d", 239163),
    "pt": ("7662c0faf867e2dff2da29f1a4b927ca2f9bfc9a979dab308e0ab44d80cdaec8", 215118),
    "pt-br": ("181a522f2df06ed6897ed67b2f0235f4162390ab215d15d72182caa863fb199c", 170933),
    "ro": ("8f60693549f155fa6a30accbda95e8750e296668a9f14cf073f2b79bda6fd9d3", 308230),
    "sd": ("2b7fa672f8212c400ec54b69b45d696d32a84c693eee8163ddf52ef26c00a99b", 119911),
    "sv": ("0db60d4b4ab24d2e1d373eb185c346631bfd812797dc65a6383ad867b69e9af9", 171085),
    "th": ("64c3dcb62d4223b4724f8ecff4cd8cb8c0ccefe21099034d8610ee16d38e5dc7", 894982),
    "tr": ("c52bbb871db4aa0f9df2a4be2b59a109962a316b02a73d156b62165ac76ce35b", 230491),
    "ur": ("acd79fd0c91e2feb76d64115ae24f5e68fc841866381185bc6dfeb36af9f7936", 542615),
    "yue": ("1e90bdce5aa293abe6f0b2e9abf09320b87a17f8197b7335277ce13db94d3838", 1272193),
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

