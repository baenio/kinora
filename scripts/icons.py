#!/usr/bin/env python3
"""Generate `crates/kinora-ui/src/icons_data.rs` from `assets/icons/png`.

The PNGs are rasterised from the Lucide SVGs in `assets/icons/lucide` by
`scripts/icons.js`. Run this script after adding or removing an icon:

    python scripts/icons.py
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PNG = ROOT / "assets" / "icons" / "png"
OUT = ROOT / "crates" / "kinora-ui" / "src" / "icons_data.rs"


def main() -> None:
    names = sorted(p.stem for p in PNG.glob("*.png"))
    lines = [
        "// Generated from the Lucide SVG set. Regenerate with scripts/icons.py.",
        "pub fn icon_png(name: &str) -> Option<&'static [u8]> {",
        "    Some(match name {",
    ]
    lines += [
        f'        "{name}" => include_bytes!("../../../assets/icons/png/{name}.png"),'
        for name in names
    ]
    lines += ["        _ => return None,", "    })", "}", "", "pub const NAMES: &[&str] = &["]
    lines += [f'    "{name}",' for name in names]
    lines += ["];", ""]
    OUT.write_text("\n".join(lines), encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} with {len(names)} icons")


if __name__ == "__main__":
    main()
