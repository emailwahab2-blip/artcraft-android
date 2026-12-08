#!/usr/bin/env bash
# WordCraft Plus: ribbon ringkas ala Word untuk tablet (lib/wordcraft/ribbon_peek.rs).
# - tombol Ciutkan/Sematkan Ribbon di ujung bilah tab (ui.collapseRibbon, status tersimpan)
# - saat ringkas: ketuk tab -> ribbon sementara, tertutup sendiri sesudah dipakai
# Ditulis untuk WordCraft v0.20.1 (dikunci di lib/catalog.sh).
# Usage: wordcraft_ribbon_peek.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "wordcraft" ]] || exit 0
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cp "$HERE/wordcraft/ribbon_peek.rs" "$SRC/crates/ui-egui/src/ribbon_peek.rs"

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

src = Path(sys.argv[1]) / "crates/ui-egui/src"

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        print(f"  {tag}: sudah"); return
    if s.count(old) != 1:
        sys.exit(f"wordcraft_ribbon_peek: pola untuk {tag} tidak tunggal/tak ada di {path} ({s.count(old)})")
    path.write_text(s.replace(old, new, 1))
    print(f"  {tag}: OK")

sub(src / "lib.rs", "pub mod documents;\n", "pub mod documents;\npub mod ribbon_peek;\n", "modul ribbon_peek")
rb = src / "ribbon.rs"
sub(rb, "        .variant(Variant::PRIMARY),\n    ];\n",
    "        .variant(Variant::PRIMARY),\n        crate::ribbon_peek::end_item(app.ui.ribbon_collapsed),\n    ];\n",
    "tombol Ciutkan/Sematkan")
sub(rb, "    let mut collapsed = app.ui.ribbon_collapsed;\n",
    "    // ArtcraftAndroid: saat ringkas, ribbon sementara menampilkan baris grup (ribbon_peek).\n"
    "    let artcraft_peek = crate::ribbon_peek::before(ui.ctx(), app.ui.ribbon_collapsed, app.ui.backstage);\n"
    "    let artcraft_min = app.ui.ribbon_collapsed && !artcraft_peek;\n"
    "    let mut collapsed = artcraft_min;\n",
    "status ringkas/sementara")
sub(rb, "    if collapsed != app.ui.ribbon_collapsed {\n        let _ = app.run(\"ui.collapseRibbon\", json!({}));\n    }\n",
    "    if collapsed != artcraft_min {\n"
    "        // Ketuk dua kali nama tab: ciutkan / sematkan.\n"
    "        crate::ribbon_peek::close(ui.ctx());\n"
    "        let _ = app.run(\"ui.collapseRibbon\", json!({}));\n"
    "    } else {\n"
    "        let same_tab = out.picked.is_none() && out.shown.as_deref() == Some(app.ui.tab.as_str());\n"
    "        crate::ribbon_peek::after(ui.ctx(), app.ui.ribbon_collapsed, artcraft_peek, ui.min_rect(), &out, same_tab);\n"
    "    }\n",
    "buka/tutup ribbon sementara")
PY
echo "wordcraft_ribbon_peek: ribbon ringkas ala Word dipasang"
