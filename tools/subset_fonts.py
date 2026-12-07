r"""Cuts the bundled fonts down to what Luminifex draws.

Saira Condensed (the text, weights 500 to 800) keeps Latin, punctuation,
arrows and currency signs, plus every non-ASCII character that appears in the
interface texts. Inter Regular stays only as the fallback for what Saira does
not have: Greek and Cyrillic (a captured window's title can be in any of
them). Lucide (the icons) keeps only the icons the interface uses, found as
`\u{eXXX}` in the sources of `luminifex-ui`.

The full fonts live in `crates/luminifex-ui/assets/fonts/full/` (they are not
compiled into the program); the cut ones are written next to them, where
`text.rs` includes them. Run it again after adding an icon or a new kind of
text:

    python tools/subset_fonts.py

It needs fontTools (`pip install fonttools`). A test in `luminifex-ui` checks
that every icon and every interface text has its glyphs in the cut fonts.
"""

import re
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "crates" / "luminifex-ui" / "assets" / "fonts"
FULL = FONTS / "full"

# What Saira keeps, besides the characters found in the texts.
SAIRA_RANGES = [
    (0x0020, 0x007E),  # Basic Latin
    (0x00A0, 0x024F),  # Latin-1 Supplement, Latin Extended-A and B
    (0x2000, 0x206F),  # General punctuation
    (0x20A0, 0x20CF),  # Currency signs
    (0x2190, 0x21FF),  # Arrows
    (0x2212, 0x2212),  # Minus sign
]
# What Inter keeps: the alphabets Saira does not have.
INTER_RANGES = [
    (0x0370, 0x03FF),  # Greek
    (0x0400, 0x04FF),  # Cyrillic
]
FEATURES = ["kern", "liga", "calt", "ccmp", "locl", "mark", "mkmk", "case"]
SAIRA_FILES = [f"SairaCondensed-{w}.ttf" for w in ("Medium", "SemiBold", "Bold", "ExtraBold")]
INTER_FILES = ["Inter-Regular.ttf"]


def icon_codepoints() -> set[int]:
    """The private-use code points of the icons written as `\\u{eXXX}`."""
    found: set[int] = set()
    for source in (ROOT / "crates" / "luminifex-ui" / "src").rglob("*.rs"):
        for match in re.finditer(r"\\u\{(e[0-9a-fA-F]{3})\}", source.read_text(encoding="utf-8")):
            found.add(int(match.group(1), 16))
    return found


def text_codepoints() -> set[int]:
    """Every non-ASCII character in the interface texts."""
    text = "".join(
        source.read_text(encoding="utf-8")
        for source in (ROOT / "crates" / "luminifex-domain" / "src" / "i18n").rglob("*.rs")
    )
    return {ord(c) for c in text if ord(c) > 127 and not 0xE000 <= ord(c) <= 0xF8FF}


def cut(source: Path, target: Path, unicodes: set[int], features: list[str]) -> None:
    options = subset.Options()
    options.layout_features = features
    options.hinting = True  # without it the pixels of the glyphs change
    options.glyph_names = False
    options.notdef_outline = True
    # All the names: the typographic family and style (IDs 16 and 17) are how
    # "Inter Medium" is found as the Medium weight of the family "Inter".
    options.name_IDs = ["*"]
    options.legacy_kern = False
    font = subset.load_font(str(source), options)
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=sorted(unicodes))
    subsetter.subset(font)
    subset.save_font(font, str(target), options)
    font.close()


def main() -> int:
    if not FULL.is_dir():
        print(f"missing {FULL}", file=sys.stderr)
        return 1
    saira = set()
    for first, last in SAIRA_RANGES:
        saira.update(range(first, last + 1))
    saira |= text_codepoints()
    for name in SAIRA_FILES:
        cut(FULL / name, FONTS / name, saira, FEATURES)
    inter = set()
    for first, last in INTER_RANGES:
        inter.update(range(first, last + 1))
    for name in INTER_FILES:
        cut(FULL / name, FONTS / name, inter, FEATURES)

    icons = icon_codepoints()
    cut(FULL / "lucide.ttf", FONTS / "lucide.ttf", icons, [])

    for name in SAIRA_FILES + INTER_FILES + ["lucide.ttf"]:
        before = (FULL / name).stat().st_size
        after = (FONTS / name).stat().st_size
        glyphs = len(TTFont(FONTS / name).getGlyphOrder())
        print(f"{name}: {before:>8} -> {after:>8} bytes, {glyphs} glyphs")
    print(f"icons kept: {len(icons)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
