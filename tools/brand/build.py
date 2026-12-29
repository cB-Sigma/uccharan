#!/usr/bin/env python3
"""Build the brand set in docs/assets/brand.

    pip install fonttools uharfbuzz pillow
    python tools/brand/build.py --fonts DIR      # writes the SVGs and banner pages
    node tools/brand/render.mjs                  # rasterises them with Chromium (Playwright)
    python tools/brand/build.py --fonts DIR --ico

DIR must hold RozhaOne-Regular.ttf, Hind-SemiBold.ttf, Hind-Medium.ttf and
Gentium-Regular.ttf (all: SIL Open Font License 1.1). Text in the
SVGs is shaped with HarfBuzz and written as outlines, so the published files
carry no font.
"""

from __future__ import annotations

import argparse
import math
from pathlib import Path

from glyphs import Face

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "assets" / "brand"
WORK = Path(__file__).resolve().parent / ".work"

VERMILION, RAY, MARIGOLD, INK, IVORY = "#c4321a", "#b92d17", "#f9ae1b", "#1a1233", "#fff0d2"


def bars(x: float, cy: float, heights=(7, 13, 5), w: float = 2.3, gap: float = 1.0) -> str:
    return "".join(
        f'<rect x="{x + i * (w + gap):.2f}" y="{cy - h / 2:.2f}" width="{w}" height="{h}" rx="{w / 2}"/>' for i, h in enumerate(heights)
    )


def mark_shapes(hind: Face, small: bool = False, sound: str = MARIGOLD) -> str:
    """Shapes on the 32-unit grid: the letter उ, then the voice bars."""
    if small:
        d, _ = hind.path("उ", 23.5, 3.0, 24.6)
        return f'<path d="{d}"/><g fill="{sound}">' + bars(20.0, 16.0, heights=(8, 14), w=3.0, gap=2.0) + "</g>"
    d, _ = hind.path("उ", 21.5, 3.4, 23.9)
    return f'<path d="{d}"/><g fill="{sound}">' + bars(19.2, 16.6) + "</g>"


def tile(shapes: str, size: int = 64, clip_id: str = "c0", rx: float = 7) -> str:
    k = size / 32
    return (
        f'<g transform="scale({k:g})"><clipPath id="{clip_id}"><rect width="32" height="32" rx="{rx}"/></clipPath>'
        f'<rect width="32" height="32" rx="{rx}" fill="{VERMILION}"/><g clip-path="url(#{clip_id})"><g fill="{IVORY}">{shapes}</g></g></g>'
    )


def svg(w: float, h: float, body: str, label: str) -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:g} {h:g}" width="{w:g}" height="{h:g}" role="img" aria-label="{label}">\n'
        f"<title>{label}</title>\n{body}\n</svg>\n"
    )


def wordmark(rozha: Face, hind: Face, ink: str) -> tuple[str, float]:
    base = 50.0
    deva, dw = rozha.path("उच्चारण", 58, 82.0, base)
    latin, lw = hind.path("uccharan", 46, 82.0 + dw + 18, base)
    body = tile(mark_shapes(hind), 64, "c1") + f'<path fill="{ink}" d="{deva}"/><path fill="{ink}" d="{latin}"/>'
    return body, 82.0 + dw + 18 + lw


def page(w: int, h: int, fonts: Path, inner: str, radius: int = 0) -> str:
    """A matchbox label: marigold border, vermilion rays, words hanging from a line."""
    face = "".join(
        f"@font-face{{font-family:{fam};font-weight:{wt};src:url('file://{fonts}/{name}.ttf')}}"
        for fam, wt, name in (("Rozha", 400, "RozhaOne-Regular"), ("Hind", 400, "Hind-Medium"), ("Hind", 600, "Hind-SemiBold"), ("Gentium", 400, "Gentium-Regular"))
    )
    return f"""<!doctype html><html><head><meta charset="utf-8"><style>{face}
html,body{{margin:0;background:transparent}}
.card{{position:relative;box-sizing:border-box;width:{w}px;height:{h}px;border:22px solid {MARIGOLD};border-radius:{radius}px;overflow:hidden;
  font:400 30px/1.4 Hind;color:{IVORY};background:repeating-conic-gradient(at 50% 46%,{VERMILION} 0 6.4deg,{RAY} 6.4deg 12.8deg)}}
.card::before{{content:"";position:absolute;inset:8px;border:3px solid {MARIGOLD};border-radius:{max(0, radius - 24)}px}}
.card>*{{position:absolute}}
.line{{height:14px;border-radius:7px;background:{IVORY}}}
.deva{{font:400 200px/1 Rozha}}
.latin{{font:600 64px/1 Hind;color:{MARIGOLD}}}
.ipa{{font:400 96px/1 Gentium;color:{MARIGOLD}}}
.say{{font:400 46px/1.16 Rozha}}
</style></head><body><div class="card">{inner}</div></body></html>"""


def motif(x0: float, top: float, width: float, tallest: float, n: int = 31) -> str:
    """The voice: bars that hang from the line, longest in the middle."""
    step = width / n
    out = ""
    for i in range(n):
        d = abs(i - (n - 1) / 2) / (n / 2)
        ln = tallest * (1 - 0.72 * d * d) * (0.42 + 0.58 * abs(math.sin(i * 1.93 + 0.7)))
        out += (
            f'<div style="left:{x0 + i * step:.1f}px;top:{top}px;width:{step * 0.58:.1f}px;height:{ln:.0f}px;'
            f'background:{MARIGOLD if i % 2 else IVORY};border-radius:0 0 {step * 0.29:.1f}px {step * 0.29:.1f}px"></div>'
        )
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--fonts", type=Path, required=True)
    ap.add_argument("--ico", action="store_true", help="assemble favicon.ico from the rendered PNGs")
    args = ap.parse_args()
    fav = OUT / "favicon"
    if args.ico:
        from PIL import Image

        imgs = [Image.open(fav / f"favicon-{s}.png").convert("RGBA") for s in (16, 32, 48)]
        imgs[-1].save(fav / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)], append_images=imgs[:-1])
        print("favicon.ico")
        return
    fonts = args.fonts.resolve()
    rozha, hind = Face(str(fonts / "RozhaOne-Regular.ttf")), Face(str(fonts / "Hind-SemiBold.ttf"))
    fav.mkdir(parents=True, exist_ok=True)
    WORK.mkdir(exist_ok=True)
    big, small = mark_shapes(hind), mark_shapes(hind, small=True)
    mono = mark_shapes(hind, sound="currentColor")

    (OUT / "logo-mark.svg").write_text(svg(64, 64, tile(big), "uccharan"), encoding="utf-8")
    (OUT / "logo-mark-small.svg").write_text(svg(32, 32, tile(small, 32), "uccharan"), encoding="utf-8")
    (OUT / "logo-mark-mono.svg").write_text(svg(64, 64, f'<g transform="scale(2)" fill="currentColor">{mono}</g>', "uccharan"), encoding="utf-8")
    (fav / "favicon.svg").write_text(svg(32, 32, tile(small, 32), "uccharan"), encoding="utf-8")
    for dark in (True, False):
        body, width = wordmark(rozha, hind, IVORY if dark else INK)
        name = "dark" if dark else "light"
        (OUT / f"logo-wordmark-{name}.svg").write_text(svg(round(width + 2), 64, body, "uccharan · उच्चारण"), encoding="utf-8")

    # Full-bleed app icons (no rounded corners: the platform masks them).
    full = svg(64, 64, tile(big, 64, "c0", rx=0), "uccharan")
    (WORK / "icon-full.svg").write_text(full, encoding="utf-8")
    (WORK / "icon-small.svg").write_text(svg(32, 32, tile(small, 32), "uccharan"), encoding="utf-8")
    (WORK / "icon-mark.svg").write_text(svg(64, 64, tile(big), "uccharan"), encoding="utf-8")

    # The banner (2000 x 600, drawn at 1.6x) and the social preview (1280 x 640).
    banner = (
        '<div class="line" style="left:110px;top:96px;width:1736px"></div>'
        '<div class="deva" style="left:120px;top:53px;font-size:230px">उच्चारण</div>'
        '<div class="latin" style="left:128px;top:352px;font-size:84px">uccharan</div>'
        '<div style="left:128px;top:452px;font-size:32px">73 languages · Rust, Python, JavaScript, C, Android, iOS</div>'
        + motif(960, 110, 880, 190)
        + '<div class="ipa" style="left:960px;top:300px;width:880px;text-align:center;font-size:112px">ʊcːˈaːɾəɳ</div>'
        '<div class="say" style="left:960px;top:442px;width:880px;text-align:center;font-size:50px">Text in, pronunciation out</div>'
    )
    (WORK / "banner.html").write_text(page(2000, 600, fonts, banner, radius=34), encoding="utf-8")
    social = (
        '<div class="line" style="left:90px;top:112px;width:1056px"></div>'
        '<div style="left:0;top:75px;width:1236px;text-align:center" class="deva">उच्चारण</div>'
        '<div class="latin" style="left:0;top:328px;width:1236px;text-align:center">uccharan</div>'
        '<div class="say" style="left:0;top:418px;width:1236px;text-align:center">Text in, pronunciation out</div>'
        '<div style="left:0;top:492px;width:1236px;text-align:center;font-size:27px">73 languages · Rust, Python, JavaScript, C, Android, iOS · Apache-2.0</div>'
    )
    (WORK / "social-preview.html").write_text(page(1280, 640, fonts, social), encoding="utf-8")
    button = (
        f"<!doctype html><html><head><meta charset='utf-8'><style>@font-face{{font-family:Hind;font-weight:600;src:url('file://{fonts}/Hind-SemiBold.ttf')}}"
        "html,body{margin:0;background:transparent}.b{display:inline-flex;align-items:center;gap:12px;height:56px;padding:0 28px;border-radius:14px;"
        f"background:{MARIGOLD};color:{INK};font:600 23px/1 Hind}}</style></head><body><div class='b' id='b'><span style='padding-top:4px'>Try the live demo</span>"
        f"<svg width='20' height='20' viewBox='0 0 18 18' fill='none' stroke='{INK}' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'><path d='M4 9h10M9.5 4.5 14 9l-4.5 4.5'/></svg></div></body></html>"
    )
    (WORK / "button.html").write_text(button, encoding="utf-8")
    # Review sheet: the mark at 16/32/64/256 on dark and light.
    sheet = "<html><body style='margin:0;font:13px sans-serif'>"
    for bg, fg in ((INK, IVORY), ("#fff", INK)):
        sheet += f"<div style='background:{bg};color:{fg};padding:20px'>"
        for label, shapes, sizes in (("logo-mark", big, (20, 32, 64, 256)), ("logo-mark-small", small, (16, 18, 20, 32))):
            sheet += f"<div style='margin:8px 0'>{label}: " + "".join(
                f"<span style='display:inline-block;width:{s}px;height:{s}px;margin:8px;vertical-align:bottom'>"
                f"<svg viewBox='0 0 32 32' width='{s}' height='{s}'>{tile(shapes, 32, f'k{s}{label}')}</svg></span>" for s in sizes
            ) + "</div>"
        body, width = wordmark(rozha, hind, fg)
        sheet += f"<svg width='{width:.0f}' height='64' viewBox='0 0 {width:.0f} 64'>{body}</svg> &nbsp; <svg width='{width * 0.45:.0f}' height='29' viewBox='0 0 {width:.0f} 64'>{body}</svg></div>"
    (WORK / "sheet.html").write_text(sheet + "</body></html>", encoding="utf-8")
    print("wrote SVGs to", OUT, "and pages to", WORK)


if __name__ == "__main__":
    main()
