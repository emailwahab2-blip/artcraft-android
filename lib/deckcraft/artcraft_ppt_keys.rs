//! Pintasan papan ketik ala PowerPoint (Windows) yang belum ada / berbeda di DeckCraft upstream
//! (yang memakai gaya Mac). Dipanggil paling awal dari `menus::ui_shortcut`.
//! Disalin oleh lib/deckcraft_ppt_keys.sh → crates/ui-egui/src/app/artcraft_ppt_keys.rs

use deckcraft_engine::{Mods, Target};
use deckcraft_model::{PhType, Shape, ShapeId};
use egui::Key;
use serde_json::{Value, json};

use crate::SlideApp;

/// True bila tombol sudah ditangani.
pub(crate) fn shortcut(app: &mut SlideApp, key: Key, m: Mods) -> bool {
    if app.session.active().is_none() {
        return false;
    }
    match (key, m.cmd, m.shift, m.alt) {
        // Ctrl+M: slide baru (upstream: Ctrl+Shift+N).
        (Key::M, true, false, false) => {
            run(app, "slide.new", json!({}));
            true
        }
        // Ctrl+D tanpa objek terpilih / di panel slide: gandakan slide (dengan objek terpilih
        // tetap `edit.duplicate` bawaan).
        (Key::D, true, false, false) if duplicates_slide(app) => {
            run(app, "slide.duplicate", json!({}));
            true
        }
        // Ctrl+Enter: ke placeholder berikutnya; sesudah yang terakhir → slide baru.
        (Key::Enter, true, false, false) => {
            next_placeholder(app);
            true
        }
        // F12 Simpan Sebagai, Shift+F12 Simpan, Ctrl+F12 Buka, Ctrl+F2 Cetak.
        (Key::F12, false, false, false) => {
            run(app, "app.saveAsDialog", json!({}));
            true
        }
        (Key::F12, false, true, false) => {
            app.save();
            true
        }
        (Key::F12, true, false, false) => {
            run(app, "app.openDialog", json!({}));
            true
        }
        (Key::F2, true, false, false) => {
            app.open_backstage(crate::backstage::Page::Print);
            true
        }
        // Ctrl+Shift+F: dialog Font (sama dengan Ctrl+T).
        (Key::F, true, true, false) => {
            run(app, "format.fontDialog", json!({}));
            true
        }
        // Alt+Shift+← / →: naikkan / turunkan tingkat paragraf.
        (Key::ArrowLeft, false, true, true) if has_target(app) => {
            run(app, "format.outdent", json!({}));
            true
        }
        (Key::ArrowRight, false, true, true) if has_target(app) => {
            run(app, "format.indent", json!({}));
            true
        }
        _ => false,
    }
}

fn run(app: &mut SlideApp, id: &str, p: Value) -> bool {
    match app.run(id, p) {
        Ok(_) => true,
        Err(e) => {
            app.set_status(e);
            false
        }
    }
}

fn has_target(app: &SlideApp) -> bool {
    app.session.active().is_some_and(|d| d.selection.text.is_some() || !d.selection.shapes.is_empty())
}

fn duplicates_slide(app: &SlideApp) -> bool {
    app.slides_list_focused()
        || app.session.active().is_some_and(|d| {
            d.selection.target == Target::Slides && d.selection.shapes.is_empty() && d.selection.text.is_none()
        })
}

fn is_text_ph(s: &Shape) -> bool {
    !s.hidden && matches!(s.ph_type(), Some(PhType::Title | PhType::CtrTitle | PhType::SubTitle | PhType::Body | PhType::Obj))
}

fn first_ph(app: &SlideApp) -> Option<ShapeId> {
    app.session.active().and_then(|d| d.shapes().iter().find(|s| is_text_ph(s)).map(|s| s.id))
}

fn next_placeholder(app: &mut SlideApp) {
    let next = {
        let Some(d) = app.session.active() else { return };
        if d.selection.target != Target::Slides || d.selection.text.as_ref().is_some_and(|t| t.notes || t.cell.is_some()) {
            return;
        }
        let cur = d.selection.text.as_ref().map(|t| t.shape).or_else(|| d.selection.shapes.first().copied());
        let order: Vec<ShapeId> = d.shapes().iter().filter(|s| is_text_ph(s)).map(|s| s.id).collect();
        match cur.and_then(|c| order.iter().position(|x| *x == c)) {
            Some(i) => order.get(i + 1).copied(),
            None => order.first().copied(),
        }
    };
    match next {
        Some(id) => {
            run(app, "text.edit", json!({"id": id.0}));
        }
        None => {
            if run(app, "slide.new", json!({}))
                && let Some(id) = first_ph(app)
            {
                run(app, "text.edit", json!({"id": id.0}));
            }
        }
    }
}
