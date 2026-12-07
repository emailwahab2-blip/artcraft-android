#!/usr/bin/env bash
# DeckCraft: AutoSave ala WordCraft — sakelar "AutoSave" di title bar (kiri, sebelum Quick
# Access Toolbar) + simpan otomatis presentasi yang sudah punya file (.pptx/.deckcraft) setiap
# ada perubahan (2,5 dtk sejak simpan terakhir & 1,5 dtk sejak input terakhir). Di Android,
# `file.save` menulis ke salinan staging lalu SaveMirror menyalinnya ke file asli (SAF).
# Kode: lib/deckcraft/artcraft_autosave.rs → crates/ui-egui/src/app/artcraft_autosave.rs
# Usage: deckcraft_autosave.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "deckcraft" ]] || exit 0
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cp "$HERE/deckcraft/artcraft_autosave.rs" "$SRC/crates/ui-egui/src/app/artcraft_autosave.rs"

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

ui = Path(sys.argv[1]) / "crates/ui-egui/src"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  autosave: {tag} (sudah)")
        return
    if old not in s:
        sys.exit(f"deckcraft_autosave: pola '{tag}' tak ditemukan di {path}")
    path.write_text(s.replace(old, new, 1))
    print(f"  autosave: {tag}")

sub(ui / "app.rs", "mod clipboard;\n", "pub(crate) mod artcraft_autosave;\nmod clipboard;\n", "modul")
sub(ui / "app/frame.rs",
    "    pub(super) fn autosave_if_due(&mut self, ctx: &egui::Context) {\n",
    "    pub(super) fn autosave_if_due(&mut self, ctx: &egui::Context) {\n        self.artcraft_autosave_tick(ctx);\n",
    "tick")
sub(ui / "ribbon/title_bar.rs",
    "        crate::qat::show(app, &mut child);\n",
    "        app.artcraft_autosave_switch(&mut child);\n        crate::qat::show(app, &mut child);\n",
    "sakelar")
# Bidang kiri title bar dilebarkan (420 → 520) agar sakelar + QAT muat.
sub(ui / "ribbon/title_bar.rs",
    "pos2(rect.min.x + 420.0, rect.max.y)",
    "pos2(rect.min.x + 520.0, rect.max.y)",
    "lebar kiri")
sub(ui / "settings.rs",
    "pub fn load(dir: &Path) -> (Option<UiState>, Option<Prefs>) {\n",
    "pub fn load(dir: &Path) -> (Option<UiState>, Option<Prefs>) {\n    crate::app::artcraft_autosave::load(dir);\n",
    "muat setelan")
sub(ui / "settings.rs",
    "        return;\n    }\n    for (name, json) in [(UI_FILE",
    "        return;\n    }\n    crate::app::artcraft_autosave::save(dir);\n    for (name, json) in [(UI_FILE",
    "simpan setelan")
PY
