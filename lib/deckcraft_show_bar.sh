#!/usr/bin/env bash
# DeckCraft: longgarkan tombol bilah kontrol slide show (kiri bawah, layar penuh)
# supaya tidak salah ketuk di layar sentuh. Jarak antar tombol, lebar & tinggi bilah dinaikkan.
# Mendukung dua bentuk kode upstream:
#   - rilis stabil (v0.20.x): show/ui.rs + show/zoom.rs (egui polos)
#   - main: show/bars.rs (craft Bar)
# Usage: deckcraft_show_bar.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
[[ "$APP" == "deckcraft" ]] || exit 0

python3 - "$SRC" <<'PY'
import sys
from pathlib import Path

src = Path(sys.argv[1]) / "crates/ui-egui/src/show"
GAP = 16.0      # jarak antar tombol (asal: 8 / Gap::Tight 2–3; 24 terlalu longgar)
WIDTH = 870.0   # lebar maksimum bilah (asal: 520; +tombol Hapus)
HEIGHT = 44.0   # tinggi bilah (asal: 34)
done = []

def sub(path, old, new, tag):
    s = path.read_text()
    if new in s:
        done.append(tag + " (sudah)")
        return
    if old not in s:
        return
    path.write_text(s.replace(old, new, 1))
    done.append(tag)

ui = src / "ui.rs"
zoom = src / "zoom.rs"
bars = src / "bars.rs"

if ui.exists() and zoom.exists():
    sub(ui,
        "let b = |ui: &mut Ui, s: &str| ui.add(egui::Button::new(egui::RichText::new(s).color(Color32::WHITE).size(15.0)).frame(false));",
        "child.spacing_mut().item_spacing.x = %.1f;\n"
        "        let b = |ui: &mut Ui, s: &str| ui.add(egui::Button::new(egui::RichText::new(s).color(Color32::WHITE).size(16.0)).frame(false).min_size(vec2(36.0, %.1f)));" % (GAP, HEIGHT - 8.0),
        "ui.rs spacing")
    # Tombol "Hapus" (hapus semua coretan pena di slide ini, = tombol E) tepat sesudah tombol pena.
    sub(ui,
        """        if b(&mut child, if show.pen { "✏ on" } else { "✏" }).clicked() {
            show.set_pen(!show.pen);
        }
""",
        """        if b(&mut child, if show.pen { "✏ on" } else { "✏" }).clicked() {
            show.set_pen(!show.pen);
        }
        if b(&mut child, "Hapus").clicked() {
            show.strokes.clear();
        }
""",
        "ui.rs tombol Hapus")
    # Tombol ☰ transparan di kiri bawah saat bilah tersembunyi: jari tak bisa "menyorot" seperti
    # stylus, jadi ketukan/tekanan di area bilah membangunkan bilah (dan menjaganya tetap tampil
    # selama dipakai). Ketukan di area itu memang tak memajukan slide (reading_bar_hit).
    sub(ui,
        """    let Fr { ctx, doc, now, full, .. } = *f;
    // Reading view bar / on-screen controls.
""",
        """    let Fr { ctx, doc, now, full, .. } = *f;
    // ArtcraftAndroid: tombol ☰ transparan pembangun bilah kontrol (layar sentuh).
    if !show.reading && !show.grid {
        let area = tool_bar_rect(full);
        let touched = ctx.input(|i| (i.pointer.any_pressed() || i.pointer.any_down()) && i.pointer.interact_pos().is_some_and(|p| area.expand(8.0).contains(p)));
        if touched {
            show.last_move = now;
        }
        if !show.pointer_awake(now) && !show.zoom_arm {
            let r = Rect::from_min_size(area.min, vec2(area.height(), area.height()));
            painter.rect_filled(r, CornerRadius::same(10), Color32::from_black_alpha(45));
            let line = egui::Stroke::new(2.5, Color32::from_white_alpha(150));
            let c = r.center();
            for dy in [-7.0, 0.0, 7.0] {
                painter.line_segment([pos2(c.x - 9.0, c.y + dy), pos2(c.x + 9.0, c.y + dy)], line);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
    // Reading view bar / on-screen controls.
""",
        "ui.rs tombol ☰")
    sub(zoom, "const TOOL_BAR_W: f32 = 520.0;", "const TOOL_BAR_W: f32 = %.1f;" % WIDTH, "zoom.rs width")
    sub(zoom,
        "Rect::from_min_size(pos2(full.min.x + 16.0, full.max.y - 50.0), vec2(w, 34.0))",
        "Rect::from_min_size(pos2(full.min.x + 16.0, full.max.y - %.1f), vec2(w, %.1f))" % (HEIGHT + 16.0, HEIGHT),
        "zoom.rs height")

if bars.exists():
    sub(bars,
        "vec2((room.width() - 32.0).clamp(32.0, 520.0), STRIP_HEIGHT)",
        "vec2((room.width() - 32.0).clamp(32.0, %.1f), STRIP_HEIGHT)" % WIDTH,
        "bars.rs width")
    sub(bars,
        'Bar::new(Word::plain("Slide show controls"), BarKind::Tool).over_picture()',
        'Bar::new(Word::plain("Slide show controls"), BarKind::Tool).gap(craft::ui::contract::Gap::Section).over_picture()',
        "bars.rs gap")

if not done:
    sys.exit("deckcraft_show_bar: pola kode bilah slide show tidak ditemukan — upstream berubah, perbarui skrip ini")
print("deckcraft_show_bar: " + ", ".join(done))
PY
