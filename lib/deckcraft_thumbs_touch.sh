#!/usr/bin/env bash
# DeckCraft: swap the touch gestures of the slide thumbnail pane (left side, Normal view).
#
# Upstream on Android: a one-finger drag on a thumbnail reorders slides, and the two-finger
# pan (synthesised as MouseWheel by the vendored winit backend) scrolls the pane.
# Wanted: one finger scrolls the pane (navigation), two fingers reorder slides.
#
#  * One finger: while a touch is down (`any_touches`), a drag on a row scrolls the pane
#    (`scroll_with_delta`) instead of starting a slide drag. A mouse still drags to reorder.
#  * Two fingers: the backend cancels the first finger's touch when the second lands (an
#    egui `Touch { phase: Cancel }` at the first finger's position); a thumbnail under that
#    position starts a slide drag. While it lasts, the wheel the pan produces is swallowed
#    (the pane does not scroll), the pointer (the backend moves it to the fingers' midpoint)
#    picks the gap, and the pane auto-scrolls near its edges. The first finger to lift
#    (an egui `Touch { phase: End }`) drops the slides; a press, or a drag that never moved,
#    cancels it.
#
# Every edit is guarded and idempotent; it no-ops on a source that no longer matches.
#
# Usage: deckcraft_thumbs_touch.sh <source-dir> <app> <title>
set -euo pipefail

SRC="${1:?source dir}"
APP="${2:?app}"
TITLE="${3:?title}"

[[ "$APP" == "deckcraft" ]] || exit 0

python3 - "$SRC" "$TITLE" <<'PY'
from pathlib import Path
import sys

src, title = Path(sys.argv[1]), sys.argv[2]
rel = "crates/ui-egui/src/panels/thumbs.rs"
path = src / rel
try:
    text = path.read_text()
except OSError:
    print(f"  {title}: {rel} not found, thumbnail touch swap skipped")
    sys.exit(0)

MARK = "two_finger_reorder"
if MARK in text:
    sys.exit(0)

edits = [
    (
        "state before the loop",
        "    let section_starts = section_starts(&doc);\n    let mut need_more = false;\n",
        "    let section_starts = section_starts(&doc);\n    let mut need_more = false;\n"
        "    // Touch (Android): one finger scrolls the pane, two fingers reorder slides.\n"
        "    let two_key = egui::Id::new(\"deckcraft_two_finger_reorder\");\n"
        "    let (mut two_active, mut two_moved) = ui.data(|d| d.get_temp::<(bool, bool)>(two_key)).unwrap_or((false, false));\n"
        "    let touch_now = ui.input(|i| i.any_touches());\n"
        "    let (two_start, two_end, two_abort) = ui.input(|i| {\n"
        "        let mut start = None;\n"
        "        let mut end = false;\n"
        "        for e in &i.events {\n"
        "            if let egui::Event::Touch { phase, pos, .. } = e {\n"
        "                match phase {\n"
        "                    egui::TouchPhase::Cancel => start = Some(*pos),\n"
        "                    egui::TouchPhase::End => end = true,\n"
        "                    _ => {}\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "        (start, end, i.pointer.primary_pressed())\n"
        "    });\n"
        "    let two_start = if two_active { None } else { two_start };\n",
    ),
    (
        "row drag",
        "        if resp.drag_started() {\n            start_slide_drag(app, i);\n        }\n",
        "        if touch_now {\n"
        "            // One finger: scroll the pane, as a list does on a phone.\n"
        "            if resp.dragged() {\n"
        "                ui.scroll_with_delta(resp.drag_delta());\n"
        "            }\n"
        "        } else if resp.drag_started() {\n"
        "            start_slide_drag(app, i);\n"
        "        }\n"
        "        if let Some(cp) = two_start\n"
        "            && !two_active\n"
        "            && row.contains(cp)\n"
        "        {\n"
        "            // Two fingers landed on this thumbnail: start reordering.\n"
        "            start_slide_drag(app, i);\n"
        "            two_active = app.thumb_drag.is_some();\n"
        "            two_moved = false;\n"
        "        }\n",
    ),
    (
        "two-finger drag + drop",
        "    // Drag reorder: insertion line.\n    if slide_drag_live(app, drag_button(ui)) {\n",
        "    // Drag reorder: insertion line.\n"
        "    if two_active {\n"
        "        // The pan's wheel is the drag itself: the pane must not scroll with it.\n"
        "        let wheel = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::MouseWheel { .. })));\n"
        "        ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);\n"
        "        two_moved |= wheel;\n"
        "        if app.thumb_drag.is_none() || two_abort {\n"
        "            app.thumb_drag = None;\n"
        "            two_active = false;\n"
        "        } else {\n"
        "            if let Some(pp) = ui.input(|i| i.pointer.hover_pos()) {\n"
        "                let mut to = doc.slides.len();\n"
        "                for (i, r) in &rects {\n"
        "                    if pp.y < r.center().y {\n"
        "                        to = *i;\n"
        "                        break;\n"
        "                    }\n"
        "                }\n"
        "                if let Some(d) = app.thumb_drag.as_mut() {\n"
        "                    d.slot = to;\n"
        "                }\n"
        "                let y = rects.iter().find(|(i, _)| *i == to).map(|(_, r)| r.min.y + 2.0).or_else(|| rects.last().map(|(_, r)| r.max.y)).unwrap_or(0.0);\n"
        "                ui.painter().line_segment([pos2(26.0, y), pos2(width, y)], Stroke::new(2.0, t.accent));\n"
        "                // Near an edge of the pane: keep scrolling so a far gap can be reached.\n"
        "                let clip = ui.clip_rect();\n"
        "                if pp.y < clip.min.y + 40.0 {\n"
        "                    ui.scroll_with_delta(vec2(0.0, 12.0));\n"
        "                } else if pp.y > clip.max.y - 40.0 {\n"
        "                    ui.scroll_with_delta(vec2(0.0, -12.0));\n"
        "                }\n"
        "            }\n"
        "            if two_end {\n"
        "                if two_moved {\n"
        "                    drop_slide_drag(app);\n"
        "                } else {\n"
        "                    app.thumb_drag = None;\n"
        "                }\n"
        "                two_active = false;\n"
        "            }\n"
        "        }\n"
        "        ui.ctx().request_repaint();\n"
        "    } else if slide_drag_live(app, drag_button(ui)) {\n",
    ),
    (
        "state after the loop",
        "    // Click on empty space below: new slide prompt.\n",
        "    ui.data_mut(|d| d.insert_temp(two_key, (two_active, two_moved)));\n"
        "    // Click on empty space below: new slide prompt.\n",
    ),
]

for name, old, new in edits:
    if text.count(old) != 1:
        print(f"  {title}: thumbnail touch swap NOT applied ({name} no longer matches)")
        sys.exit(0)
for name, old, new in edits:
    text = text.replace(old, new, 1)
path.write_text(text)
print(f"  {title}: thumbnail pane — one finger scrolls, two fingers reorder ({rel})")
PY
