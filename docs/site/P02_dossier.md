# P02 site dossier — draft, incomplete

**Question:** How does moving the same temporary exhibition deck from near the center to the edge change its overlap with the same proposed route between the selected entrances?

**Student decision:** Use the officially published 129.00 × 84.25 m dimensions as the accepted classroom project dimensions. This acceptance does not establish surveyed corner coordinates, permission, or the suitability of the selected satellite-image boundary.

**Teaching fallback:** Asude reported that the instructor gave permission to use the approximate model for the course. The instructor's name and a written confirmation were not supplied. This reported teaching permission is not represented as site access, imagery reuse permission, or verification of the actual route.

## Sources and access

- [Anıtkabir Komutanlığı, Anıt Blok Hakkında](https://www.anitkabir.tsk.tr/02_insaasi/anit_blok_hakkinda.html), accessed 2026-12-09: the page publishes the plaza dimensions as 129 × 84.25 m and describes access from Aslanlı Yol and the flagpole-side stairs. It does not provide this project's registered drawing or its route measurements.
- The same source describes the ceremonial plaza at the end of the Lions' Road as surrounded by subsidiary buildings and columns; it does not identify dimensioned corner endpoints. The points marked in the QGIS screenshot therefore remain an exploratory interpretation, not verified official endpoints.
- [SAİT71, Plan of Anıtkabir](https://commons.wikimedia.org/wiki/File:Plan_of_An%C4%B1tkabir.svg), CC BY-SA 4.0: the source legend identifies 5 as Aslanlı Yol, 9 as Zafer Kulesi, 12 as the flagpole, and 13 as Misak-ı Millî Kulesi. This is a reference for identifying features, not a verified dimensioned control drawing.
- [Ankara Metropolitan Municipality City Guide](https://s.ankara.bel.tr/files/2024/12/23/ccef1b275bd35bf0350af528ef58079e.pdf), PDF page 19, supplied as an additional aerial-photo reference. Visual comparison with QGIS and image reproduction rights remain pending; the guide's availability does not establish permission to reuse its imagery.
- The points marked in the QGIS screenshots are **approximate corners selected from satellite imagery**. A dimensioned plan verifying which endpoints correspond to 129.00 × 84.25 m remains pending.
- [Yandex Maps, Anıtkabir Tören Alanı](https://yandex.com.tr/maps/11503/ankara/geo/anitkabir_toren_alani/6391529351/), accessed 2026-12-09: approximate point 39.924989 N, 32.836864 E. This is not a surveyed control point.
- Source reuse rights, a local permitted source extract with SHA-256, on-site measurement and special access/measurement permission: **pending**. The identified contact is Anıtkabir Komutanlığı; approval has not been claimed.

## Registration and scale

The proposed local X axis follows the plaza's long side and Y its short side, in metres; their exact origin, direction, north bearing, source CRS and geographic-to-local transformation are **pending**. The local deck-location paving is the proposed Z = 0.00 m; absolute elevation and actual paving slope are **pending**.

The published 129.00 m long side is the proposed anchor. The separate 84.25 m short side is the proposed independent scale check. No validated full-plaza drawing/base is available in this dossier: model lengths, residuals and final tolerance are **pending**. These two published dimensions are not two independent field surveys.

### Önceden belirlenen keşif toleransı — 2026-12-09

Altlık incelenip kısa kenar ölçülmeden önce, bu masa başı karşılaştırma için kısa kenardaki mutlak fark eşiği **±2,00 m** olarak önerildi. Yaklaşık %2,4'lük bu eşik, çevrim içi vektör çiziminde döşeme sınırının seçimi ve çizim genelleştirmesindeki belirsizliği fark etmek için kullanılan geçici bir tarama ölçütüdür; doğrulanmış bir harita hassasiyeti veya saha ölçüm toleransı değildir. Sınırların neyi temsil ettiği ve kaynak doğruluğu bilinmeden eşik içindeki sonuç saha geometrisinin doğruluğunu kanıtlamaz. Sonuç eşiği aşarsa altlık kalibrasyon kontrolünü geçemez; eşik içinde olsa bile kullanım hakkı, koordinat kaydı ve uygunluk ayrıca incelenir. Kesin tolerans ve gerekçesi **pending**.

### Açık harita adayı — ölçüm için uygunluğu pending

[OpenStreetMap way 397556876](https://www.openstreetmap.org/way/397556876), tören meydanı kategorisine bağlanan bir yaya alanı çokgenidir. [İndirilen ham XML](osm_way_397556876.xml), 2026-12-09; SHA-256 `cb99cf4487438d0c3cd32d538c6511a70754be9bbfacd83e85d72391912b5b89`. © OpenStreetMap katkıcıları; veri [ODbL](https://www.openstreetmap.org/copyright) kapsamındadır. Koordinatlar coğrafi enlem/boylam içerir; yerel eksene göre kuzey açısı ve dönüşüm henüz hesaplanıp doğrulanmadı.

Bu çokgenin ardışık kenarları yaklaşık 80,63; 48,49; 80,53 ve 46,81 m'dir (yerel yaklaşık derece-metre dönüşümü, ön inceleme). Etiketleri ve bu boyutlar, bu nesnenin yayımlanan 129 × 84,25 m tam meydan sınırı olduğunu doğrulamaya yeterli değildir. Bu nedenle 80,63 m'lik kenarı 129 m'ye eşitlemek ve diğer kenarı gerçek meydanın kısa kenarı saymak doğru olmaz. **129,00 m ile kalibrasyon, 84,25 m bağımsız ölçüm ve fark: NOT_RUN / pending.** Yakındaki diğer çokgenler de tam döşeme sınırı olarak doğrulanmamıştır. Kaynak verisi ölçülmüş kadastro veya saha rölevesi değildir.

Ek olarak [izindeyiz yerleşim planı](https://izindeyiz.com.tr/en/anitkabir/) kuzeyin yukarı olduğunu ve yapı konumlarında OSM kullandığını söylüyor; ancak çizimin ilgili döşeme sınırını ve ölçü doğruluğunu bağımsız doğrulamadık. Bu plan henüz kalibrasyon altlığı olarak kabul edilmedi.

### ABB Kent Rehberi adayı

[ABB Kent Rehberi](https://kentrehberi.ankara.bel.tr/) için [belediyenin proje açıklaması](https://cbsbaskent.ankara.bel.tr/projeler/ankara-kent-rehberi) 2B/3B görünüm ve farklı harita altlıkları bulunduğunu belirtir. [ABB katalog kaydı](https://cbsbaskent.ankara.bel.tr/acik-veri/ankara-kent-rehberi-hizmeti), kaynağı CBS Şube Müdürlüğü olan çevrim içi bir hizmetten söz eder; indirilebilir ham veri veya belirli bir açık lisans vaat etmez. 2B katmanın veri sağlayıcısı, doğruluğu, görselin yeniden kullanım koşulları ve meydan sınırının köşeleri **pending**. İnteraktif harita henüz görüntülenemedi; kalibrasyon, kısa kenar ölçümü ve fark **NOT_RUN**. Önceden kaydedilen ±2,00 m keşif eşiği ölçümden önce geçerlidir.

### QGIS / Google Satellite — kullanıcının ön ölçümü

2026-12-09 tarihinde kullanıcı QGIS'te Google Satellite altlığı üzerinde dört köşeyi seçti; ekranda proje CRS'si EPSG:3857 ve ölçüm modu elipsoidal görünüyordu. Paylaşılan ölçüm görüntüsündeki komşu kenarlar 125,469 m ve 81,113 m'dir. Diğer iki kenar 124,933 m ve 80,900 m olarak görüntülendi. Kaynak Google uydu görüntüsüdür; ABB'nin kendi ölçüm verisi olduğu iddia edilmez. Görüntünün yeniden kullanım koşulları ve seçilen sınırın resmî 129 × 84,25 m tanımıyla örtüşmesi **pending**.

Yalnızca aritmetik ön kontrol: 129,00 / 125,469 ≈ 1,02814; 81,113 × bu katsayı ≈ **83,40 m**; 84,25 m'ye göre fark ≈ **−0,85 m**. Mutlak fark, önceden belirlenen geçici ±2,00 m tarama eşiği içindedir. Bu hesap, altlığın gerçekten ölçeklendirildiği veya gerçek saha ölçümünün doğrulandığı anlamına gelmez. Kullanıcının [ölçüm ekran görüntüsü](../evidence/P02_olcum.png) kaydedildi. QGIS proje dosyası ve kalıcı kayıtlı ölçüm geometrisi **pending**; doğrulanmış kalibrasyon ve site gate **NOT_RUN/BLOCKED**.

Kullanıcı daha sonra köşeleri sırasıyla sol alt, sol üst, sağ üst ve sağ alt olarak tarif etti; dört QGIS Bearing ekranında sırasıyla 28.529953°E, 96.364514°W, 80.038683°W ve 68.766688°W göründü. Ekranlar her açı için başlangıç ve bitiş noktalarını veya kullanılan yön tanımını göstermediğinden bu değerler şimdilik yerel eksenin kuzey açısı olarak yorumlanamaz. Önceki P02_kuzey_olcek.png ölçüm tablosunun ilk iki EPSG:3857 noktası (3655290.618, 4855038.810) ve (3655422.731, 4855143.235) arasındaki doğrultu, kuzeyden saat yönünde yaklaşık 51.68°'dir (atan2(ΔE, ΔN)). Bu sadece seçili iki nokta arasındaki tahmini doğrultudur; yerel +X yönünün ve north_deg alanının açı kuralının doğrulanması ayrıca gerekir.

Son paylaşılan QGIS görüntüsünde komşu kenarlar 129,125 m ve 83,442 m'dir. Aritmetik ölçekte 83,442 × 129 / 129,125 = **83,36 m**; 84,25 m'ye göre fark **−0,89 m** olup önceden belirtilen ±2,00 m keşif eşiğinin içindedir. Değerler `site.json` içindeki `preliminary_qgis` alanına aktarılmıştır. Bunlar kayıtlı ve ölçeklendirilmiş bir model dosyası ya da resmî köşe kontrolü yerine geçmez.

Kullanıcı, Bearing sonuçlarını köşelere sırayla tek tek tıklayarak aldığını açıkladı; bunlar bir kenarın iki uçlu doğrultusu olarak kullanılmadı. Sonraki yaklaşık modelde EPSG:3857 nokta koordinatları EPSG:32636'ya çevrildi; ilk noktadan ikinciye +X, buna saat yönünde dik yön +Y seçildi. Bu yerel tanımla kuzeyin +X'ten saat yönündeki açısı yaklaşık **308,11°**'dir. Önceki 308,32° hesabı EPSG:3857 gridine dayanıyordu; yeni değer UTM gridinden türetilmiştir. Bu yaklaşık yönlendirme resmî röleve değildir.

Kullanıcının QGIS ekranındaki dört nokta kullanılarak [yaklaşık yerel model](preliminary_local_model.json) oluşturuldu. İlk kenar 129,00 m'ye ölçeklendi; bitişik kenar **83,36 m**, 84,25 m'den farkı **−0,89 m** çıktı. İlk kenarın ±0,01 m sınırı sadece ölçekleme işleminin sayısal kapanış kontrolüdür; kısa kenar için önceden belirtilen ±2,00 m keşif eşiği kullanıldı. Köşeler bağımsız saha rölevesi değildir; görüntü kullanım hakları ve gerçek sınır doğrulaması açık kalır.

## Existing / A / B comparison, schematic only

Use one registered boundary, camera, entry pair, route and route width; no positions or route width are yet measured. Existing has no deck; A puts the same deck near the center; B puts it near the edge. The sketches and actual A/B overlap areas are **pending** until the base and geometry are defined. Deck X/Y controls translate its footprint; the separate +0.15 m to +0.45 m height edit is referenced to local paving and should produce a 0.30 m threshold change without changing plan overlap. Section location and both entrances need verification.

Conceptual comparison only, not a measured or georeferenced site plan:

```text
Existing                 A: center               B: edge
+----------------+       +----------------+       +----------------+
| entrance 1     |       | entrance 1     |       | entrance 1     |
|   route ...    |       | route [deck]   |       | route ...     |
|     entrance 2 |       |     entrance 2 |       | [deck]        2|
+----------------+       +----------------+       +----------------+
```

The route above is a conceptual placeholder, not a claim that either deck intersects it. The A/B quantities and site dimensions are not inferred from the sketch. In the 3D check, both +0.15 m and +0.45 m refer to the same proposed local ground Z=0.00 m, giving 0.30 m difference; the unchanged second entrance and actual access section remain to be identified.

## Rules and outstanding site evidence

The [original 2023 regulation, Article 1](https://resmigazete.gov.tr/eskiler/2023/11/20231107-1.htm), describes its scope and mentions protected areas. Current consolidated wording, whether it applies to this temporary exhibition and which authority and site-specific provisions govern it remain **pending**. Do not infer a regulatory minimum from the classroom overlap rule. Rim step, longitudinal grade, crossfall, route width, headroom, entrances and route alignment are **pending**.

The course Type 14 classroom assumption is positive-area intersection = warning; edge contact alone = zero area and no warning. It is not proof of accessible or approved passage.
