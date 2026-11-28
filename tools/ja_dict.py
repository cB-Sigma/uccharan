#!/usr/bin/env python3
"""Build the Japanese dictionary pack (data/packs/ja.ucd).

    python tools/ja_dict.py --work /path/to/downloads

Downloads the Open JTalk 1.11 source release (Modified BSD; its dictionary,
mecab-naist-jdic, is NAIST-jdic with Open JTalk's pronunciation and accent
fields, BSD-3-Clause), checks its SHA-256 sum, unpacks the dictionary
directory into ``--work`` and runs ``lexgen ja`` on it. The pack is the same
byte for byte on every run.
"""

from __future__ import annotations

import argparse
import hashlib
import subprocess
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
URL = "https://downloads.sourceforge.net/project/open-jtalk/Open%20JTalk/open_jtalk-1.11/open_jtalk-1.11.tar.gz"
SHA256 = "20fdc6aeb6c757866034abc175820573db43e4284707c866fcd02c8ec18de71f"
DIC = "open_jtalk-1.11/mecab-naist-jdic"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--work", type=Path, required=True)
    args = ap.parse_args()
    args.work.mkdir(parents=True, exist_ok=True)
    tgz = args.work / "open_jtalk-1.11.tar.gz"
    if not tgz.exists():
        req = urllib.request.Request(URL, headers={"User-Agent": "uccharan-build/1.0"})
        with urllib.request.urlopen(req, timeout=300) as r:
            tgz.write_bytes(r.read())
    got = hashlib.sha256(tgz.read_bytes()).hexdigest()
    if got != SHA256:
        raise SystemExit(f"{tgz}: SHA-256 {got}, expected {SHA256}")
    with tarfile.open(tgz) as tar:
        members = [m for m in tar.getmembers() if m.name.startswith(DIC + "/") and m.isfile()]
        tar.extractall(args.work, members=members, filter="data")
    subprocess.run(
        ["cargo", "run", "--release", "-p", "uccharan-lexgen", "--", "ja", str(args.work / DIC)],
        cwd=ROOT,
        check=True,
    )


if __name__ == "__main__":
    main()
