#!/usr/bin/env bash
# WordCraft Plus: fitur "Sisip Ayat Al-Qur'an" (port WonderQuranLO/AlatkuCraft) + nama tampilan
# "WordCraft Plus" di dalam app (label launcher diatur lewat TITLE di build-common.sh).
# - lib/wordcraft/quran.rs + quran_data/ (quran_kemenag.json, lpmq.ttf) -> crates/ui-egui/src
# - tombol "Sisip Ayat" (grup Al-Qur'an) di awal tab Insert -> quran::open -> dialog (overlay)
# - ikon SVG lib/wordcraft/quran.svg didaftarkan di set ikon app ("artcraftQuran")
# Ditulis untuk WordCraft v0.20.1 (dikunci di lib/catalog.sh).
# Usage: wordcraft_quran.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "wordcraft" ]] || exit 0
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
UI="$SRC/crates/ui-egui"

mkdir -p "$UI/src/quran_data"
cp "$HERE/wordcraft/quran.rs" "$UI/src/quran.rs"
cp "$HERE/wordcraft/quran_data/quran_kemenag.json" "$HERE/wordcraft/quran_data/lpmq.ttf" "$UI/src/quran_data/"
cp "$HERE/wordcraft/quran.svg" "$UI/icons/artcraftQuran.svg"

python3 - "$UI" <<'PY'
import sys
from pathlib import Path

ui = Path(sys.argv[1])
src = ui / "src"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  {tag}: sudah"); return
    if s.count(old) != 1:
        sys.exit(f"wordcraft_quran: pola untuk {tag} tidak tunggal/tak ada di {path} ({s.count(old)})")
    path.write_text(s.replace(old, new, 1))
    print(f"  {tag}: OK")

# Hanya bagian [dependencies]: di v0.20.1 craft-zip cuma ada di [dev-dependencies] (khusus uji).
cargo = (ui / "Cargo.toml").read_text()
deps = cargo.split("[dependencies]", 1)[1].split("\n[", 1)[0]
if "craft-zip" not in deps:
    sub(ui / "Cargo.toml", "wordcraft-fonts = { workspace = true }\n",
        "wordcraft-fonts = { workspace = true }\ncraft-zip = { workspace = true }\n", "dependensi craft-zip")
else:
    print("  dependensi craft-zip: sudah ada di [dependencies]")
sub(src / "lib.rs", "pub mod documents;\n", "pub mod documents;\npub mod quran;\n", "modul quran")
sub(src / "app/frame.rs", "        crate::font_download::tick(self);\n",
    "        crate::font_download::tick(self);\n        crate::quran::show(self, ctx);\n", "dialog di overlay")
sub(src / "icons.rs", '    ("symbol", include_bytes!("../icons/symbol.svg")),\n',
    '    ("symbol", include_bytes!("../icons/symbol.svg")),\n    ("artcraftQuran", include_bytes!("../icons/artcraftQuran.svg")),\n', "ikon quran")
sub(src / "ribbon/insert.rs", "pub(super) fn insert(row: &mut RibbonRow<'_>, app: &mut WordApp) {\n",
    "pub(super) fn insert(row: &mut RibbonRow<'_>, app: &mut WordApp) {\n"
    "    row.group(RibbonGroup::new(\"artcraftQuran\", \"Al-Qur'an\", IconId::new(\"artcraftQuran\").into()), |ui| {\n"
    "        if Button::new(\"Sisip Ayat\")\n"
    "            .icon(IconId::new(\"artcraftQuran\"))\n"
    "            .tooltip(\"Sisip Ayat Al-Qur'an\")\n"
    "            .arrangement(Arrangement::Stacked)\n"
    "            .show(ui)\n"
    "            .clicked()\n"
    "        {\n"
    "            crate::quran::open(app);\n"
    "        }\n"
    "    });\n", "tombol ribbon")
# Nama tampilan.
sub(src / "chrome/title_bar.rs", '        Title::new("WordCraft")\n', '        Title::new("WordCraft Plus")\n', "judul title bar tanpa dokumen")
sub(src / "credits.rs", '                tl!("WordCraft").to_string(),\n', '                "WordCraft Plus".to_string(),\n', "judul Tentang")
PY
echo "wordcraft_quran: Sisip Ayat Al-Qur'an + nama WordCraft Plus dipasang"
