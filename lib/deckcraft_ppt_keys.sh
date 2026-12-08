#!/usr/bin/env bash
# DeckCraft: pintasan papan ketik ala PowerPoint Windows.
#  - Ctrl+M slide baru, Ctrl+G kelompokkan, Ctrl+Shift+G pisahkan (upstream gaya Mac:
#    Ctrl+Shift+N / Ctrl+Alt+G / Ctrl+Alt+Shift+G) — string pintasan registry diganti
#    sehingga tooltip ribbon ikut berubah.
#  - Ctrl+D tanpa objek terpilih = gandakan slide; Ctrl+Enter = placeholder berikutnya / slide
#    baru (bukan lagi mulai tayangan — itu Shift+F5); F12/Shift+F12/Ctrl+F12/Ctrl+F2;
#    Ctrl+Shift+F dialog Font; Alt+Shift+←/→ tingkat paragraf.
# Kode: lib/deckcraft/artcraft_ppt_keys.rs → crates/ui-egui/src/app/artcraft_ppt_keys.rs
# Usage: deckcraft_ppt_keys.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "deckcraft" ]] || exit 0
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cp "$HERE/deckcraft/artcraft_ppt_keys.rs" "$SRC/crates/ui-egui/src/app/artcraft_ppt_keys.rs"

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1]) / "crates"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  ppt_keys: {tag} (sudah)")
        return
    if old not in s:
        sys.exit(f"deckcraft_ppt_keys: pola '{tag}' tak ditemukan di {path}")
    path.write_text(s.replace(old, new, 1))
    print(f"  ppt_keys: {tag}")

ui = root / "ui-egui/src"
sub(ui / "app.rs", "mod clipboard;\n", "pub(crate) mod artcraft_ppt_keys;\nmod clipboard;\n", "modul")
sub(ui / "menus.rs",
    "    let id = match (key, m.cmd, m.shift, m.alt) {\n        (F5, _, false, _) => {",
    "    if crate::app::artcraft_ppt_keys::shortcut(app, key, m) {\n        return true;\n    }\n"
    "    let id = match (key, m.cmd, m.shift, m.alt) {\n        (F5, _, false, _) => {",
    "kait ui_shortcut")
sub(ui / "menus.rs", "(F5, _, true, _) | (Enter, true, false, false) => {", "(F5, _, true, _) => {", "Ctrl+Enter bukan tayangan")

eng = root / "engine/src/cmd"
sub(eng / "slide.rs", 'Some("Cmd+Shift+N"),', 'Some("Cmd+M"),', "Ctrl+M slide baru")
sub(eng / "arrange.rs", 'Some("Cmd+Alt+G")', 'Some("Cmd+G")', "Ctrl+G kelompok")
sub(eng / "arrange.rs", 'Some("Cmd+Alt+Shift+G")', 'Some("Cmd+Shift+G")', "Ctrl+Shift+G pisah")
sub(eng / "review.rs", 'Some("Cmd+Enter")', 'Some("Shift+F5")', "tayang dari slide ini = Shift+F5")
PY
