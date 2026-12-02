# Data Konten

Semua statistik tower, zombie, wave, generator, riset, achievement, dan cerita
disimpan di sini sebagai file RON. Kode hanya memuat, memvalidasi, dan
menggunakan data ini.

| File | Isi | Status |
| --- | --- | --- |
| `balance.ron` | tuning global (grid, gelombang, ekonomi, offline, prestige) | selesai (Fase 2) |
| `towers.ron` | 5 tower, 10 level, 2 cabang di level 5 | selesai (Fase 2) |
| `zombies.ron` | 8 zombie + Hollow Herald | selesai (Fase 2) |
| `stages.ron` | 3 stage x 10 wave, jalur dan slot | selesai (Fase 2) |
| `skills.ron` | Airstrike, Flare, Barricade | selesai (Fase 2) |
| `generators.ron` | Scrap Yard, Refinery, Workshop, Radio Tower | Fase 4 |
| `research.ron` | node Lab | Fase 4 |
| `achievements.ron` | achievement dan misi | Fase 5 |
| `story.ron` | dialog, log radio, lore | Fase 5 |
| `locale/id.ron`, `locale/en.ron` | string UI | Fase 6 |

Nilai `cost`, `damage`, `hp`, `speed`, dan parameter lain adalah hasil
`dp_balance_sim`; ubah di sini, bukan di kode.
