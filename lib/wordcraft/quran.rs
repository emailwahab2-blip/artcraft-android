//! ArtcraftAndroid (WordCraft Plus): "Sisip Ayat Al-Qur'an" — port WonderQuranLO / AlatkuCraft.
//!
//! Tombol "Al-Qur'an" di tab Insert membuka dialog: pilih surah + ayat (atau satu surah penuh),
//! atau cari ayat lewat kata Arab (abai harakat) / arti Indonesia. Hasil disisipkan selang-seling:
//! Basmalah (bila mulai ayat 1, kecuali surah 1 & 9), ayat Arab font LPMQ Isep Misbah 20 pt RTL
//! rata kanan-kiri + penanda ۝ angka Arab, lalu terjemah Kemenag "(QS. Nama: n)".
//! Penyisipan memakai .docx mini + `insert.textFromFile` (satu-satunya jalur yang membawa RTL,
//! font & spasi utuh). Data (quran_kemenag.json) dan font LPMQ ditanam di app: offline.

use std::sync::{Mutex, OnceLock};

use egui::{Color32, Id, Painter, Rect, RichText, Stroke, pos2, vec2};
use serde_json::{Value, json};

use crate::WordApp;

static DATA_JSON: &str = include_str!("quran_data/quran_kemenag.json");
static LPMQ_TTF: &[u8] = include_bytes!("quran_data/lpmq.ttf");

const QURAN_FONT: &str = "LPMQ Isep Misbah";
/// Font Latin: Noto Serif (keluarga "serif" bawaan Android, ada di /system/fonts semua perangkat AOSP).
const LATIN_FONT: &str = "Noto Serif";
const BASMALAH: &str = "بِسْمِ اللّٰهِ الرَّحْمٰنِ الرَّحِيْمِ";
// Jarak antar-blok (pt), sama dengan WonderQuranLO (250 dan 60 per 100 mm).
const GAP_AYAT: f32 = 7.09;
const GAP_ID: f32 = 1.7;

struct Ayah {
    n: u32,
    ar: String,
    id: String,
    arn: String,
    idn: String,
}

struct Surah {
    nomor: u32,
    latin: String,
    arti: String,
    ayat: Vec<Ayah>,
}

fn data() -> &'static Vec<Surah> {
    static D: OnceLock<Vec<Surah>> = OnceLock::new();
    D.get_or_init(|| {
        let v: Value = serde_json::from_str(DATA_JSON).unwrap_or(Value::Null);
        let mut out = Vec::new();
        for s in v.get("surah").and_then(Value::as_array).into_iter().flatten() {
            let st = |k: &str| s.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let ayat = s
                .get("ayat")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|a| {
                    let ar = a.get("ar").and_then(Value::as_str).unwrap_or("").to_string();
                    let id = a.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                    Ayah { n: a.get("n").and_then(Value::as_u64).unwrap_or(0) as u32, arn: norm_ar(&ar), idn: id.to_lowercase(), ar, id }
                })
                .collect();
            out.push(Surah { nomor: s.get("nomor").and_then(Value::as_u64).unwrap_or(0) as u32, latin: st("namaLatin"), arti: st("arti"), ayat });
        }
        out
    })
}

fn to_arabic_digits(n: u32) -> String {
    n.to_string().chars().map(|c| char::from_u32(0x0660 + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect()
}

/// Normalisasi Arab: buang harakat/tasykil, alif khanjariyah & tatwil; samakan alif/ya/ta marbutah.
fn norm_ar(s: &str) -> String {
    s.chars()
        .filter(|&ch| {
            let c = ch as u32;
            !((0x0610..=0x061A).contains(&c) || (0x064B..=0x065F).contains(&c) || (0x06D6..=0x06ED).contains(&c) || c == 0x0670 || c == 0x0640)
        })
        .map(|ch| match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ئ' => 'ي',
            'ؤ' => 'و',
            'ة' => 'ه',
            c => c,
        })
        .collect()
}

fn is_arabic(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

/// (indeks surah, nomor ayat) yang cocok, maksimal 200.
fn search(q: &str) -> Vec<(usize, u32)> {
    let q = q.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let arabic = is_arabic(q);
    let key = if arabic { norm_ar(q) } else { q.to_lowercase() };
    let mut res = Vec::new();
    for (si, s) in data().iter().enumerate() {
        for a in &s.ayat {
            let hay = if arabic { &a.arn } else { &a.idn };
            if hay.contains(&key) {
                res.push((si, a.n));
                if res.len() >= 200 {
                    return res;
                }
            }
        }
    }
    res
}

// ------------------------------------------------------------------ dialog

struct Dlg {
    surah: usize,
    from: String,
    to: String,
    full: bool,
    query: String,
    results: Vec<(usize, u32)>,
    searched: bool,
    picking: bool,
    tab_search: bool,
    filter: String,
    ar: bool,
    tr: bool,
    reff: bool,
    msg: Option<String>,
}

impl Default for Dlg {
    fn default() -> Self {
        Dlg {
            surah: 0,
            from: "1".into(),
            to: "7".into(),
            full: false,
            query: String::new(),
            results: Vec::new(),
            searched: false,
            picking: false,
            tab_search: false,
            filter: String::new(),
            ar: true,
            tr: true,
            reff: true,
            msg: None,
        }
    }
}

static STATE: Mutex<Option<Dlg>> = Mutex::new(None);
static LAST: Mutex<Option<Dlg>> = Mutex::new(None);

/// Buka dialog (perintah `ui.quran`, tombol "Al-Qur'an" di tab Insert).
pub(crate) fn open(_app: &mut WordApp) {
    let prev = LAST.lock().unwrap_or_else(|e| e.into_inner()).take();
    let mut d = prev.unwrap_or_default();
    d.msg = None;
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
    ensure_font();
}

enum Done {
    Insert,
    Cancel,
}

/// Gambar dialog bila terbuka (dipanggil tiap frame dari overlay).
pub(crate) fn show(app: &mut WordApp, ctx: &egui::Context) {
    // Font bawaan Arab dokumen = LPMQ (lib/wordcraft_default_fonts.sh): pasang sejak frame pertama.
    ensure_font();
    let Some(mut d) = STATE.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let surahs = data();
    if surahs.is_empty() {
        app.status("Data Al-Qur'an tidak terbaca".to_string());
        return;
    }
    d.surah = d.surah.min(surahs.len() - 1);
    let resp = egui::Modal::new(Id::unique("artcraft.quranDialog")).show(ctx, |ui| -> Option<Done> {
        let mut done = None;
        ui.set_width(440.0);
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        ui.spacing_mut().interact_size.y = 30.0;
        ui.label(RichText::new("Sisip Ayat Al-Qur'an").size(18.0).strong());
        ui.add_space(2.0);
        // Dua tab seperti Wonder Office: Pilih Ayat | Cari Ayat. Tinggi daftar dibatasi menurut
        // tinggi layar agar opsi & tombol Sisipkan di bawah selalu terlihat.
        let list_h = (ctx.content_rect().height() - 470.0).clamp(140.0, 330.0);
        ui.horizontal(|ui| {
            if ui.selectable_label(!d.tab_search, RichText::new("   Pilih Ayat   ").size(15.0)).clicked() {
                d.tab_search = false;
            }
            if ui.selectable_label(d.tab_search, RichText::new("   Cari Ayat   ").size(15.0)).clicked() {
                d.tab_search = true;
                d.picking = false;
            }
        });
        ui.separator();
        if !d.tab_search {
            // Pemilih surah di DALAM dialog (popup ComboBox egui tergambar di belakang Modal).
            ui.horizontal(|ui| {
                ui.label("Surah:");
                let cur = &surahs[d.surah];
                let arrow = if d.picking { "▲" } else { "▼" };
                let text = format!("{}. {} — {}   {}", cur.nomor, cur.latin, cur.arti, arrow);
                if ui.add(egui::Button::new(text).min_size(vec2(340.0, 34.0))).clicked() {
                    d.picking = !d.picking;
                    d.filter.clear();
                }
            });
            if d.picking {
                ui.add(egui::TextEdit::singleline(&mut d.filter).desired_width(f32::INFINITY).hint_text("saring: nama atau nomor surah"));
                let f = d.filter.trim().to_lowercase();
                let mut chosen = None;
                egui::ScrollArea::vertical().id_salt("artcraft.quran.surahList").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                    for (i, s) in surahs.iter().enumerate() {
                        let text = format!("{}. {} — {} ({} ayat)", s.nomor, s.latin, s.arti, s.ayat.len());
                        if !f.is_empty() && !text.to_lowercase().contains(&f) {
                            continue;
                        }
                        if ui.selectable_label(i == d.surah, RichText::new(text).size(15.0)).clicked() {
                            chosen = Some(i);
                        }
                    }
                });
                if let Some(i) = chosen {
                    if i != d.surah {
                        d.surah = i;
                        d.from = "1".into();
                        d.to = surahs[i].ayat.len().to_string();
                    }
                    d.picking = false;
                }
            }
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!d.full, |ui| {
                    ui.label("Ayat dari");
                    ui.add(egui::TextEdit::singleline(&mut d.from).desired_width(56.0));
                    ui.label("sampai");
                    ui.add(egui::TextEdit::singleline(&mut d.to).desired_width(56.0));
                });
                ui.checkbox(&mut d.full, "Satu surah penuh");
            });
        } else {
            ui.horizontal(|ui| {
                let edit = ui.add(egui::TextEdit::singleline(&mut d.query).desired_width(330.0).hint_text("kata Arab / arti Indonesia, mis. sabar, رحمة"));
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("  Cari  ").clicked() || enter {
                    d.results = search(&d.query);
                    d.searched = true;
                }
            });
            if d.searched {
                if d.results.is_empty() {
                    ui.label(RichText::new("Tidak ditemukan.").weak());
                } else {
                    ui.label(RichText::new(format!("{} hasil{} — ketuk untuk memilih:", d.results.len(), if d.results.len() >= 200 { " (maks.)" } else { "" })).weak());
                    // Kata kunci Arab -> tampilkan ayat Arab; kata kunci Latin -> tampilkan terjemah.
                    let arabic = is_arabic(&d.query);
                    let mut pick = None;
                    egui::ScrollArea::vertical().id_salt("artcraft.quran.results").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                        for &(si, n) in &d.results {
                            let s = &surahs[si];
                            let Some(a) = s.ayat.iter().find(|a| a.n == n) else { continue };
                            let sel = !d.full && d.surah == si && d.from == n.to_string() && d.to == n.to_string();
                            if ui.selectable_label(sel, RichText::new(format!("QS. {}: {}", s.latin, n)).size(14.0).strong()).clicked() {
                                pick = Some((si, n));
                            }
                            let body = if arabic { &a.ar } else { &a.id };
                            let lim = if arabic { 160 } else { 110 };
                            let mut snip: String = body.chars().take(lim).collect();
                            if body.chars().count() > lim {
                                snip.push('…');
                            }
                            let label = if arabic {
                                egui::Label::new(RichText::new(snip).size(20.0)).wrap().sense(egui::Sense::click())
                            } else {
                                egui::Label::new(RichText::new(snip).size(14.0)).wrap().sense(egui::Sense::click())
                            };
                            let resp = if arabic {
                                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| ui.add(label)).inner
                            } else {
                                ui.add(label)
                            };
                            if resp.clicked() {
                                pick = Some((si, n));
                            }
                            ui.add_space(6.0);
                        }
                    });
                    if let Some((si, n)) = pick {
                        d.surah = si;
                        d.from = n.to_string();
                        d.to = n.to_string();
                        d.full = false;
                    }
                }
            }
            // Yang akan disisipkan (dari hasil yang dipilih).
            let cur = &surahs[d.surah];
            ui.label(RichText::new(format!("Terpilih: QS. {}: {}{}", cur.latin, d.from, if d.to != d.from { format!("-{}", d.to) } else { String::new() })).weak());
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.checkbox(&mut d.ar, "Teks Arab");
            ui.checkbox(&mut d.tr, "Terjemah");
            ui.checkbox(&mut d.reff, "Info (QS. surah: ayat)");
        });
        if let Some(m) = &d.msg {
            ui.label(RichText::new(m.as_str()).color(Color32::from_rgb(0xC0, 0x39, 0x2B)));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("   Sisipkan   ").strong())).clicked() {
                done = Some(Done::Insert);
            }
            if ui.button("   Batal   ").clicked() {
                done = Some(Done::Cancel);
            }
        });
        done
    });
    crate::dialogs::release_keyboard(app, ctx);
    let should_close = resp.should_close();
    let mut done = resp.inner;
    if done.is_none() && should_close {
        done = Some(Done::Cancel);
    }
    match done {
        None => {
            *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
        }
        Some(Done::Cancel) => {
            *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
            app.canvas.want_focus = true;
        }
        Some(Done::Insert) => {
            let s = &surahs[d.surah];
            let max = s.ayat.len() as u32;
            let (a, b) = if d.full {
                (1, max)
            } else {
                let a = d.from.trim().parse::<u32>().unwrap_or(0);
                let b = if d.to.trim().is_empty() { a } else { d.to.trim().parse::<u32>().unwrap_or(0) };
                (a, b)
            };
            let err = if !(d.ar || d.tr) {
                Some("Pilih minimal Teks Arab atau Terjemah.".to_string())
            } else if a < 1 || b < a || b > max {
                Some(format!("Nomor ayat tidak valid (surah {} punya {} ayat).", s.latin, max))
            } else {
                insert(app, s, a, b, d.ar, d.tr, d.reff).err()
            };
            match err {
                Some(e) => {
                    d.msg = Some(e);
                    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
                }
                None => {
                    app.status(format!("Disisipkan: QS. {}: {}{}", s.latin, a, if b > a { format!("-{b}") } else { String::new() }));
                    d.msg = None;
                    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
                    app.canvas.want_focus = true;
                }
            }
        }
    }
    ctx.request_repaint();
}

// ------------------------------------------------------------------ sisip

/// Pasang font LPMQ ke folder font pengguna WordCraft (sekali) lalu muat.
fn ensure_font() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
            .map(|c| c.join("wordcraft").join("fonts"));
        let Some(dir) = dir else { return };
        let file = dir.join("LPMQ-IsepMisbah.ttf");
        if !file.is_file() {
            let _ = std::fs::create_dir_all(&dir);
            if let Err(e) = std::fs::write(&file, LPMQ_TTF) {
                log::warn!("quran: gagal menulis font LPMQ: {e}");
                return;
            }
        }
        let _ = wordcraft_fonts::FontDb::global().load_user_fonts(&dir);
    });
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Satu paragraf WordprocessingML. `size` pt, `before`/`after` pt, `line` kelipatan.
fn para(text: &str, rtl: bool, align: &str, size: f32, before: f32, after: f32, line: f32) -> String {
    let jc = match align {
        "center" => "center",
        "justify" => "both",
        "right" => "right",
        _ => "left",
    };
    let ppr = format!(
        r#"<w:pPr>{}<w:spacing w:before="{}" w:after="{}" w:line="{}" w:lineRule="auto"/><w:jc w:val="{}"/></w:pPr>"#,
        if rtl { "<w:bidi/>" } else { "" },
        (before * 20.0).round() as i32,
        (after * 20.0).round() as i32,
        (line * 240.0).round() as i32,
        jc
    );
    let hp = (size * 2.0).round() as i32;
    let mut rpr = String::new();
    if rtl {
        rpr.push_str(&format!(r#"<w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:cs="{f}"/><w:rtl/>"#, f = QURAN_FONT));
    } else {
        rpr.push_str(&format!(r#"<w:rFonts w:ascii="{f}" w:hAnsi="{f}" w:cs="{q}"/>"#, f = LATIN_FONT, q = QURAN_FONT));
    }
    rpr.push_str(&format!(r#"<w:sz w:val="{hp}"/><w:szCs w:val="{hp}"/>"#));
    format!(r#"<w:p>{ppr}<w:r><w:rPr>{rpr}</w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#, esc(text))
}

fn docx(body: &str) -> Result<Vec<u8>, String> {
    const CT: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    let mut z = craft_zip::Writer::new();
    z.add("[Content_Types].xml", CT.as_bytes(), craft_zip::Compression::Deflated).map_err(|e| format!("{e:?}"))?;
    z.add("_rels/.rels", RELS.as_bytes(), craft_zip::Compression::Deflated).map_err(|e| format!("{e:?}"))?;
    z.add("word/document.xml", doc.as_bytes(), craft_zip::Compression::Deflated).map_err(|e| format!("{e:?}"))?;
    z.finish().map_err(|e| format!("{e:?}"))
}

/// Titik sisip: seleksi diciutkan ke ujung, kursor ke akhir paragrafnya. Potongan .docx diawali
/// paragraf KOSONG: `insert_fragment` meleburkan paragraf pertama potongan ke paragraf kursor
/// (dan memakai format paragraf kursor), jadi yang melebur hanya paragraf kosong itu dan semua
/// ayat/terjemah masuk utuh dengan formatnya sendiri (RTL justify, dst.).
fn prepare(app: &mut WordApp) -> Result<(), String> {
    let sel = app.run("document.selection", json!({}))?;
    if sel.get("anchor") != sel.get("focus") {
        let _ = app.run("select.collapse", json!({"end": true}));
    }
    app.run("select.paragraph", json!({}))?;
    let sel = app.run("document.selection", json!({}))?;
    let focus = sel.get("focus").cloned().unwrap_or_else(|| json!({}));
    let story = focus.get("story").cloned().unwrap_or_else(|| json!("body"));
    let path = focus.get("path").cloned().unwrap_or_else(|| json!([0]));
    app.run("caret.set", json!({"pos": {"story": story, "path": path, "off": 1_000_000_000u64}}))?;
    Ok(())
}

fn insert(app: &mut WordApp, s: &Surah, a: u32, b: u32, ar: bool, tr: bool, reff: bool) -> Result<(), String> {
    ensure_font();
    // Paragraf kosong pembuka (lihat `prepare`).
    let mut body = String::from("<w:p/>");
    if ar && a == 1 && s.nomor != 1 && s.nomor != 9 {
        body.push_str(&para(BASMALAH, true, "center", 20.0, 0.0, GAP_ID, 1.2));
    }
    for ay in s.ayat.iter().filter(|x| x.n >= a && x.n <= b) {
        if ar {
            body.push_str(&para(&format!("{} ۝{}", ay.ar, to_arabic_digits(ay.n)), true, "justify", 20.0, GAP_AYAT, 0.0, 1.2));
        }
        if tr {
            let t = if reff { format!("{} (QS. {}: {})", ay.id, s.latin, ay.n) } else { format!("{}. {}", ay.n, ay.id) };
            body.push_str(&para(&t, false, "justify", 12.0, 0.0, GAP_ID, 1.0));
        }
    }
    if tr && !reff {
        body.push_str(&para(&format!("(QS. {}: {}-{})", s.latin, a, b), false, "center", 12.0, 0.0, 0.0, 1.0));
    }
    // Paragraf kosong penutup tanpa format: kursor mendarat di paragraf biasa sesudah sisipan.
    body.push_str("<w:p/>");
    let bytes = docx(&body)?;
    let path = std::env::temp_dir().join("wordcraft-plus-ayat.docx");
    std::fs::write(&path, bytes).map_err(|e| format!("gagal menulis berkas sementara: {e}"))?;
    let r = prepare(app).and_then(|_| app.run("insert.textFromFile", json!({"path": path.to_string_lossy()})));
    let _ = std::fs::remove_file(&path);
    r.map(|_| ())
}

// ------------------------------------------------------------------ ikon

/// Ikon ribbon "Al-Qur'an": mushaf terbuka hijau dengan bintang emas.
pub(crate) fn paint_icon(p: &Painter, r: Rect, c: Color32, _accent: Color32) {
    let s = r.width() / 24.0;
    let at = |x: f32, y: f32| pos2(r.min.x + x * s, r.min.y + y * s);
    let green = Color32::from_rgb(0x2E, 0x8B, 0x57);
    let gold = Color32::from_rgb(0xD4, 0xA0, 0x17);
    let stroke = Stroke::new(1.25 * s.max(0.6), c);
    // Dua halaman.
    let left = vec![at(2.0, 6.0), at(11.5, 7.5), at(11.5, 21.0), at(2.0, 19.5)];
    let right = vec![at(12.5, 7.5), at(22.0, 6.0), at(22.0, 19.5), at(12.5, 21.0)];
    p.add(egui::Shape::convex_polygon(left, green.linear_multiply(0.22), stroke));
    p.add(egui::Shape::convex_polygon(right, green.linear_multiply(0.22), stroke));
    // Baris teks.
    for y in [11.0, 14.0, 17.0] {
        p.line_segment([at(4.0, y), at(9.8, y + 0.4)], Stroke::new(1.0 * s.max(0.6), green));
        p.line_segment([at(14.2, y + 0.4), at(20.0, y)], Stroke::new(1.0 * s.max(0.6), green));
    }
    // Bintang/kubah kecil di atas.
    p.circle_filled(at(12.0, 3.6), 2.2 * s, gold);
}
