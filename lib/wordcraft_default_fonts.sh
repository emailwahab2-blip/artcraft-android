#!/usr/bin/env bash
# WordCraft Plus: font bawaan dokumen. Aptos (bawaan WordCraft/Word 365) tidak ada di Android,
# jadi Latin -> "Noto Serif" (keluarga serif bawaan Android, /system/fonts) dan Arab (complex
# script) -> "LPMQ Isep Misbah" (ditanam & dipasang oleh lib/wordcraft_quran.sh saat app jalan).
# Berlaku untuk dokumen BARU (gaya Normal, judul, font tema) dan sebagai cadangan teks tanpa font.
# Usage: wordcraft_default_fonts.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "wordcraft" ]] || exit 0

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

doc = Path(sys.argv[1]) / "crates/doc/src"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  {tag}: sudah"); return
    if s.count(old) != 1:
        sys.exit(f"wordcraft_default_fonts: pola untuk {tag} tidak tunggal/tak ada di {path}")
    path.write_text(s.replace(old, new, 1))
    print(f"  {tag}: OK")

st = doc / "styles.rs"
sub(st, 'pub const BODY_FONT: &str = "Aptos";', 'pub const BODY_FONT: &str = "Noto Serif";', "font isi -> Noto Serif")
sub(st, 'pub const HEADING_FONT: &str = "Aptos Display";', 'pub const HEADING_FONT: &str = "Noto Serif";', "font judul -> Noto Serif")
sub(st, 'default_chr: CharProps { font: Some(BODY_FONT.into()), size: Some(12.0),',
    'default_chr: CharProps { font: Some(BODY_FONT.into()), font_cs: Some("LPMQ Isep Misbah".into()), size: Some(12.0),',
    "font Arab bawaan -> LPMQ Isep Misbah")
PY
echo "wordcraft_default_fonts: font bawaan Noto Serif + LPMQ Isep Misbah"
