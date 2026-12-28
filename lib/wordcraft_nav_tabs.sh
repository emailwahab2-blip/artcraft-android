#!/usr/bin/env bash
# WordCraft Plus: tab panel Navigasi (Headings/Pages/Results) bisa diketuk.
# v0.20.1 hanya membaca `out.picked` (pilihan dari menu overflow), sedangkan ketukan tab datang
# sebagai peristiwa Selection. Sama dengan perbaikan upstream di main; hapus bila versi dinaikkan.
# Usage: wordcraft_nav_tabs.sh <source-dir> <app>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "wordcraft" ]] || exit 0

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1]) / "crates/ui-egui/src/panes/nav.rs"
s = path.read_text()
old = "    if let Some((key, _)) = out.picked.and_then(|k| TABS.get(k)) {\n"
new = """    // Ketukan/keyboard datang sebagai peristiwa Selection; `out.picked` hanya pilihan menu overflow.
    let clicked = out.response.events.iter().rev().find_map(|event| match event {
        CollectionEvent::Selection { change: SelectionChange::Set(keys), .. } => keys.last().copied(),
        _ => None,
    });
    if let Some((key, _)) = out.picked.or(clicked).and_then(|k| TABS.get(k)) {
"""
if "out.picked.or(clicked)" in s:
    print("  tab navigasi: sudah")
elif s.count(old) == 1:
    path.write_text(s.replace(old, new, 1))
    print("  tab navigasi: OK")
else:
    sys.exit(f"wordcraft_nav_tabs: pola tidak tunggal/tak ada di {path} ({s.count(old)})")
PY
