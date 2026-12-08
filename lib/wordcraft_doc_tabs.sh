#!/usr/bin/env bash
# WordCraft: bilah tab dokumen ala Microsoft Word (multi-dokumen dalam satu jendela).
# - windows.rs: di Android matikan mode "jendela native per dokumen" (Android cuma satu
#   jendela) -> mode satu-jendela seperti app web: dokumen bergantian di jendela yang sama.
# - doc_tabs.rs (lib/wordcraft/) disalin ke crates/ui-egui/src, didaftarkan di lib.rs, dan
#   dipanggil di awal paint_window (app/frame.rs): pita paling atas, AppShell di bawahnya.
# Ditulis untuk WordCraft v0.20.1 (dikunci di lib/catalog.sh).
# Usage: wordcraft_doc_tabs.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "wordcraft" ]] || exit 0
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cp "$HERE/wordcraft/doc_tabs.rs" "$SRC/crates/ui-egui/src/doc_tabs.rs"

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

src = Path(sys.argv[1]) / "crates/ui-egui/src"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  {tag}: sudah"); return
    if old not in s:
        sys.exit(f"wordcraft_doc_tabs: pola tak ditemukan untuk {tag} di {path}")
    path.write_text(s.replace(old, new, 1))
    print(f"  {tag}: OK")

sub(src / "windows.rs",
    'native: cfg!(not(target_arch = "wasm32")),',
    'native: cfg!(not(any(target_arch = "wasm32", target_os = "android"))),',
    "mode satu-jendela di Android")
sub(src / "lib.rs", "pub mod documents;\n", "pub mod documents;\npub mod doc_tabs;\n", "modul doc_tabs")
# v0.20: jendela ditata craft AppShell. Bilah tab digambar dulu di pita teratas, lalu
# AppShell (title bar, ribbon, dokumen, status bar) ditampilkan di ui anak seluas sisa ruangnya.
sub(src / "app/frame.rs",
    "    pub(super) fn paint_window(&mut self, ui: &mut egui::Ui) -> ShellRegions {\n",
    "    pub(super) fn paint_window(&mut self, ui: &mut egui::Ui) -> ShellRegions {\n"
    "        let artcraft_room = crate::doc_tabs::show(self, ui);\n",
    "gambar bilah tab")
sub(src / "app/frame.rs",
    "        let out = shell.show(ui, self);\n",
    # Bingkai jendela craft (Mount::Window) selalu memakai max_rect() ui induk dan mengabaikan
    # rect show_at -> menimpa bilah tab. Jadi shell ditampilkan di ui anak seluas sisa ruang.
    "        let out = ui\n"
    "            .scope_builder(egui::UiBuilder::new().max_rect(artcraft_room), |ui| {\n"
    "                ui.set_clip_rect(artcraft_room.intersect(ui.clip_rect()));\n"
    "                shell.show(ui, self)\n"
    "            })\n"
    "            .inner;\n",
    "jendela di bawah bilah tab (ui anak)")
PY
echo "wordcraft_doc_tabs: bilah tab dokumen dipasang"
