# Type 14 — Square Layout Studio

The team designing a temporary exhibition for Anıtkabir Ceremonial Plaza compares a center and an edge placement of the same deck, preferring the one that occupies less of the walking band between two entrances.

## Open the repository

Start with [context/ANTI_AMNESIA.md](context/ANTI_AMNESIA.md), then [context/PLAN.md](context/PLAN.md) and the current file in [prompts/PROMPTS.md](prompts/PROMPTS.md). [docs/BRIEF.md](docs/BRIEF.md) holds the approved interview. [docs/SPEC.md](docs/SPEC.md) holds the type contract and K1.

## Run and review

Start in the root of a clean checkout, where `Cargo.toml` is located. Windows verification used Rust and Cargo 1.100.1 with the x86_64-pc-windows-msvc toolchain, Visual Studio Build Tools 2022, and Windows SDK 10.0.26100.0.

```powershell
cargo fmt --check
cargo test --locked
cargo run --locked
```

Keep the terminal open and use the [Type 14 editor](http://127.0.0.1:7431/type14). If port 7431 is occupied, run `$env:CRP445_PORT = '7442'` before `cargo run --locked`, then open [the editor on port 7442](http://127.0.0.1:7442/type14). The server's root page contains the generic course starter.

In **Taşı**, select **Proje JSON aç** and choose [docs/exports/project.json](docs/exports/project.json) from your checkout. Choose **Alternatif A**. The inspector shows `event-a` with **Y = 19 m** and **144.00 m²** overlap. Change **Y (m)** to `27` and select **Uygula**. Expect **0.00 m²** overlap and no hatch. Use **A3 çizim indir** while the required alternative is selected. The teaching square is 72 × 48 m. See the [recovery and cold-review record](docs/RECOVERY.md) for the route and height checks.

## Classroom handoff

The submitted study compares the same 24 × 10 m platform in two positions. A overlaps the teaching walking band by 144 m². B has zero positive-area overlap and is selected in the handoff. The independent K1 exchange retains the required 144 m² reference case.

- [A2 studio board](docs/exports/board.pdf)
- [Two-sheet A3 atlas](docs/exports/drawing.pdf)
- [Editable project JSON](docs/exports/project.json)
- [Selected B XYZ model](docs/exports/model_3d.json)
- [K1 exchange JSON](docs/exports/exchange.json)
- [Artifact and verification record](docs/evidence/release.json)

The structural and drawing checks passed. Real-site release remains blocked by unresolved site inputs. The board and atlas label the 72 × 48 m K1 basis. For a clean Windows handoff, use `git -c core.autocrlf=false clone <repository-url>` so source and evidence files retain their committed line endings during hash checks. See the [P13 preflight record](docs/evidence/P13_package.md) and [export conventions](reference/project_format.md).

The course package stays alongside this repository. Keep the repository-local reference files available in a clean checkout.

## Anıtkabir için yayımlanmış saha verileri

| Konum | Yayımlanmış değer | Kaynak |
| --- | --- | --- |
| Tören Meydanı | **129 × 84,25 m**. Meydanın dört kenarında **üçer basamak**. | [Anıtkabir Komutanlığı](https://www.anitkabir.tsk.tr/02_insaasi/anit_blok_hakkinda.html) |
| Aslanlı Yol | **262,20 m** uzunluk, **12,80 m** genel genişlik. Yolun Tandoğan yönündeki başlangıcında **26 basamak**. | [Anıtkabir Komutanlığı](https://www.anitkabir.tsk.tr/20_ingilizce/02_insaasi/anit_blok_hakkinda.html) · [Kültür ve Turizm Bakanlığı](https://www.ktb.gov.tr/TR-96358/ankara---anitkabir.html) |
| Çankaya yönü, bayrak direği tarafı | Tören Meydanı’na çıkan ana merdivende **28 basamak**. | [Kültür ve Turizm Bakanlığı](https://www.ktb.gov.tr/EN-103960/ankara---anitkabir-ataturks-mausoleum.html) |

Christopher S. Wilson’ın tezindeki Şekil 1.25, Ankara Belediyesi kaynaklı inşa edilmiş yerleşim planını belgeliyor. TBMM yayını Aslanlı Yol’dan meydana geçiş için beş basamak bildiriyor. Komutanlık ise meydanın dört kenarını tarif ediyor. Bu tarifler belirli geçiş noktasında aynı basamak dizisini doğrulamaya yetmiyor. [ODTÜ, Şekil 1.25](https://open.metu.edu.tr/bitstream/handle/11511/17194/index.pdf#page=46) · [TBMM, s. 89](https://cdn.tbmm.gov.tr/TbmmWeb/Yayinlar/Dosya/58493e53-e3ba-4590-9093-9414c81c7e63.pdf#page=89)

Seçilen geçişte **net geçiş genişliği, rıht yüksekliği, boyuna eğim, enine eğim ve baş mesafesi** için doğrulanmış ölçü bulunamadı. Bu değerler için güncel, kotlu ve ölçülendirilmiş plan/kesit veya nokta bazında saha ölçümü gerekiyor. K1’deki **6 m** yaya şeridi ders girdisidir. [Engelsiz Anıtkabir](https://www.anitkabir.tsk.tr/06_hizmetlerimiz/engelsiz_anitkabir.html)

### Aslanlı Yol–Tören Meydanı bağlantısı için ekip notları

| Kontrol | Ekibin bildirdiği değer ve dayanak |
| --- | --- |
| Tek enine ölçüm | Görsel 1’de **13,93 m**. En dar net geçiş genişliği açık. |
| Boyuna yükseklik profili | Google Earth Pro’da **347 m** boyunca **904–905 m** kot aralığı, Görsel 2. Geçiş noktasındaki eğim açık. |
| Enine yükseklik profili | Google Earth Pro’da **112 m** boyunca **902–905 m** kot aralığı, Görsel 3. Geçiş noktasındaki eğim açık. |
| Basamak yüksekliği | **15 cm** — Ekibin bildirdiği saha ölçümü. |
| Baş mesafesi | **Üstü açık** — Ekibin bildirdiği saha gözlemi. |

Ekip, Anıtkabir’e giderek tabloda bildirdiği değerleri metre ve profesyonel ölçüm aletleriyle yerinde kontrol ettiğini bildirdi. Ölçüm föyü ve nokta krokisi henüz eklenmedi. **13,93 m** için tek kesit bildirildi. Bu kesitin en dar nokta olduğu ve geçişteki boyuna ve enine eğim yüzdeleri henüz belgelenmedi. Ekibin saha teyidiyle **15 cm rıht** tasarım varsayımından ekipçe bildirilen saha ölçüsüne güncellendi.
