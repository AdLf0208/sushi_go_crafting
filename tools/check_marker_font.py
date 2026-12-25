#!/usr/bin/env python3
"""Prove the marker-glyph font's bitmap provider actually resolves to a sheet.

Horizon's `FontManager.load_providers` passes each bitmap provider to
`load_bitmap`, which reads `resource_path(p["file"], "textures", "")`: the
provider's `file` must name the `.png` (as vanilla's `minecraft:font/ascii.png`
does), because `resource_path` appends an empty extension. A provider whose
`file` omits `.png` loads no glyphs and every weight marker draws as the
default font's missing-glyph box, even though the sheet is in the package.

This checks the delivered `.hmod`: the provider's `file` names a sheet that is
present in the archive, the sheet is the expected 24x8 three-cell RGBA bitmap,
and its `chars` row lists the jar's three weight glyphs (`▾▴･`).

    python3 tools/check_marker_font.py             # the delivered .hmod
    python3 tools/check_marker_font.py --selftest  # prove the check can fail

Exit 0 when the font resolves to its sheet, 1 otherwise.
"""
import argparse
import io
import json
from pathlib import Path
import struct
import sys
import zipfile
import zlib

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "sushigocrafting.hmod"
NS = "sushigocrafting"
FONT_JSON = f"assets/{NS}/font/markers.json"
GLYPHS = "\u25be\u25b4\uff65"


def check_bytes(data: bytes, label: str, echo: bool) -> list[str]:
    """Validate the font provider and its sheet in one `.hmod` archive."""
    problems: list[str] = []
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        names = set(archive.namelist())
        if FONT_JSON not in names:
            return [f"{label}: missing {FONT_JSON}"]
        try:
            doc = json.loads(archive.read(FONT_JSON))
        except (ValueError, UnicodeDecodeError) as exc:
            return [f"{label}: {FONT_JSON} is not JSON: {exc}"]
        providers = doc.get("providers")
        if not isinstance(providers, list) or not providers:
            return [f"{label}: {FONT_JSON} has no providers"]
        provider = providers[0]
        if provider.get("type") != "bitmap":
            problems.append(f"{label}: first provider is {provider.get('type')!r}, not bitmap")
        chars = provider.get("chars")
        if chars != [GLYPHS]:
            problems.append(f"{label}: provider chars {chars!r} != [{GLYPHS!r}]")
        if provider.get("ascent") != 7 or provider.get("height") != 8:
            problems.append(f"{label}: ascent/height {provider.get('ascent')}/{provider.get('height')} != 7/8")
        file = provider.get("file", "")
        # `Font::resource_path(file, "textures", "")` produces this exact name.
        ns, sep, path = file.partition(":")
        if not sep:
            ns, path = "minecraft", file
        sheet_name = f"assets/{ns}/textures/{path}"
        if not file.endswith(".png"):
            problems.append(
                f"{label}: bitmap file {file!r} has no .png; Horizon reads "
                f"{sheet_name!r} and will load zero glyphs"
            )
        if sheet_name not in names:
            problems.append(f"{label}: bitmap sheet {sheet_name} is absent from the package")
        else:
            sheet = archive.read(sheet_name)
            if sheet[:8] != b"\x89PNG\r\n\x1a\n":
                problems.append(f"{label}: {sheet_name} is not a PNG")
            else:
                width, height = struct.unpack(">II", sheet[16:24])
                if (width, height) != (24, 8):
                    problems.append(f"{label}: {sheet_name} is {width}x{height}, not 24x8")
                elif echo:
                    print(f"  {label}: {FONT_JSON} -> {sheet_name} ({width}x{height}, {len(sheet)} B)")
        if echo and not problems:
            print(f"  {label}: chars={chars!r} ascent={provider.get('ascent')} height={provider.get('height')}")
    return problems


def selftest(package: bytes) -> int:
    """Put the original defect back in memory and prove the check rejects it."""
    with zipfile.ZipFile(io.BytesIO(package)) as archive:
        files = {name: archive.read(name) for name in archive.namelist()}
    doc = json.loads(files[FONT_JSON])
    doc["providers"][0]["file"] = f"{NS}:font/markers"
    files[FONT_JSON] = json.dumps(doc).encode()
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as out:
        for name, raw in files.items():
            out.writestr(name, raw)
    problems = check_bytes(buf.getvalue(), "selftest(no-.png)", echo=False)
    if problems:
        print("PASS: --selftest rejects a provider whose file omits .png")
        for p in problems:
            print(f"  {p}")
        return 0
    print("FAIL: --selftest accepted the missing-.png defect", file=sys.stderr)
    return 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--selftest", action="store_true",
                        help="run the check with the defect put back; it must fail")
    args = parser.parse_args()
    if not PACKAGE.is_file():
        print(f"FAIL: missing {PACKAGE}", file=sys.stderr)
        return 1
    package = PACKAGE.read_bytes()
    print(f"== marker glyph font in {PACKAGE.relative_to(ROOT)} ==")
    problems = check_bytes(package, PACKAGE.name, echo=True)
    if args.selftest:
        code = selftest(package)
        if code:
            return code
    if problems:
        for p in problems:
            print(f"FAIL: {p}", file=sys.stderr)
        return 1
    print("PASS: the marker bitmap provider resolves to its 24x8 sheet")
    return 0


if __name__ == "__main__":
    sys.exit(main())
