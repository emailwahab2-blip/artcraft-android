# Modifikasi fork ini (emailwahab2-blip/artcraft-android)

Fork dari [MostafaXS1/artcraft-android](https://github.com/MostafaXS1/artcraft-android). Cabang kerja: **`longgar-tombol-presentasi`**.

Kode aplikasi (WordCraft, DeckCraft, dll.) **tidak disimpan di repo ini**. Saat build, kode resmi diambil dari `storytold/<app>` (tag rilis stabil terbaru), lalu ditambal oleh skrip di `lib/`. Semua modifikasi fork ini berupa skrip tambalan seperti itu, dan masing-masing dipanggil dari `lib/build-common.sh` (bagian "patch", sekitar baris 2600).

---

## WordCraft Plus

WordCraft resmi v0.19.1 dengan tambahan di bawah ini. Namanya hanya berubah di **tampilan**. Nama paket tetap `com.artcraft.wordcraft`.

### 1. Tab dokumen ala Microsoft Word

| | |
|---|---|
| Skrip | `lib/wordcraft_doc_tabs.sh` |
| Kode | `lib/wordcraft/doc_tabs.rs` → disalin ke `crates/ui-egui/src/doc_tabs.rs` |

- **Masalah asal:** mesin WordCraft sudah bisa membuka banyak dokumen sekaligus, tetapi `Windows.native = cfg!(not(target_arch = "wasm32"))` membuat Android dianggap desktop. Akibatnya setiap dokumen diberi jendela sendiri, padahal Android hanya punya satu jendela.
- **Perbaikan:** `windows.rs` diubah menjadi `native: cfg!(not(any(target_arch = "wasm32", target_os = "android")))`. Dengan itu Android memakai mode satu jendela seperti versi web, dan dokumen tampil bergantian di jendela yang sama.
- **Bilah tab:** baris paling atas jendela, dipanggil di `app/frame.rs` SEBELUM `chrome::title_bar` (juga di layar tanpa dokumen). Latar bilah sedikit lebih gelap dari title bar; tab aktif berwarna sama dengan title bar sehingga menyambung ke bawah. Isinya:
  - satu tab per dokumen: ikon "W", judul, titik biru bila belum disimpan, tombol ×;
  - tombol **+** untuk dokumen baru;
  - bilah bisa digeser bila tab banyak;
  - di ujung kanan, tombol jendela ala Word: **–** (minimize) dan **×** (tutup app). Tidak ada maximize karena app Android selalu layar penuh.
- **Minimize:** kode WordCraft melarang `unsafe` (`unsafe_code = "forbid"`), jadi JNI tidak bisa dipanggil dari `ui-egui`. Tombol – hanya menyalakan flag egui `artcraft_move_task_to_back`; shell Android (`lib/build-common.sh`, fungsi `move_task_to_back`) membacanya tiap frame lalu memanggil `Activity.moveTaskToBack(true)`. App pindah ke latar belakang seperti menekan Home, dan semua dokumen tetap terbuka.
- **Tutup app:** `WordApp::quit()` (bawaan) menanyai tiap dokumen yang belum disimpan (Simpan / Jangan Simpan / Batal). Bila beres, `quit_requested` menyala dan shell Android mengakhiri Activity (`finish_activity`), sama seperti jalur tombol Back.
- **Perintah yang dipakai** (semuanya bawaan engine):
  - ganti dokumen: `view.switchWindows {id}`;
  - tutup: `file.close` (menanyakan Simpan bila ada perubahan). Untuk tab yang tidak aktif, tab itu diaktifkan dulu;
  - baru: `file.new`.

### 2. Sisip Ayat Al-Qur'an

| | |
|---|---|
| Skrip | `lib/wordcraft_quran.sh` |
| Kode | `lib/wordcraft/quran.rs` |
| Data | `lib/wordcraft/quran_data/quran_kemenag.json` (6.236 ayat + terjemah Kemenag), `lpmq.ttf` (font LPMQ Isep Misbah) |

Fitur ini adalah port dari add-in LibreOffice *Quran For LibreOffice Writer* (WonderQuranLO) dan panel AlatkuCraft. Data dan font ditanam di app, jadi bekerja **offline**.

- **Letak tombol:** tab **Insert**, grup pertama **"Al-Qur'an"**, tombol **"Sisip Ayat"**. Tombol ini menjalankan perintah UI baru `ui.quran`, yang ditambahkan ke `ui_command` di `app/commands.rs`.
- **Dialog** (`egui::Modal`, digambar dari `show_overlays` di `app/frame.rs`):
  - pilih surah, lalu ayat dari–sampai, atau centang "satu surah penuh";
  - cari ayat lewat kata Arab (harakat diabaikan) atau arti Indonesia; hasilnya bisa diketuk untuk dipilih;
  - pilihan Teks Arab, Terjemah, dan Info (QS. surah: ayat).
- **Format hasil** (sama dengan versi LibreOffice):
  - Basmalah otomatis bila mulai dari ayat 1, kecuali surah 1 dan 9;
  - ayat Arab: LPMQ 20 pt, RTL, rata kanan-kiri, spasi 1,2, diakhiri penanda `۝` dan angka Arab;
  - terjemah: 12 pt diakhiri `(QS. Nama: n)`, atau bernomor dengan rujukan rentang di akhir bila Info dimatikan.
- **Cara menyisipkan:**
  1. Bentuk `.docx` mini di memori (`craft-zip`, yang dipindah dari dev-dependency ke `[dependencies]` di `crates/ui-egui/Cargo.toml`).
  2. Tulis ke `$TMPDIR`.
  3. Siapkan titik sisip: seleksi diciutkan, lalu kalau paragraf kursor berisi teks, kursor pindah ke paragraf baru.
  4. Jalankan `insert.textFromFile {path}`.

  Hanya jalur `.docx` ini yang membawa RTL, font, dan spasi secara utuh. `edit.paste` dengan HTML/RTF mengabaikan arah RTL.
- **Font:** saat dialog dibuka, LPMQ ditulis ke `$XDG_CONFIG_HOME/wordcraft/fonts/` lalu dimuat dengan `FontDb::global().load_user_fonts()`.
- **Ikon ribbon:** digambar sendiri lewat `crate::quran::paint_icon`, dengan kait di `icons.rs`.
- **Belum ada:** tafsir (di LibreOffice ada Al-Qurthubi, tetapi datanya 74 MB).

### 3. Font bawaan dokumen
- `lib/wordcraft_default_fonts.sh`: `BODY_FONT`/`HEADING_FONT` di `crates/doc/src/styles.rs` diganti dari Aptos (tak ada di Android) → **Noto Serif** (keluarga serif bawaan Android); font Arab bawaan (`font_cs` di `default_chr`) → **LPMQ Isep Misbah**, yang dipasang otomatis sejak app jalan. Berlaku untuk dokumen baru & teks tanpa font sendiri.
- Sisip Ayat: potongan .docx diawali & diakhiri paragraf kosong, karena `insert_fragment` meleburkan paragraf pertama potongan ke paragraf kursor dan memakai format paragraf kursor (dulu ayat dari "Cari Ayat" jadi LTR). Terjemah rata kanan-kiri, font Noto Serif.

### 3b. Nama tampilan "WordCraft Plus"

- `lib/build-common.sh`: `wordcraft) TITLE="WordCraft Plus"`. Ini mengubah label launcher dan teks disclaimer "unofficial android port".
- `lib/wordcraft_quran.sh` juga mengubah tiga tempat lain:
  - judul title bar saat tidak ada dokumen (`chrome.rs`);
  - judul jendela (`windows.rs`);
  - judul dialog Tentang (`dialogs/dispatch.rs`).

### 4. Perbaikan kecocokan dengan kode upstream baru

`lib/scrolling.sh` menambahkan field `request_ime_hide` ke `WordApp`. Upstream menambahkan `clipboard_published: _,` di destrukturisasi `swap_window` (`window_ui.rs`), sehingga pola lama tidak cocok lagi dan build gagal dengan E0027. Sekarang ada pola cadangan yang menangani bentuk baru itu.

---

## DeckCraft

| Skrip | Isi |
|---|---|
| `lib/deckcraft_show_bar.sh` | Tombol bilah kontrol slide show (kiri bawah) dilonggarkan: jarak 8 → 24 px, tinggi 34 → 44, lebar maksimum 520 → 860, tombol minimal 36×36. |
| `lib/deckcraft_thumbs_touch.sh` | Panel thumbnail: **1 jari menggulir** (drag-scroll bawaan ScrollArea + momentum), **2 jari menggeser urutan slide**. Mouse tetap drag untuk mengurutkan. |
| `lib/deckcraft_show_bar.sh` (lanjutan) | Tombol **Hapus** sesudah tombol pena: `show.strokes.clear()` (= tombol E), lebar bilah 860 → 940. |
| `lib/deckcraft_autosave.sh` + `lib/deckcraft/artcraft_autosave.rs` | **AutoSave ala WordCraft**: sakelar di title bar (sebelum Quick Access Toolbar). Presentasi .pptx/.deckcraft yang sudah punya file disimpan `file.save` otomatis (≥2,5 dtk sejak simpan terakhir & ≥1,5 dtk sejak input terakhir), dipicu dari `autosave_if_due`. Gagal → mati untuk file itu sampai disimpan manual. Pilihan di `autosave.txt` folder setelan. |
| `vendor/egui-winit/src/lib.rs` | Tambah `..` di destrukturisasi `PlatformOutput`. egui fork storytold punya field baru `retired_ime_resets`; tanpa ini build gagal dengan E0027. |

---

## Build & pasang

- **Build di GitHub Actions** (`build.yml`), tidak di lokal. Pemicunya salah satu dari:
  - pesan commit berisi `[build: wordcraft]` atau `[build: deckcraft]`;
  - `gh workflow run build.yml --ref longgar-tombol-presentasi -f apps=wordcraft -f build_launcher=false`.

  Lama build sekitar 15–20 menit. Unduh hasilnya dengan `gh run download <id> -n wordcraft-apk`.
- **Tanda tangan APK berubah setiap run** karena kunci CI dibuat ulang. Akibatnya:
  - `adb install -r` gagal dengan `INSTALL_FAILED_UPDATE_INCOMPATIBLE`;
  - versi lama harus **dicopot dulu**, dan data internal app ikut hilang. File dokumen di penyimpanan biasa aman.
- **Tidak ada toolchain Rust di lokal.** Skrip tambalan bisa diuji dengan menjalankannya pada salinan kode upstream, misalnya `bash lib/wordcraft_quran.sh <salinan> wordcraft x`. Galat kompilasi baru ketahuan di CI.
- **Skrip tambalan berhenti dengan galat** bila pola yang dicari tidak ditemukan, misalnya karena upstream berubah. Perbaikannya: sesuaikan pola di skrip.
