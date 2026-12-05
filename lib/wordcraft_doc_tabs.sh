#!/usr/bin/env bash
# WordCraft: bilah tab dokumen ala Microsoft Word (multi-dokumen dalam satu jendela).
# - windows.rs: di Android matikan mode "jendela native per dokumen" (Android cuma satu
#   jendela) -> mode satu-jendela seperti app web: dokumen bergantian di jendela yang sama.
# - doc_tabs.rs (lib/wordcraft/) disalin ke crates/ui-egui/src, didaftarkan di lib.rs,
#   dan dipanggil di app/frame.rs SEBELUM title bar (baris paling atas, + tombol – dan ×).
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
old = ("                chrome::title_bar(self, ui);\n"
       "                if moved(self) {\n"
       "                    return;\n"
       "                }\n"
       "                ribbon::show(self, ui);\n")
new = ("                crate::doc_tabs::show(self, ui);\n"
       "                if moved(self) {\n"
       "                    return;\n"
       "                }\n"
       "                chrome::title_bar(self, ui);\n"
       "                if moved(self) {\n"
       "                    return;\n"
       "                }\n"
       "                ribbon::show(self, ui);\n")
sub(src / "app/frame.rs", old, new, "panggil bilah tab")
# Layar tanpa dokumen: bilah tab tetap ada (tombol +, minimize, tutup app).
sub(src / "app/frame.rs",
    "            chrome::title_bar(self, ui);\n            ribbon::show(self, ui);\n            chrome::status_bar(self, ui);\n",
    "            crate::doc_tabs::show(self, ui);\n            chrome::title_bar(self, ui);\n            ribbon::show(self, ui);\n            chrome::status_bar(self, ui);\n",
    "bilah tab di layar kosong")
PY
echo "wordcraft_doc_tabs: bilah tab dokumen dipasang"
