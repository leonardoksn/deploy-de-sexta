#!/usr/bin/env python3
"""Compara duas pastas de fotos e escreve só os nomes das que mudaram.

    python3 tools/comparar_fotos.py <antes> <depois>

Sai com 0 se nada mudou e com 1 se algo mudou. Precisa do Pillow.
"""
import sys
from pathlib import Path

from PIL import Image, ImageChops

# Um pixel conta como mudado quando algum canal difere mais do que isto, em 255.
CANAL = 16
# Uma foto muda quando tem mais pixels mudados do que isto.
PIXELS = 60


def changed_pixels(before: Path, after: Path) -> int | None:
    """Quantos pixels passam de CANAL; None quando o tamanho é outro."""
    if before.read_bytes() == after.read_bytes():
        return 0
    with Image.open(before) as a, Image.open(after) as b:
        if a.size != b.size:
            return None
        r, g, blue = ImageChops.difference(a.convert("RGB"), b.convert("RGB")).split()
    worst = ImageChops.lighter(ImageChops.lighter(r, g), blue)
    return sum(worst.histogram()[CANAL + 1 :])


def main() -> int:
    if len(sys.argv) != 3 or not all(Path(p).is_dir() for p in sys.argv[1:]):
        print(__doc__, file=sys.stderr)
        return 2
    before, after = ({p.name: p for p in Path(folder).glob("*.png")} for folder in sys.argv[1:])
    if not before and not after:
        print("nenhuma foto nas duas pastas", file=sys.stderr)
        return 2
    found = []
    for name in sorted(before.keys() | after.keys()):
        if name not in after:
            found.append(f"{name} (só em antes)")
        elif name not in before:
            found.append(f"{name} (só em depois)")
        else:
            count = changed_pixels(before[name], after[name])
            if count is None or count > PIXELS:
                found.append(name)
    print("\n".join(found) if found else "nada mudou")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
