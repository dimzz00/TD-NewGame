# Dead Perimeter: Dokumen Desain Game

Tower Defense Zombie Survival + Incremental untuk Mobile (Rust)

Dokumen ini berisi: Alur Cerita, PRD, Game Design, TRD, ERD, dan Design UI/Art. Nama game (Dead Perimeter) hanya working title, bisa diganti.

## 1. Ringkasan Konsep

**Pitch satu kalimat:** Kamu adalah komandan pos terakhir manusia. Bangun pertahanan, bertahan dari gelombang zombie, lalu kembangkan basis secara incremental (idle) agar pertahanan makin kuat walau kamu sedang offline.

**Pilar desain:**

1. **Sekali main singkat (2-5 menit per wave group)**, cocok untuk mobile.
2. **Progres terasa setiap sesi**: selalu ada angka yang naik (incremental).
3. **Keputusan taktis bermakna**: posisi tower, upgrade path, dan manajemen resource.
4. **Atmosfer survival**: sumber daya langka, malam makin berbahaya, ada rasa tegang.

**Platform:** Android dan iOS (portrait), offline-first. **Bahasa:** Rust.

## 2. Alur Cerita

### 2.1 Latar

Tahun 2041. Wabah **Virus Nocturne** menyebar lewat hujan asam. Kota-kota jatuh dalam 90 hari. Penyintas berkumpul di sisa-sisa pangkalan militer bernama **Perimeter 9**. Di sana ada generator tua, gudang senjata setengah kosong, dan radio yang masih menangkap satu sinyal misterius: *Jemput di Pelabuhan Harapan. Bertahan 30 hari.*

### 2.2 Tokoh Utama

| Tokoh | Peran | Karakter |
| --- | --- | --- |
| **Komandan (pemain)** | Pemimpin Perimeter 9 | Eks-teknisi militer, tidak banyak bicara |
| **Dr. Rania Wirya** | Ilmuwan, membuka riset/upgrade permanen | Cerdas, menyimpan rahasia asal virus |
| **Sersan Bagas** | Ahli senjata, membuka tower baru | Keras, setia, humor kering |
| **Maya** | Operator radio, pemberi misi harian | Optimis, penghubung ke penyintas lain |
| **Patient Zero / The Hollow King** | Antagonis, boss akhir | Zombie sadar yang mengendalikan gerombolan |

### 2.3 Struktur Cerita (5 Bab)

**Bab 1 - Perimeter 9 (Hari 1-5, tutorial)** Komandan tiba di pangkalan yang hampir jatuh. Bagas mengajarkan tower dasar. Maya menangkap sinyal pelabuhan. Pemain belajar: tempatkan tower, kumpulkan scrap, upgrade.

**Bab 2 - Generator Mati (Hari 6-12)** Listrik padam, malam jadi gelap (fog of war). Dr. Rania bergabung dan membuka Lab. Zombie Runner muncul. Pemain mulai memakai sistem prestige pertama (Evakuasi Kecil).

**Bab 3 - Hujan Asam (Hari 13-19)** Hujan asam mengubah zombie jadi Spitter dan Bloater. Tower logam berkarat (mekanik debuff). Rania mengungkap virus bukan alami.

**Bab 4 - Pengkhianatan (Hari 20-26)** Salah satu kelompok penyintas ternyata menjual lokasi pos ke gerombolan. Cerita bercabang kecil: percayai atau usir kelompok (memengaruhi bonus, bukan akhir cerita, supaya scope aman).

**Bab 5 - Pelabuhan Harapan (Hari 27-30)** Gerombolan raksasa dipimpin The Hollow King menyerbu. Pemain harus menahan sampai kapal jemputan tiba. Boss fight multi-fase.

**Ending:**

- **Ending A (Evakuasi):** Kapal datang, penyintas selamat, tapi sumber virus tetap ada.
- **Ending B (Sumber Dihancurkan):** Syarat riset Rania selesai, Hollow King dihancurkan, tapi pelabuhan terbakar. Membuka mode New Game+ (Endless Night).

### 2.4 Cara Cerita Disampaikan

- Dialog singkat (maks 3 baris) sebelum dan sesudah wave penting.
- Log radio harian dari Maya (flavor text, juga hook untuk misi harian).
- Lore tersembunyi: item catatan yang dijatuhkan zombie elit, dikoleksi di menu Arsip.
- Cerita bersifat data-driven (file RON/JSON), jadi bisa ditambah tanpa mengubah kode.

## 3. PRD (Product Requirements Document)

### 3.1 Tujuan Produk

- Membuat game tower defense mobile yang mudah dimulai, dalam, dan punya retensi lewat sistem incremental.
- Target: D1 retention 40%, D7 20%, rata-rata sesi 6-8 menit, 3-4 sesi per hari.

### 3.2 Target Pengguna

| Persona | Kebutuhan |
| --- | --- |
| **Casual commuter** | Main 3-5 menit, tanpa tekanan, progres tetap jalan saat offline |
| **Strategi hardcore** | Build mendalam, optimasi, tantangan sulit |
| **Idle fan** | Angka besar, prestige, otomatisasi |

### 3.3 Ruang Lingkup

**MVP (wajib):**

| ID | Fitur | Prioritas |
| --- | --- | --- |
| F-01 | Peta grid dengan jalur zombie dan slot tower | P0 |
| F-02 | 5 jenis tower dengan upgrade 10 level | P0 |
| F-03 | 8 jenis zombie + 1 boss | P0 |
| F-04 | Sistem wave (30 wave per chapter, 1 chapter di MVP) | P0 |
| F-05 | Resource: Scrap (soft), Fuel, Medkit | P0 |
| F-06 | Mekanik incremental: generator produksi pasif | P0 |
| F-07 | Progres offline (maks 8 jam, bisa diupgrade) | P0 |
| F-08 | Prestige: Evakuasi (reset, dapat Survivor Points) | P1 |
| F-09 | Riset permanen (Lab tree) | P1 |
| F-10 | Save lokal (SQLite) + auto-save | P0 |
| F-11 | Tutorial interaktif | P0 |
| F-12 | Audio SFX + musik, pengaturan | P1 |
| F-13 | Misi harian dan achievement | P2 |

**Pasca-MVP:** chapter 2-5, cloud save, leaderboard, event musiman, iklan rewarded dan IAP kosmetik, notifikasi push.

**Di luar scope awal:** multiplayer real-time, PvP.

### 3.4 User Stories

1. Sebagai pemain baru, saya ingin tutorial singkat agar paham tanpa membaca teks panjang.
2. Sebagai pemain, saya ingin menaruh tower di slot dengan satu ketukan agar cepat.
3. Sebagai pemain, saya ingin melihat pendapatan offline saat kembali ke game agar merasa dihargai.
4. Sebagai pemain, saya ingin mereset progres demi bonus permanen (prestige) agar ada tujuan jangka panjang.
5. Sebagai pemain, saya ingin game tidak boros baterai dan bisa jalan di HP kelas menengah-bawah.

### 3.5 Kebutuhan Non-Fungsional

| Aspek | Target |
| --- | --- |
| Performa | 60 FPS di HP RAM 3GB, minimum 30 FPS di low-end |
| Ukuran | APK/IPA di bawah 100 MB |
| Memori | Di bawah 300 MB saat gameplay |
| Baterai | Mode hemat (30 FPS) bisa diaktifkan |
| Offline | 100% bisa dimainkan tanpa internet |
| Stabilitas | Crash-free session di atas 99,5% |
| Aksesibilitas | Ukuran teks, mode buta warna, getar opsional |
| Lokalisasi | Indonesia dan Inggris sejak awal (string terpisah) |

### 3.6 Metrik Sukses

Retensi D1/D7/D30, ARPDAU (bila monetisasi), rata-rata wave tercapai, persentase pemain yang melakukan prestige pertama, crash rate.

### 3.7 Risiko

| Risiko | Mitigasi |
| --- | --- |
| Ekosistem game mobile Rust masih lebih kecil | Pisahkan core logic dari engine, tooling build diotomasi sejak awal |
| Balancing incremental rumit | Semua angka di file data, ada simulator balancing (CLI) |
| Scope creep | MVP dibatasi 1 chapter |
| Bug progres offline | Waktu memakai monotonic + validasi, unit test ketat |

## 4. Game Design

### 4.1 Core Loop

**Loop menit-ke-menit:** Mulai wave, tempatkan atau upgrade tower, tahan gelombang, dapat Scrap.

**Loop sesi:** Selesaikan stage, belanja upgrade, buka tower baru, ambil pendapatan offline.

**Loop jangka panjang:** Evakuasi (prestige), dapat Survivor Points, beli riset permanen, maju lebih jauh.

### 4.2 Peta dan Gameplay

- Grid 9 x 14 (portrait), jalur zombie 1 sampai 3 jalur sesuai stage.
- Slot tower terbatas (8-12), memaksa pilihan.
- Basis di ujung jalur memiliki HP. Jika 0, stage gagal.
- Pemain bisa memakai **Skill Aktif** (Airstrike, Flare, Barikade) dengan cooldown.
- Kontrol: tap slot untuk bangun, tap tower untuk upgrade/jual, tahan untuk info.

### 4.3 Tower

| Tower | Peran | Kelebihan | Kelemahan |
| --- | --- | --- | --- |
| **Pistol Nest** | Dasar | Murah, cepat | Damage rendah |
| **Sniper Post** | Single target | Damage besar, jarak jauh | Lambat |
| **Flamethrower** | Area dekat + burn | Efektif ke gerombolan | Butuh Fuel, jarak pendek |
| **Tesla Coil** | Chain lightning | Menembus banyak target | Mahal, butuh listrik |
| **Barricade Turret** | Kontrol | Memperlambat/menahan zombie | Damage kecil |

Setiap tower: 10 level, dua cabang upgrade di level 5 (misal Sniper: Headshot vs Armor-Piercing).

### 4.4 Zombie

| Zombie | Ciri | Counter |
| --- | --- | --- |
| Walker | Standar | Apa saja |
| Runner | Cepat, HP rendah | Barricade, Tesla |
| Brute | HP besar, lambat | Sniper |
| Spitter | Menyerang tower dari jauh (debuff) | Sniper |
| Bloater | Meledak, merusak tower di sekitarnya | Bunuh dari jauh |
| Crawler | Kebal serangan jarak jauh tertentu | Flamethrower |
| Armored | Armor mengurangi damage | Armor-Piercing |
| Screamer | Mempercepat zombie lain | Prioritaskan target |
| **Hollow King (boss)** | Multi-fase, memanggil zombie | Kombinasi |

### 4.5 Sistem Incremental

**Mata uang:**

| Mata uang | Fungsi | Cara dapat |
| --- | --- | --- |
| **Scrap** | Bangun/upgrade tower dalam run, upgrade basis | Bunuh zombie, generator |
| **Fuel** | Amunisi tower tertentu, skill | Generator, misi |
| **Medkit** | Memulihkan HP basis | Drop, craft |
| **Survivor Points (SP)** | Mata uang prestige, riset permanen | Evakuasi |
| **Blueprint** | Membuka tower baru | Boss, achievement |

**Generator pasif (idle):** Scrap Yard, Fuel Refinery, Workshop (mengurangi biaya), Radio Tower (bonus drop). Tiap generator punya level, dan **auto-buyer** bisa dibuka lewat riset.

**Rumus kunci (data-driven, dapat dituning):**

- Biaya upgrade level n: `cost(n) = base_cost * growth^n` (growth 1.12 sampai 1.18)
- Produksi: `income(n) = base_income * n * milestone_multiplier`
- Milestone: setiap level 25, 50, 100 menggandakan produksi.
- HP zombie wave w: `hp = base_hp * 1.09^w`
- Pendapatan offline: `min(elapsed, cap) * income_per_sec * 0.5` (efisiensi 50%, naik lewat riset)
- SP saat prestige: `floor(sqrt(total_scrap_earned / 1e6))`, bonus +10% pendapatan per SP.

**Prestige:** Evakuasi mereset stage dan Scrap, tetapi mempertahankan riset, blueprint, dan SP. Sebelum wave 20 tombol Evakuasi dikunci agar tidak spam.

**Angka besar:** gunakan format 1.2K, 3.4M, 5.6B, lalu notasi ilmiah. Simpan dengan tipe `BigNum` sendiri (mantissa f64 + eksponen i32) karena game incremental bisa melewati batas u64.

### 4.6 Monetisasi (opsional, pasca-MVP)

Iklan rewarded (gandakan pendapatan offline, revive), IAP kosmetik (skin tower), starter pack. Tidak pay-to-win untuk gameplay inti.

## 5. TRD (Technical Requirements Document)

### 5.1 Stack Teknologi

| Lapisan | Pilihan | Alasan |
| --- | --- | --- |
| Bahasa | **Rust (edition 2021)** | Aman memori, cepat, cocok untuk simulasi |
| Engine/Render | **Bevy** (rekomendasi) atau **Macroquad** (alternatif lebih ringan) | Keduanya mendukung target Android/iOS; Bevy lebih kaya fitur, Macroquad lebih sederhana |
| Android build | `cargo-ndk` / `cargo-apk` + Gradle | Standar toolchain Rust-Android |
| iOS build | `cargo` + Xcode project wrapper | Target aarch64-apple-ios |
| Penyimpanan | **SQLite** via `rusqlite` + `serde` | Terstruktur, andal, offline |
| Data konten | **RON** atau JSON | Mudah dibaca, bisa diubah tanpa compile |
| Audio | Audio bawaan engine (rodio/kira) |  |
| Test | `cargo test`, `proptest`, `criterion` | Unit, property-based, benchmark |
| CI | GitHub Actions | fmt, clippy, test, build mobile |

> Catatan jujur tentang OOP di Rust: Rust tidak punya pewarisan kelas. OOP diterapkan lewat **struct + impl (enkapsulasi), trait (abstraksi/polimorfisme), dan komposisi (pengganti pewarisan)**. Bevy sendiri berbasis ECS (data-oriented). Solusinya: **domain logic ditulis OOP di crate murni tanpa dependensi engine**, sedangkan lapisan Bevy hanya menjadi adapter (presentasi + input). Dengan begitu kode tetap OOP, bersih, mudah diuji, dan engine dapat diganti.

### 5.2 Arsitektur Berlapis (Clean Architecture)

```
+-----------------------------------------------+
|  Presentation (Bevy): render, input, UI, audio |
+-----------------------------------------------+
|  Application: use case, game loop, event bus   |
+-----------------------------------------------+
|  Domain (pure Rust, OOP): Tower, Zombie, Wave, |
|  Economy, Prestige, rules                       |
+-----------------------------------------------+
|  Infrastructure: SQLite repo, config loader,   |
|  clock, RNG, platform services                  |
+-----------------------------------------------+
```

**Aturan dependensi:** lapisan luar boleh bergantung ke dalam, tidak sebaliknya. Domain tidak tahu soal Bevy, SQLite, atau Android. Hubungan ke luar lewat **trait (port)**, implementasinya di Infrastructure (adapter).

### 5.3 Struktur Cargo Workspace

```
dead-perimeter/
  Cargo.toml                  # workspace
  crates/
    dp_core/                  # komponen reusable umum (tanpa game logic)
    dp_domain/                # entitas dan aturan game (OOP)
    dp_application/           # use case, orchestrator, event bus
    dp_infra/                 # SQLite, loader RON, clock, rng
    dp_ui_kit/                # komponen UI reusable (tombol, panel, modal)
    dp_game/                  # adapter Bevy + main
    dp_balance_sim/           # CLI simulator balancing
  assets/                     # sprite, audio, font
  data/                       # towers.ron, zombies.ron, waves.ron, story.ron
  mobile/
    android/                  # wrapper Gradle
    ios/                      # wrapper Xcode
  docs/
```

### 5.4 Komponen Reusable (Dipisah di Crate Sendiri)

Permintaan utama: komponen yang dipakai berulang harus dipisah. Daftar komponen reusable:

**`dp_core` (utilitas generik, tidak tahu tema zombie):**

| Modul | Isi |
| --- | --- |
| `big_num` | Tipe `BigNum` + formatter angka (K, M, B) |
| `timer` | `Timer`, `Cooldown`, `Stopwatch` |
| `event_bus` | Pub/sub generik `EventBus<E>` |
| `state_machine` | `StateMachine<S>` generik (menu, play, pause) |
| `pool` | `ObjectPool<T>` untuk peluru dan partikel |
| `grid` | `Grid<T>`, koordinat, pathfinding (A\*/waypoint) |
| `math` | Vec2, lerp, easing, range |
| `rng` | Wrapper RNG yang bisa di-seed (deterministik untuk test) |
| `clock` | Trait `Clock` (real vs fake untuk test offline) |
| `error` | Tipe error umum dan `Result` alias |
| `locale` | Pencarian string multi-bahasa |

**`dp_ui_kit` (UI reusable):** `Button`, `IconButton`, `Panel`, `Modal`, `ProgressBar`, `Toast`, `Tooltip`, `TabBar`, `ScrollList`, `CurrencyLabel`, `UpgradeCard`. Semua mengikuti satu `Theme` (warna, font, spacing) sehingga mengganti tampilan cukup di satu tempat.

**Di `dp_domain`, perilaku yang dipakai bersama juga dipisah sebagai trait/komponen:** `Health`, `Movable`, `Attacker`, `Upgradable`, `StatusEffectHolder`, `Purchasable`.

### 5.5 Penerapan OOP di Rust

**Enkapsulasi:** field privat, akses lewat method.

**Abstraksi dan polimorfisme dengan trait:**

```rust
pub trait Attacker {
    fn damage(&self) -> f64;
    fn range(&self) -> f32;
    fn select_target<'a>(&self, enemies: &'a [Zombie]) -> Option<&'a Zombie>;
    fn attack(&mut self, target: &mut Zombie, dt: f32) -> Vec<GameEvent>;
}

pub trait Upgradable {
    fn level(&self) -> u32;
    fn upgrade_cost(&self) -> BigNum;
    fn upgrade(&mut self) -> Result<(), UpgradeError>;
}
```

**Komposisi menggantikan pewarisan:**

```rust
pub struct Tower {
    id: TowerId,
    kind: TowerKind,
    health: Health,          // komponen reusable
    level: Level,            // komponen reusable
    cooldown: Cooldown,      // dari dp_core
    behavior: Box<dyn Attacker>,
}
```

**Pola desain yang dipakai:**

| Pola | Dipakai untuk |
| --- | --- |
| **Strategy** | Perilaku serangan tower, perilaku gerak zombie |
| **Factory** | `TowerFactory` dan `ZombieFactory` dari data RON |
| **Observer / Event Bus** | Zombie mati memicu Scrap, achievement, audio |
| **State** | Alur game (Menu, Playing, Paused, GameOver) |
| **Repository** | Akses penyimpanan (`SaveRepository` trait) |
| **Command** | Aksi pemain (BuildTower, UpgradeTower) agar mudah di-undo dan di-test |
| **Builder** | Konfigurasi stage dan wave |
| **Object Pool** | Peluru, partikel, zombie |

**Contoh port dan adapter (Repository):**

```rust
pub trait SaveRepository {
    fn load(&self) -> Result<PlayerProfile, SaveError>;
    fn save(&self, profile: &PlayerProfile) -> Result<(), SaveError>;
}

pub struct SqliteSaveRepository { /* koneksi rusqlite */ }
impl SaveRepository for SqliteSaveRepository { /* ... */ }

// Untuk test:
pub struct InMemorySaveRepository { /* ... */ }
```

### 5.6 Pedoman Clean Code

1. **Nama deskriptif**: `calculate_offline_income`, bukan `calc`.
2. **Fungsi kecil, satu tanggung jawab** (idealnya di bawah 25 baris).
3. **Tidak ada magic number**: semua konstanta bernama atau berasal dari file data.
4. **Data-driven**: statistik tower/zombie/wave ada di `data/*.ron`, bukan di kode.
5. **Error eksplisit**: pakai `Result` dan `thiserror`; hindari `unwrap()` di kode produksi.
6. **Immutability by default**; `mut` hanya jika perlu.
7. **Dependency inversion**: domain bergantung pada trait, bukan implementasi.
8. **Tidak ada duplikasi (DRY)**: logika berulang diangkat ke `dp_core`.
9. **Modul kecil dan kohesif**, file di bawah sekitar 300 baris.
10. **Komentar menjelaskan *kenapa*, bukan *apa***; dokumentasi publik pakai `///`.
11. **Format dan lint wajib**: `cargo fmt --check` dan `cargo clippy -- -D warnings` di CI.
12. **Test**: domain dan core target cakupan di atas 80%; test deterministik memakai fake `Clock` dan seeded `Rng`.
13. **Commit kecil dan konvensional** (feat, fix, refactor).

### 5.7 Game Loop dan Simulasi

- **Fixed timestep** (misal 30 atau 60 tick/detik) untuk simulasi domain, render terpisah dengan interpolasi. Hasil: simulasi deterministik dan sama persis di semua perangkat.
- **Progres offline:** saat game dibuka, hitung `elapsed = now - last_seen` (dibatasi cap), lalu jalankan rumus pendapatan analitis (bukan simulasi per tick) agar cepat.
- **Anti-cheat ringan:** simpan waktu server bila ada jaringan, jika tidak, deteksi jam mundur dan batasi klaim.
- **Auto-save** tiap 30 detik dan saat aplikasi masuk background (lifecycle event Android/iOS).

### 5.8 Event Utama (Event Bus)

`ZombieKilled`, `ZombieReachedBase`, `TowerBuilt`, `TowerUpgraded`, `WaveStarted`, `WaveCleared`, `CurrencyChanged`, `PrestigeCompleted`, `AchievementUnlocked`, `StoryBeatTriggered`. Presentation dan audio hanya *subscribe*, tidak dipanggil langsung oleh domain.

### 5.9 Performa di Mobile

- Sprite atlas dan batching, hindari alokasi per frame.
- Object pool untuk entitas sering dibuat/dihancurkan.
- Spatial hashing pada grid untuk pencarian target.
- Mode hemat baterai (30 FPS, partikel dikurangi).
- Profiling dengan `criterion` dan tracing.

### 5.10 Build, CI/CD, dan Rilis

- Target Rust: `aarch64-linux-android`, `armv7-linux-androideabi`, `aarch64-apple-ios`.
- Pipeline: fmt, clippy, test, build debug, build release, unggah artefak.
- Rilis: Google Play (AAB), TestFlight untuk iOS.

### 5.11 Keamanan dan Privasi

Data lokal tidak sensitif; jika cloud save ditambahkan, gunakan autentikasi dan enkripsi transport. Patuhi kebijakan privasi toko aplikasi dan persetujuan iklan bila ada.

## 6. ERD (Entity Relationship Diagram)

Skema untuk penyimpanan lokal SQLite. Data statis (definisi tower/zombie/wave) berada di file RON, sedangkan data dinamis pemain berada di database. Ada juga tabel referensi untuk integritas.

### 6.1 Diagram Relasi (teks)

```
PLAYER_PROFILE 1 ---- N CURRENCY_BALANCE
PLAYER_PROFILE 1 ---- N OWNED_TOWER ---- N TOWER_UPGRADE
PLAYER_PROFILE 1 ---- N GENERATOR_STATE
PLAYER_PROFILE 1 ---- N RESEARCH_PROGRESS
PLAYER_PROFILE 1 ---- N STAGE_PROGRESS
PLAYER_PROFILE 1 ---- N RUN_SESSION ---- N PLACED_TOWER
PLAYER_PROFILE 1 ---- N ACHIEVEMENT_PROGRESS
PLAYER_PROFILE 1 ---- N DAILY_MISSION
PLAYER_PROFILE 1 ---- N STORY_PROGRESS
PLAYER_PROFILE 1 ---- 1 SETTINGS
PLAYER_PROFILE 1 ---- N PRESTIGE_LOG
PLAYER_PROFILE 1 ---- N INVENTORY_ITEM
```

### 6.2 Tabel dan Atribut

**player\_profile**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| display\_name | TEXT |  |
| created\_at | INTEGER | epoch detik |
| last\_seen\_at | INTEGER | untuk hitung offline |
| total\_scrap\_earned | TEXT | BigNum serial |
| prestige\_count | INTEGER |  |
| survivor\_points | INTEGER |  |
| save\_version | INTEGER | untuk migrasi skema |

**currency\_balance**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| currency\_type | TEXT | scrap, fuel, medkit, blueprint |
| amount | TEXT | BigNum serial |

Unique: (profile\_id, currency\_type).

**owned\_tower** (tower yang sudah dibuka permanen)

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| tower\_kind | TEXT | referensi ke data RON |
| unlocked\_at | INTEGER |  |
| permanent\_level | INTEGER | level meta-upgrade |
| branch | TEXT NULL | cabang upgrade |

**generator\_state**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| generator\_kind | TEXT | scrap\_yard, refinery, workshop, radio |
| level | INTEGER |  |
| auto\_buy\_enabled | INTEGER | boolean |

**research\_progress**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| research\_id | TEXT | node riset |
| level | INTEGER |  |
| completed\_at | INTEGER NULL |  |

**stage\_progress**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| chapter | INTEGER |  |
| stage | INTEGER |  |
| best\_wave | INTEGER |  |
| stars | INTEGER | 0 sampai 3 |
| cleared | INTEGER | boolean |

**run\_session** (satu percobaan stage yang sedang/telah berjalan)

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| chapter, stage | INTEGER |  |
| current\_wave | INTEGER |  |
| base\_hp | REAL |  |
| rng\_seed | INTEGER | agar bisa dipulihkan |
| started\_at | INTEGER |  |
| ended\_at | INTEGER NULL |  |
| result | TEXT NULL | win, lose, abandoned |

**placed\_tower**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| run\_id | INTEGER FK |  |
| tower\_kind | TEXT |  |
| slot\_x, slot\_y | INTEGER |  |
| level | INTEGER |  |
| branch | TEXT NULL |  |

**achievement\_progress**

| Kolom | Tipe |
| --- | --- |
| id (PK), profile\_id (FK), achievement\_id, progress, unlocked\_at NULL, claimed |  |

**daily\_mission**

| Kolom | Tipe |
| --- | --- |
| id (PK), profile\_id (FK), mission\_id, target, progress, date, claimed |  |

**story\_progress**

| Kolom | Tipe | Keterangan |
| --- | --- | --- |
| id | INTEGER PK |  |
| profile\_id | INTEGER FK |  |
| chapter | INTEGER |  |
| beat\_id | TEXT |  |
| seen\_at | INTEGER |  |
| choice | TEXT NULL | pilihan cabang Bab 4 |

**inventory\_item** (lore, skin, consumable)

| Kolom | Tipe |
| --- | --- |
| id (PK), profile\_id (FK), item\_type, item\_id, quantity, acquired\_at |  |

**prestige\_log**

| Kolom | Tipe |
| --- | --- |
| id (PK), profile\_id (FK), performed\_at, sp\_gained, wave\_reached, scrap\_earned |  |

**settings** (1:1 dengan profile)

| Kolom | Tipe |
| --- | --- |
| profile\_id (PK, FK), language, music\_volume, sfx\_volume, haptics, battery\_saver, colorblind\_mode, text\_scale |  |

### 6.3 Aturan Integritas

- Semua FK memakai `ON DELETE CASCADE` ke `player_profile`.
- Index pada `(profile_id)` di semua tabel anak, dan `(run_id)` di `placed_tower`.
- `save_version` + migrasi berurutan (`migrations/001_init.sql`, dst).
- BigNum disimpan sebagai TEXT agar tidak kehilangan presisi.
- Semua penulisan penting dibungkus **transaksi** agar tidak korup saat aplikasi ditutup mendadak.

### 6.4 Data Statis (File RON, bukan tabel)

`towers.ron`, `zombies.ron`, `waves.ron`, `generators.ron`, `research.ron`, `achievements.ron`, `story.ron`. Dimuat saat start, divalidasi (schema check), lalu dipakai oleh factory.

## 7. Design (UI/UX dan Art)

### 7.1 Arah Visual

- **Gaya:** 2D top-down, stylized semi-gelap, palet desaturasi dengan aksen neon (hijau racun, oranye api, biru listrik).
- **Mood:** pos militer berkarat, hujan, kabut, lampu sorot.
- **Siklus siang-malam** memengaruhi pencahayaan dan visibilitas.
- **Font:** satu font judul gaya stensil militer, satu font isi yang mudah dibaca.

### 7.2 Palet Warna (Theme Token)

| Token | Warna | Pakai untuk |
| --- | --- | --- |
| bg\_dark | #12161A | Latar |
| panel | #1F262D | Panel UI |
| accent\_toxic | #7CFF3A | Aksi utama, zombie |
| accent\_fire | #FF7A1A | Peringatan, flamethrower |
| accent\_electric | #3AB8FF | Tesla, informasi |
| danger | #E5383B | HP basis, bahaya |
| text\_primary | #E8ECEF | Teks |

### 7.3 Alur Layar (Screen Flow)

```
Splash -> Main Menu -> [Lanjutkan] -> Base Hub
                                       |-- Pilih Stage -> Gameplay -> Hasil -> Base Hub
                                       |-- Generator (incremental)
                                       |-- Lab (riset permanen)
                                       |-- Armory (tower)
                                       |-- Arsip (lore) / Misi / Achievement
                                       +-- Evakuasi (prestige)
                 -> Pengaturan
```

### 7.4 Wireframe Layar Gameplay (Portrait)

```
+--------------------------------+
| [Wave 12/30]   [Scrap 1.2K]  II|  <- HUD atas
| [Base HP ####----]             |
+--------------------------------+
|                                |
|    Z Z                         |
|     \  \    (jalur zombie)     |
|  [T]  \__[T]                   |  <- grid peta
|        [ ]   \                 |
|   [T]        [ ]__             |
|                  \___ [BASE]   |
+--------------------------------+
| [Skill1] [Skill2] [Skill3]  x2 |  <- skill + speed
| [Pistol][Sniper][Flame][Tesla] |  <- tray tower
+--------------------------------+
```

### 7.5 Wireframe Base Hub (Incremental)

```
+--------------------------------+
| Scrap 5.4M | Fuel 320 | SP 12  |
+--------------------------------+
| Offline: +1.2M Scrap  [Klaim]  |
+--------------------------------+
| Scrap Yard  Lv 34   [Upgrade]  |
| +4.2K/s     Biaya: 8.1K        |
| Refinery    Lv 20   [Upgrade]  |
| Workshop    Lv 12   [Upgrade]  |
| Radio Tower Lv 5    [Upgrade]  |
+--------------------------------+
| [Main] [Lab] [Armory] [Misi]   |
+--------------------------------+
```

### 7.6 Prinsip UX Mobile

- Semua target sentuh minimal 48 dp.
- Aksi utama dijangkau jempol (UI penting di bagian bawah).
- Umpan balik instan: getar halus, angka damage melayang, suara.
- Tombol **Upgrade Maks** dan **Beli x10/x100** untuk mengurangi tap berulang.
- Tutorial kontekstual: sorot satu elemen, satu instruksi, tanpa teks panjang.
- Notifikasi (opsional): tabungan offline penuh, wave event.

### 7.7 Audio

Musik ambient tegang yang intensitasnya naik sesuai wave, SFX khas tiap tower, suara radio untuk dialog, stinger saat boss muncul.

## 8. Roadmap Pengembangan

| Fase | Durasi (perkiraan, 1-2 dev) | Hasil |
| --- | --- | --- |
| 0. Setup | 1-2 minggu | Workspace, CI, hello-world jalan di Android/iOS |
| 1. Core | 3 minggu | `dp_core` + test (BigNum, timer, event bus, grid, state machine) |
| 2. Domain | 4 minggu | Tower, zombie, wave, ekonomi di `dp_domain` + simulator CLI |
| 3. Presentasi | 4 minggu | Render Bevy, input sentuh, `dp_ui_kit`, HUD |
| 4. Incremental | 3 minggu | Generator, offline, prestige, riset, save SQLite |
| 5. Konten | 4 minggu | Chapter 1, cerita, boss, audio, tutorial |
| 6. Polish | 3 minggu | Balancing, performa, aksesibilitas, lokalisasi |
| 7. Rilis | 2 minggu | Soft launch, analitik, perbaikan |

**Definition of Done tiap fitur:** lolos fmt/clippy, ada unit test, data di file RON, tidak ada magic number, dokumentasi `///` pada API publik, dan sudah dites di perangkat nyata.

## 9. Langkah Selanjutnya

Saran urutan kerja: (1) buat workspace dan `dp_core`, (2) implementasi `BigNum` dan `Clock` dengan test, (3) prototipe domain tower vs zombie lewat CLI simulator sebelum menyentuh grafis. Dengan begitu balancing dan logika terbukti benar lebih awal.
