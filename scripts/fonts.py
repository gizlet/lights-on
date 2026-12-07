"""Subsets the bundled fonts to the characters the game can draw: every
character in src/*.rs plus printable ASCII. Rerun after changing text.

    python3 scripts/fonts.py NOTO_SANS_SC_BOLD ZCOOL_KUAILE

Needs fonttools (`pip install fonttools`). Reports characters a font lacks,
which raylib would draw as '?'.
"""

import pathlib
import string
import subprocess
import sys

from fontTools.ttLib import TTFont

root = pathlib.Path(__file__).resolve().parent.parent
chars = set(string.printable) - set("\t\n\r\x0b\x0c")
for source in sorted((root / "src").glob("*.rs")):
    chars |= set(source.read_text(encoding="utf-8")) - set("\t\n\r")
text = "".join(sorted(chars))
out = root / "assets" / "fonts"
out.mkdir(parents=True, exist_ok=True)
for source, name in ((sys.argv[1], "NotoSansSC-Bold-subset.otf"), (sys.argv[2], "ZCOOLKuaiLe-subset.ttf")):
    cmap = TTFont(source).getBestCmap()
    missing = "".join(c for c in text if ord(c) not in cmap and not c.isspace())
    subprocess.run(
        [sys.executable, "-m", "fontTools.subset", source, f"--text={text}", f"--output-file={out / name}",
         "--layout-features=*", "--notdef-outline"],
        check=True,
    )
    print(f"{name}: {len(text)} characters, {(out / name).stat().st_size // 1024} KB, missing: {missing or 'none'}")
