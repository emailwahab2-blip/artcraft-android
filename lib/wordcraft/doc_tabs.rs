//! ArtcraftAndroid: bilah tab dokumen ala Microsoft Word (gaya "Office Tab"), untuk WordCraft v0.20.
//!
//! Android hanya punya satu jendela, jadi semua dokumen terbuka ditampilkan bergantian di
//! jendela itu (mode satu-jendela seperti app web). Bilah ini, pita PALING ATAS (di atas title
//! bar), memuat satu tab per dokumen: ikon "W", nama, titik bila belum disimpan, dan tombol ×.
//! Ketuk tab = pindah dokumen; × (atau klik tengah) = tutup (bertanya bila belum disimpan);
//! + = dokumen baru. Di ujung kanan ada tombol jendela ala Word: – (minimize = app ke latar
//! belakang, lewat flag egui `artcraft_move_task_to_back` yang dibaca shell Android) dan
//! × (tutup app: `WordApp::quit` menanyai tiap dokumen belum disimpan, lalu shell mengakhiri
//! Activity saat `quit_requested`). Maximize tak ada: di Android app selalu penuh.
//!
//! v0.20 menata jendela lewat `craft::ui::shell::AppShell`; `show` menggambar pita ini di atas
//! dan mengembalikan sisa ruang, tempat `paint_window` memanggil `AppShell::show_at`.
//! Warna diambil dari token tema craft (terang/gelap ikut tema app).

use craft::ui::runtime::env::Env;
use craft::ui::style::rgba_color;
use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use serde_json::json;

use crate::WordApp;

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

#[derive(Clone, Copy)]
struct Palette {
    strip: Color32,
    tab: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    on_accent: Color32,
    hover: Color32,
    pressed: Color32,
    border: Color32,
    close_hover: Color32,
    close_pressed: Color32,
    on_close: Color32,
}

/// Latar bilah tab: warna title bar digelapkan sedikit (tema terang) atau lebih banyak (gelap).
fn darker(c: Color32) -> Color32 {
    let light = u16::from(c.r()) + u16::from(c.g()) + u16::from(c.b()) > 3 * 128;
    let k = if light { 0.92 } else { 0.62 };
    let f = |v: u8| (f32::from(v) * k).round() as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn palette(ui: &Ui) -> Palette {
    let env = Env::of(ui);
    let c = &env.tokens.color;
    let tab = rgba_color(c.surface.chrome);
    Palette {
        strip: darker(tab),
        tab,
        text: rgba_color(c.text.normal),
        dim: rgba_color(c.text.muted),
        accent: rgba_color(c.accent.solid),
        on_accent: rgba_color(c.text.on_accent),
        hover: rgba_color(c.state.hover),
        pressed: rgba_color(c.state.pressed),
        border: rgba_color(c.line.divider),
        close_hover: rgba_color(c.caption.close_hover),
        close_pressed: rgba_color(c.caption.close_pressed),
        on_close: rgba_color(c.caption.close_text),
    }
}

/// Satu baris teks dipangkas dengan "…" agar muat `width`.
fn one_line(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::text::TextFormat::simple(font, color));
    job.wrap = egui::text::TextWrapping { max_width: width.max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}

fn paint_x(p: &egui::Painter, c: egui::Pos2, g: f32, s: Stroke) {
    p.line_segment([c + vec2(-g, -g), c + vec2(g, g)], s);
    p.line_segment([c + vec2(-g, g), c + vec2(g, -g)], s);
}

/// Gambar bilah tab di pita teratas `ui`; kembalikan ruang di bawahnya untuk jendela WordCraft.
pub fn show(app: &mut WordApp, ui: &mut Ui) -> Rect {
    let full = ui.max_rect();
    let strip = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    let rest = Rect::from_min_max(pos2(full.min.x, full.min.y + BAR_H), full.max);
    let pal = palette(ui);

    // Tanpa dokumen terbuka (layar kosong) bilah tetap tampil: hanya +, –, dan ×.
    let docs = if app.has_document() { app.session.documents() } else { Vec::new() };
    let active = docs.iter().find(|d| d.active).map_or(0, |d| d.id);
    let last_key = egui::Id::new("artcraft_doc_tabs_last_active");
    let last_active: Option<u64> = ui.ctx().data(|d| d.get_temp(last_key));
    let scroll_active = last_active != Some(active);
    ui.ctx().data_mut(|d| d.insert_temp(last_key, active));

    let mut action: Option<Action> = None;
    ui.painter().rect_filled(strip, 0.0, pal.strip);

    // Tombol jendela di ujung kanan, setinggi bilah.
    let close_r = Rect::from_min_max(pos2(strip.max.x - CAP_W, strip.min.y), strip.max);
    let min_r = close_r.translate(vec2(-CAP_W, 0.0));
    if caption_button(ui, min_r, "artcraft_cap_min", false, &pal) {
        action = Some(Action::Minimize);
    }
    if caption_button(ui, close_r, "artcraft_cap_close", true, &pal) {
        action = Some(Action::Quit);
    }

    let tabs_rect = Rect::from_min_max(pos2(strip.min.x + 6.0, strip.min.y), pos2(min_r.min.x - 6.0, strip.max.y));
    let n = (docs.len() as f32).max(1.0);
    let tab_w = ((tabs_rect.width() - PLUS_W - 8.0) / n).clamp(TAB_MIN, TAB_MAX);
    let font = FontId::proportional(12.5);

    ui.scope_builder(UiBuilder::new().max_rect(tabs_rect).id_salt("artcraft_doc_tabs"), |ui| {
        ui.set_clip_rect(tabs_rect.intersect(ui.clip_rect()));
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
                        let p = ui.painter().clone();
                        if d.active {
                            p.rect_filled(tab, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, pal.tab);
                            // Garis aksen di atas tab aktif, seperti Word.
                            let top = Rect::from_min_max(pos2(tab.min.x + 6.0, tab.min.y), pos2(tab.max.x - 6.0, tab.min.y + 2.5));
                            p.rect_filled(top, 1.5, pal.accent);
                        } else {
                            if hovered {
                                p.rect_filled(tab.shrink2(vec2(1.0, 3.0)), 6.0, pal.hover);
                            }
                            // Pemisah tipis antar tab tak aktif.
                            let next_active = docs.get(i + 1).is_some_and(|n| n.active);
                            if !hovered && !next_active && i + 1 < docs.len() {
                                let x = tab.max.x;
                                p.line_segment([pos2(x, tab.min.y + 8.0), pos2(x, tab.max.y - 8.0)], Stroke::new(1.0, pal.border));
                            }
                        }
                        // Ikon dokumen Word: kotak berwarna aksen berhuruf W.
                        let icon = Rect::from_center_size(pos2(tab.min.x + 18.0, tab.center().y), vec2(16.0, 16.0));
                        p.rect_filled(icon, 3.0, pal.accent);
                        p.text(icon.center(), Align2::CENTER_CENTER, "W", FontId::proportional(10.5), pal.on_accent);
                        // Tombol tutup.
                        let close = Rect::from_center_size(pos2(tab.max.x - 18.0, tab.center().y), vec2(24.0, 24.0));
                        let close_resp = ui.interact(close, resp.id.with("close"), Sense::click());
                        if close_resp.hovered() {
                            p.rect_filled(close, 4.0, pal.pressed);
                        }
                        let close_color = if d.active || hovered { pal.text } else { pal.dim };
                        paint_x(&p, close.center(), 4.5, Stroke::new(1.3, close_color));
                        // Judul (+ titik bila belum disimpan).
                        let title = crate::documents::display_title(d);
                        let color = if d.active { pal.text } else { pal.dim };
                        let mut text_right = close.min.x - 4.0;
                        if d.dirty {
                            p.circle_filled(pos2(text_right - 4.0, tab.center().y), 3.0, pal.accent);
                            text_right -= 12.0;
                        }
                        let left = icon.max.x + 8.0;
                        let galley = one_line(ui, &title, font.clone(), color, text_right - left);
                        let y = tab.center().y - galley.size().y / 2.0;
                        p.galley(pos2(left, y), galley, color);
                        // Label untuk TalkBack & server MCP (ui_elements): nama tab dan tombol tutupnya.
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title.as_str()));
                        let close_label = format!("Tutup {title}");
                        close_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, close_label.as_str()));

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
                        ui.painter().rect_filled(r, 6.0, pal.hover);
                    }
                    let s = Stroke::new(1.4, pal.text);
                    let c = r.center();
                    ui.painter().line_segment([c + vec2(-6.0, 0.0), c + vec2(6.0, 0.0)], s);
                    ui.painter().line_segment([c + vec2(0.0, -6.0), c + vec2(0.0, 6.0)], s);
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Dokumen baru"));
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
    rest
}

/// Tombol jendela ala Word (Windows): kotak setinggi bilah; × memerah saat disentuh/ditekan.
fn caption_button(ui: &mut Ui, rect: Rect, id: &str, close: bool, pal: &Palette) -> bool {
    let r = ui.interact(rect, egui::Id::new(id), Sense::click());
    let label = if close { "Tutup aplikasi" } else { "Minimize" };
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let down = r.is_pointer_button_down_on() && r.contains_pointer();
    let hot = down || r.hovered();
    let p = ui.painter();
    if hot {
        let fill = match (close, down) {
            (true, true) => pal.close_pressed,
            (true, false) => pal.close_hover,
            (false, true) => pal.pressed,
            (false, false) => pal.hover,
        };
        p.rect_filled(rect, 0.0, fill);
    }
    let c = rect.center();
    let s = Stroke::new(1.2, if close && hot { pal.on_close } else { pal.text });
    if close {
        paint_x(p, c, 5.5, s);
    } else {
        p.line_segment([c + vec2(-5.5, 0.0), c + vec2(5.5, 0.0)], s);
    }
    r.clicked()
}
