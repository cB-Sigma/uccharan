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
    "ca": ("695acd38d4c5609b75e5228fb78f018fbd614cec4166b53ab7cd882a5606099b", 176349),
    "cmn": ("5017186d27e21d3d9480359bc72e14e7a64f2df67c00d0642e7e5f7501e33c44", 831961),
    "cs": ("1aea9e03faf2dc596b147900c0f83f475baf8df7d22f2d0d150b406fe2cf9d06", 62930),
    "da": ("f4d499800b6198cf2a09f66c5e74d18a18d4813c12628e1c161e2e6cb4c156bb", 514421),
    "de": ("288576de700ef644cd6a580806faab0b799a963f51088b84381188bf30d0496e", 321443),
    "en-gb": ("f1726e9a7e8266e115515d7f9c661e6a5eaac662147380cb7c3b6203b9d9dc3f", 511323),
    "en-us": ("1feaa770e29928f8bc95a2653093852febd108a9697901b575a8aba5f5cd6fae", 522333),
    "fa": ("bc3b17b8ee54f2abe2bdf4ee55314d986f8db6ed85b465bd4281fcef8f6cdbea", 529945),
    "fi": ("f835cf84d2827d4c172fe09e165fa645a0c20d9d2a21deb39b8dd3469d2e791c", 117201),
    "fr": ("5bd96d4a0af822da970f6fcd3faa703942fb64812899fe72900221a94d1d37d4", 152044),
    "he": ("77073b28ef9b4696b6c0e15a41bc753b5d2cbedb19686284524596489fea7776", 8516),
    "hi": ("970df73a97f846c7089d8794acce6f54f745ffcbfa208b77a5710ad84a2e3a31", 2964),
    "hu": ("3b490a2d46f5f1d429021ce934c6e3c9cd73cc8c89a219d530a2403bbb3c447d", 38847),
    "it": ("c4fcd64aa03a686bea73f35519b6cbc22f07a15dd6e7e6eb07b9e6a7fff16df2", 167356),
    "kokoro-en-gb": ("4659f9341e4554924350f83815d7051ac51f9c556de7600f1b34954d0cc3caa6", 715085),
    "kokoro-en-us": ("06e4a66488cc10fc3db0bed4d91d6d4c5e3efe0d760408bf907e6636f9936d6d", 668351),
    "nb": ("ed3bdf989702bc94fa5cbe09f0342c84a22124da1dff9a670b6b4c34be0bc28c", 308197),
    "nl": ("d31f25e162a82fc528443b64192a5715fca7028c6478e75d8c035e63f47989cd", 215129),
    "pl": ("6040a1e6a2f6fca167917214f27809a24680b57bbdd495738c204810c2a19379", 158407),
    "pt": ("6e27dd457551bf63278172fe5bc18d2b05bb15a113663a2a97bfd29f2b3f0cd0", 203083),
    "pt-br": ("327dd5af54b97c0efbc50e2c32df06ea5a2ab95094909fa3759123df9aa60dab", 164689),
    "ro": ("38c18b5b4c440422fd62e1a1f3e8b574eec60676fbb8c20ea6f432b836bae9ed", 255979),
    "sd": ("5245a4886fbbd5d24d78a3fb9d99f7d6a965b07131484bba9126ff5e04c43673", 83464),
    "sv": ("08d86d615e3af61380bf96d494ddf93fc1b76cf24f100e3ad93372c42c0e4fa7", 146699),
    "th": ("ea93b0b9be5f08a92821369093ae5535b1fef891e1064450cbe625ae1b109a15", 199945),
    "tr": ("01a9ed10db519906242050abb5a8b8bde725f297c1f7161bd4c95912d008002c", 161015),
    "ur": ("bdd330f0c6279d06b74879c40eaee0a2059e17409fa6dce6960cced802a55f00", 248647),
    "yue": ("cfbd47f3ea4160ad0bd99b46c113b52cebbd5516a0d88df0ea0ab285bd61849e", 519710),
    "ja": ("47f9574b4033baacd4ab523f4ee0107af058160008031324b84f000bdf04f78d", 3273496),
    "stress-ru": ("0864957971d4b44fbb4a38bf3b3f50aa56e93b247dbe3ec94585dc2e8bdfc8ff", 2739891),
    "stress-uk": ("ffc2ebfd58cac562c27b78843aa1e1471ca1c5355e4c737250d955d8768a0c44", 1087882),
    "wikipron-en-gb": ("0b057f5d1fe7cc9571ca97e34fe42d473af235868fc131f78878ac5f173a6839", 298183),
    "wikipron-en-us": ("b77c1d09fadadbe0a1a545da1ac716087d8bf900e9d0ea027408c96c8ca4f878", 302121),
    "wikipron-hi": ("8ea11d81bf691eeb917823361b6d2d44e787301f3936e171f9e23657dc360104", 99585),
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

