//! ArtcraftAndroid (WordCraft Plus): ribbon ringkas ala Microsoft Word, ramah layar tablet.
//!
//! WordCraft v0.20 sudah bisa meminimalkan ribbon (ketuk dua kali nama tab / Ctrl+F1), tapi tanpa
//! tombol yang terlihat dan tanpa cara memakai ribbon selagi ringkas. Modul ini menambah:
//! - tombol di ujung bilah tab: "Ciutkan Ribbon" (⌃) saat ribbon tampil, "Sematkan Ribbon" (📌)
//!   saat ringkas; keduanya menjalankan `ui.collapseRibbon` (status tersimpan di prefs app);
//! - ribbon SEMENTARA: saat ringkas, ketuk sebuah tab -> baris grup tampil; tertutup sendiri
//!   setelah tombol dipakai (kecuali yang membuka menu/kolom ketik), saat dokumen disentuh, saat
//!   tab yang sama diketuk lagi, saat Esc, atau saat File (backstage) dibuka.
//! Ribbon sementara digambar di slot ribbon itu sendiri (dokumen turun sebentar), bukan lapisan
//! melayang, agar tombol-tombolnya tetap di dalam cakupan perintah jendela.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::RibbonOutput;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::overlay::{OpenFilter, any_open};
use craft::ui::tabs::StripEnd;
use egui::{Context, Id, Rect};

/// Berapa frame menunggu sesudah ketukan tombol sebelum menutup ribbon sementara: memberi waktu
/// menu/popover yang dibuka tombol itu untuk muncul (kalau muncul, ribbon tetap terbuka).
const SETTLE_FRAMES: u8 = 2;

#[derive(Clone, Copy, Default)]
struct Peek {
    open: bool,
    /// Sisa frame sebelum memeriksa apakah ketukan di baris grup boleh menutup ribbon.
    pending: u8,
    /// Kotak ribbon (bilah tab + baris grup) pada frame terakhir ia terbuka.
    rect: Option<Rect>,
}

fn key() -> Id {
    Id::new("artcraft_ribbon_peek")
}

fn get(ctx: &Context) -> Peek {
    ctx.data(|d| d.get_temp::<Peek>(key())).unwrap_or_default()
}

fn set(ctx: &Context, peek: Peek) {
    ctx.data_mut(|d| d.insert_temp(key(), peek));
}

/// Tutup ribbon sementara.
pub(crate) fn close(ctx: &Context) {
    set(ctx, Peek::default());
    ctx.request_repaint();
}

/// Tombol di ujung bilah tab: Sematkan saat ringkas, Ciutkan saat tampil.
pub(crate) fn end_item(collapsed: bool) -> StripEnd<'static> {
    if collapsed {
        StripEnd::command("Sematkan Ribbon", IconSpec::svg(IconId::new("pin")), CommandRef::new("ui.collapseRibbon"))
    } else {
        StripEnd::command("Ciutkan Ribbon", IconSpec::svg(IconId::new("chevron_up")), CommandRef::new("ui.collapseRibbon"))
    }
}

/// Sebelum ribbon digambar: apakah ribbon sementara terbuka pada frame ini. Menutupnya bila
/// ribbon tidak ringkas, File terbuka, Esc, sentuhan di luar ribbon, atau tombol sudah dipakai.
pub(crate) fn before(ctx: &Context, collapsed: bool, backstage: bool) -> bool {
    let mut peek = get(ctx);
    if !peek.open {
        return false;
    }
    if !collapsed || backstage {
        set(ctx, Peek::default());
        return false;
    }
    // Menu atau popover (dibuka dari ribbon) masih terbuka: ia yang menerima Esc/sentuhan dulu.
    let overlay = any_open(ctx, OpenFilter::Keys);
    if !overlay && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close(ctx);
        return false;
    }
    if let Some(rect) = peek.rect {
        let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.press_origin().is_some_and(|at| !rect.contains(at)));
        if outside && !overlay {
            close(ctx);
            return false;
        }
    }
    if peek.pending > 0 {
        peek.pending -= 1;
        if peek.pending == 0 {
            // Kolom ketik (mis. ukuran font) yang sedang diisi menahan ribbon tetap terbuka.
            let typing = ctx.memory(|m| m.focused()).is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
            if !overlay && !typing {
                close(ctx);
                return false;
            }
        } else {
            ctx.request_repaint();
        }
        set(ctx, peek);
    }
    true
}

/// Kotak tab-tab ribbon pada frame ini (dari rekaman kontrol ribbon); kosong bila tak terekam.
fn tab_rects(out: &RibbonOutput<String>) -> Vec<Rect> {
    let Some(recorded) = out.controls.as_ref() else { return Vec::new() };
    recorded.elements.iter().filter(|e| out.tab_ids.iter().any(|(_, id)| *id == e.node())).map(|e| e.rect).collect()
}

/// Sesudah ribbon digambar. `drawn` = kotak yang ditempati ribbon; `same_tab` = ketukan (bila ada)
/// mengenai tab yang sudah tampil.
pub(crate) fn after(ctx: &Context, collapsed: bool, was_open: bool, drawn: Rect, out: &RibbonOutput<String>, same_tab: bool) {
    if !collapsed {
        return;
    }
    let Some(at) = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None }) else {
        if was_open {
            let mut peek = get(ctx);
            peek.rect = Some(drawn);
            set(ctx, peek);
        }
        return;
    };
    let tabs = tab_rects(out);
    let on_tab = if tabs.is_empty() { out.tabs.is_some_and(|r| r.contains(at)) } else { tabs.iter().any(|r| r.contains(at)) };
    let in_strip = out.tabs.is_some_and(|r| r.contains(at));
    let mut peek = get(ctx);
    if !was_open {
        if on_tab {
            peek = Peek { open: true, pending: 0, rect: Some(drawn) };
            set(ctx, peek);
            ctx.request_repaint();
        }
        return;
    }
    peek.rect = Some(drawn);
    if on_tab && same_tab {
        close(ctx);
        return;
    }
    if !in_strip && drawn.contains(at) {
        peek.pending = SETTLE_FRAMES;
        ctx.request_repaint();
    }
    set(ctx, peek);
}
