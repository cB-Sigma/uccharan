import os
from pathlib import Path

# Tests never download: the packs come from the source tree, and are still
# checked against the sums in uccharan/packs/__init__.py.
_CRATES = Path(__file__).resolve().parents[3] / "crates"
_DATA = _CRATES / "uccharan" / "data"
_TABLES = _CRATES / "uccharan-data" / "data"
_PACKS = _CRATES.parent / "data" / "packs"  # the Japanese dictionary
os.environ.setdefault("UCCHARAN_DATA_DIR", os.pathsep.join([str(_DATA), str(_TABLES), str(_PACKS)]))
os.environ["UCCHARAN_OFFLINE"] = "1"
