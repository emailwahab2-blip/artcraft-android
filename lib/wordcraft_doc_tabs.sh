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
# AppShell (title bar, ribbon, dokumen, status bar) ditampilkan di sisa ruangnya (show_at).
sub(src / "app/frame.rs",
    "    pub(super) fn paint_window(&mut self, ui: &mut egui::Ui) -> ShellRegions {\n",
    "    pub(super) fn paint_window(&mut self, ui: &mut egui::Ui) -> ShellRegions {\n"
    "        let artcraft_room = crate::doc_tabs::show(self, ui);\n",
    "gambar bilah tab")
sub(src / "app/frame.rs",
    "        let out = shell.show(ui, self);\n",
    "        let out = shell.show_at(ui, artcraft_room, self);\n",
    "jendela di bawah bilah tab")
PY
echo "wordcraft_doc_tabs: bilah tab dokumen dipasang"
