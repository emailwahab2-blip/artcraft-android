//! ArtcraftAndroid: bilah tab dokumen ala Microsoft Word (gaya "Office Tab").
//!
//! Android hanya punya satu jendela, jadi semua dokumen terbuka ditampilkan bergantian di
//! jendela itu (mode satu-jendela seperti app web). Bilah ini, baris PALING ATAS (di atas title
//! bar), memuat satu tab per dokumen: ikon "W", nama, titik bila belum disimpan, dan tombol ×.
//! Ketuk tab = pindah dokumen; × (atau klik tengah) = tutup (bertanya bila belum disimpan);
//! + = dokumen baru. Tab aktif berwarna sama dengan title bar sehingga menyatu ke bawah; latar
//! bilah sedikit lebih gelap. Di ujung kanan ada tombol jendela ala Word: – (minimize = app ke
//! latar belakang, lewat flag egui `artcraft_move_task_to_back` yang dibaca shell Android) dan
//! × (tutup app: `WordApp::quit` menanyai tiap dokumen belum disimpan, lalu shell mengakhiri
//! Activity saat `quit_requested`). Maximize tak ada: di Android app selalu penuh.

use egui::{Align2, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use crate::theme::{Tokens, fit_text, regular, semibold};
use crate::{WordApp, icons};

const BAR_H: f32 = 38.0;
const TAB_H: f32 = 32.0;
const TAB_MIN: f32 = 130.0;
const TAB_MAX: f32 = 240.0;
const PLUS_W: f32 = 40.0;
/// Lebar tombol jendela (– dan ×), seperti tombol caption Word.
const CAP_W: f32 = 46.0;

enum Action {
    Switch(u64),
    Close(u64),
    New,
    Minimize,
    Quit,
}

/// Latar bilah tab: warna title bar digelapkan sedikit (tema terang) atau lebih banyak (gelap).
fn strip_color(c: egui::Color32) -> egui::Color32 {
    let light = u16::from(c.r()) + u16::from(c.g()) + u16::from(c.b()) > 3 * 128;
    let k = if light { 0.92 } else { 0.62 };
    let f = |v: u8| (f32::from(v) * k).round() as u8;
    egui::Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Draw the document tab strip; call right BEFORE the title bar (top row of the window).
pub fn show(app: &mut WordApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    // Tanpa dokumen terbuka (layar kosong) bilah tetap tampil: hanya +, –, dan ×.
    let docs = if app.has_document() { app.session.documents() } else { Vec::new() };
    let active = docs.iter().find(|d| d.active).map_or(0, |d| d.id);
    let last_key = egui::Id::unique("artcraft_doc_tabs_last_active");
    let last_active: Option<u64> = ui.ctx().data(|d| d.get_temp(last_key));
    let scroll_active = last_active != Some(active);
    ui.ctx().data_mut(|d| d.insert_temp(last_key, active));

    let mut action: Option<Action> = None;
    egui::Panel::top("artcraft_doc_tabs")
        .exact_size(BAR_H)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(strip_color(t.title_bar)).inner_margin(egui::Margin { left: 6, right: 0, top: 0, bottom: 0 }))
        .show(ui, |ui| {
            let full = ui.max_rect();
            // Tombol jendela di ujung kanan, setinggi bilah.
            let close_r = Rect::from_min_max(pos2(full.max.x - CAP_W, full.min.y), pos2(full.max.x, full.min.y + BAR_H));
            let min_r = close_r.translate(vec2(-CAP_W, 0.0));
            if caption_button(ui, min_r, "artcraft_cap_min", false, &t) {
                action = Some(Action::Minimize);
            }
            if caption_button(ui, close_r, "artcraft_cap_close", true, &t) {
                action = Some(Action::Quit);
            }
            let tabs_w = (full.width() - 2.0 * CAP_W - 6.0).max(PLUS_W);
            ui.set_max_width(tabs_w);
            let n = (docs.len() as f32).max(1.0);
            let tab_w = ((tabs_w - PLUS_W - 8.0) / n).clamp(TAB_MIN, TAB_MAX);
            egui::ScrollArea::horizontal()
                .id_salt("artcraft_doc_tabs_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(1.0, 0.0);
                        for (i, d) in docs.iter().enumerate() {
                            let (slot, resp) = ui.allocate_exact_size(vec2(tab_w, BAR_H), Sense::click());
                            let tab = Rect::from_min_max(pos2(slot.min.x, slot.max.y - TAB_H), slot.max);
                            let hovered = resp.hovered();
                            let p = ui.painter();
                            if d.active {
                                p.rect_filled(tab, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, t.title_bar);
                                // Garis aksen biru di atas tab aktif, seperti Word.
                                let top = Rect::from_min_max(pos2(tab.min.x + 6.0, tab.min.y), pos2(tab.max.x - 6.0, tab.min.y + 2.5));
                                p.rect_filled(top, 1.5, t.accent);
                            } else {
                                if hovered {
                                    p.rect_filled(tab.shrink2(vec2(1.0, 3.0)), 6.0, t.hover);
                                }
                                // Pemisah tipis antar tab tak aktif.
                                let next_active = docs.get(i + 1).is_some_and(|n| n.active);
                                if !hovered && !next_active && i + 1 < docs.len() {
                                    let x = tab.max.x;
                                    p.line_segment([pos2(x, tab.min.y + 8.0), pos2(x, tab.max.y - 8.0)], Stroke::new(1.0, t.border));
                                }
                            }
                            // Ikon dokumen Word: kotak biru berhuruf W.
                            let icon = Rect::from_center_size(pos2(tab.min.x + 18.0, tab.center().y), vec2(16.0, 16.0));
                            p.rect_filled(icon, 3.0, t.accent);
                            p.text(icon.center(), Align2::CENTER_CENTER, "W", semibold(10.5), t.on_accent);
                            // Tombol tutup.
                            let close = Rect::from_center_size(pos2(tab.max.x - 18.0, tab.center().y), vec2(24.0, 24.0));
                            let close_resp = ui.interact(close, resp.id.with("close"), Sense::click());
                            let p = ui.painter();
                            if close_resp.hovered() {
                                p.rect_filled(close, 4.0, t.pressed);
                            }
                            let close_color = if d.active || hovered { t.icon } else { t.text_dim };
                            icons::paint(p, close.shrink(6.0), "close", close_color, t.accent);
                            // Judul (+ titik bila belum disimpan).
                            let title = crate::documents::display_title(d);
                            let color = if d.active { t.text } else { t.text_dim };
                            let font = if d.active { semibold(12.5) } else { regular(12.5) };
                            let mut text_right = close.min.x - 4.0;
                            if d.dirty {
                                p.circle_filled(pos2(text_right - 4.0, tab.center().y), 3.0, t.accent);
                                text_right -= 12.0;
                            }
                            let left = icon.max.x + 8.0;
                            let shown = fit_text(p, &title, &font, 0.0, color, (text_right - left).max(0.0));
                            p.text(pos2(left, tab.center().y), Align2::LEFT_CENTER, shown, font, color);

                            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title.clone()));
                            if d.active && scroll_active {
                                resp.scroll_to_me(None);
                            }
                            if close_resp.clicked() || resp.middle_clicked() {
                                action = Some(Action::Close(d.id));
                            } else if resp.clicked() && !d.active {
                                action = Some(Action::Switch(d.id));
                            }
                        }
                        // Tombol + dokumen baru.
                        let (slot, resp) = ui.allocate_exact_size(vec2(PLUS_W, BAR_H), Sense::click());
                        let r = Rect::from_center_size(pos2(slot.center().x, slot.max.y - TAB_H / 2.0), vec2(28.0, 28.0));
                        if resp.hovered() {
                            ui.painter().rect_filled(r, 6.0, t.hover);
                        }
                        icons::paint(ui.painter(), r.shrink(6.0), "plus", t.icon, t.accent);
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "New document"));
                        if resp.clicked() {
                            action = Some(Action::New);
                        }
                    });
                });
        });

    match action {
        Some(Action::Switch(id)) => {
            let _ = app.run("view.switchWindows", json!({"id": id}));
        }
        Some(Action::Close(id)) => {
            if id != active {
                let _ = app.run("view.switchWindows", json!({"id": id}));
            }
            let _ = app.run("file.close", json!({}));
        }
        Some(Action::New) => {
            let _ = app.run("file.new", json!({}));
        }
        Some(Action::Minimize) => {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("artcraft_move_task_to_back"), true));
            ui.ctx().request_repaint();
        }
        Some(Action::Quit) => {
            // Menanyai tiap dokumen yang belum disimpan (Simpan / Jangan Simpan / Batal);
            // bila beres, `quit_requested` menyala dan shell Android mengakhiri app.
            let _ = app.quit();
            ui.ctx().request_repaint();
        }
        None => {}
    }
}

/// Tombol jendela ala Word (Windows): kotak setinggi bilah; × memerah saat disentuh/ditekan.
fn caption_button(ui: &mut Ui, rect: Rect, id: &str, close: bool, t: &Tokens) -> bool {
    let r = ui.interact(rect, egui::Id::new(id), Sense::click());
    let label = if close { "Tutup aplikasi" } else { "Minimize" };
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let down = r.is_pointer_button_down_on() && r.contains_pointer();
    let hot = down || r.hovered();
    let p = ui.painter();
    if hot {
        let fill = match (close, down) {
            (true, true) => t.close_pressed,
            (true, false) => t.close_hover,
            (false, true) => t.pressed,
            (false, false) => t.hover,
        };
        p.rect_filled(rect, 0.0, fill);
    }
    let c = pos2(p.round_to_pixel_center(rect.center().x), p.round_to_pixel_center(rect.center().y));
    let s = Stroke::new(1.2, if close && hot { t.on_close } else { t.text });
    const G: f32 = 5.5;
    if close {
        p.line_segment([c + vec2(-G, -G), c + vec2(G, G)], s);
        p.line_segment([c + vec2(-G, G), c + vec2(G, -G)], s);
    } else {
        p.line_segment([c + vec2(-G, 0.0), c + vec2(G, 0.0)], s);
    }
    r.clicked()
}
