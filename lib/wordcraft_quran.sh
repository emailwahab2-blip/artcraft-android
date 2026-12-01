#!/usr/bin/env bash
# WordCraft Plus: fitur "Sisip Ayat Al-Qur'an" (port WonderQuranLO/AlatkuCraft) + nama tampilan
# "WordCraft Plus" di dalam app (label launcher diatur lewat TITLE di build-common.sh).
# - lib/wordcraft/quran.rs + quran_data/ (quran_kemenag.json, lpmq.ttf) -> crates/ui-egui/src
# - tombol "Sisip Ayat" (grup Al-Qur'an) di awal tab Insert -> perintah ui.quran -> dialog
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

sub(ui / "Cargo.toml", "wordcraft-fonts = { workspace = true }\n",
    "wordcraft-fonts = { workspace = true }\ncraft-zip = { workspace = true }\n", "dependensi craft-zip")
sub(src / "lib.rs", "pub mod documents;\n", "pub mod documents;\npub mod quran;\n", "modul quran")
sub(src / "app/commands.rs", '            "ui.tab" => {\n',
    '            "ui.quran" => {\n                crate::quran::open(self);\n                Value::Null\n            }\n            "ui.tab" => {\n',
    "perintah ui.quran")
sub(src / "app/frame.rs", "        colors::show(self, ctx);\n",
    "        colors::show(self, ctx);\n        crate::quran::show(self, ctx);\n", "dialog di overlay")
sub(src / "icons.rs", "    // Fallback: a rounded tile with the first letter.\n",
    '    if name == "quran" {\n        crate::quran::paint_icon(p, r, c, accent);\n        return;\n    }\n'
    "    // Fallback: a rounded tile with the first letter.\n", "ikon quran")
sub(src / "ribbon/insert.rs", "pub(super) fn insert(app: &mut WordApp, ui: &mut Ui) {\n",
    "pub(super) fn insert(app: &mut WordApp, ui: &mut Ui) {\n"
    "    group(ui, \"Al-Qur'an\", None, app, |ui, app| {\n"
    "        big(ui, app, \"quran\", \"Sisip Ayat\", \"ui.quran\", json!({}), false);\n"
    "    });\n", "tombol ribbon")
# Nama tampilan.
sub(src / "chrome.rs", '                "WordCraft".to_string()\n', '                "WordCraft Plus".to_string()\n', "judul title bar tanpa dokumen")
sub(src / "windows.rs", 'format!("{name}{} - WordCraft", ', 'format!("{name}{} - WordCraft Plus", ', "judul jendela")
sub(src / "dialogs/dispatch.rs", 'ui.label(egui::RichText::new(tl!("WordCraft")).font(semibold(22.0)));',
    'ui.label(egui::RichText::new("WordCraft Plus").font(semibold(22.0)));', "judul Tentang")
PY
echo "wordcraft_quran: Sisip Ayat Al-Qur'an + nama WordCraft Plus dipasang"
