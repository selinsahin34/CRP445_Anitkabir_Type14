# Approved Type 14 interview

Recorded from the pair before P00 wrote the repository scaffold. Verify unknown site inputs and keep the original statements traceable when they change.

### Two-digit type number

14

### Names or course-approved identifiers and who drives first

Selin Şahin and Asude Kçoban; Selin drives first. Asude contribution: pending input from Asude.

### IDE, CLI or desktop assistant

ChatGPT and Codex in VS Code.

### Designer, decision and one short reason

The team designing a temporary exhibition for Anıtkabir Ceremonial Plaza compares a center and an edge placement of the same deck, preferring the one that occupies less of the walking band between two entrances.

### Site ID, authority and status of access and evidence

ANK-ANITKABIR-TOREN, Anıtkabir Ceremonial Plaza, Ankara. Named contact authority: Anıtkabir Komutanlığı. Online access to published measurements; on-site measurements, special site access and measurement permission pending. Rim step, grade, crossfall, route width and headroom measurements pending.

### Source, CRS or local frame, vertical datum and independent control

Approximate Yandex location 39.924989 N, 32.836864 E (https://yandex.com.tr/maps/11503/ankara/geo/anitkabir_toren_alani/6391529351/). Local X along long side and Y along short side. Scale base using published 129.00 m length and independently check the 84.25 m width without rescaling; base measurement and difference pending. Source: https://www.anitkabir.tsk.tr/02_insaasi/anit_blok_hakkinda.html. Local paving at deck is Z=0.00 m; absolute elevation and existing slope pending verification.

### Existing condition, two alternatives and a held quantity

Existing: 129.00 x 84.25 m plaza without deck; A: deck near center; B: same deck at edge. Select Lion Road entrance and flagpole-side stairs, with a walking band between them. Hold deck dimensions and height, site boundary, entrances, band route and width, scale, frame and view fixed. Compare deck-band overlap in m²; Existing=0 m². Exact entrance pair and route width and alignment await site verification.

### Object ID, parameter, unit, visible consequence and diagnostic view

Temporary exhibition deck: change local X and Y coordinates of one corner in meters, translating the entire footprint without resizing; recalculate overlap and show position and hatched overlap in m² on a measured circulation plan. Separately hold location fixed and change height from +0.15 to +0.45 m above local paving Z=0.00; measured section shows 0.30 m rise at access, with plan overlap unchanged.

### Pair-authored exact boundary, perturbation and expected behaviour

Pair-authored test: an 8.00 m deck edge parallel to the straight walking-band edge. Exact outside edge contact along 8.00 m: overlap 0.00 m², warning off. Move 0.05 m inward: expected overlap 0.40 m², warning on. Move 0.05 m outward from contact: 0.05 m gap, overlap 0.00 m², warning off. Independently reconstruct in AutoCAD and use AREA on the intersection rectangle; compare with hand calculation and Rust editor. Tests pending.

### Pair-authored invalid input and which state is preserved

Set the 8.00 m deck edge to -1.00 m and press Apply. Expect refusal and message: Platformun kenar uzunluğu 0 m’den büyük olmalıdır. Preserve the prior valid 8.00 m edge, 0.05 m penetration and 0.40 m² overlap, including after save and reopen. Test pending.

### One applicable site rule or explicit classroom assumption and scope

Classroom assumption based on CRP445 course package 01_CHOOSE_TYPE/CRP445_Design_Types_Assignment.md, Type 14 – Square Layout Studio, Boundary, Measured acceptance and Comparison, accessed 9 December 2026: warn when deck footprint and defined walking band share positive plan area; edge contact alone gives zero area and no warning. Compare equal deck and band; prefer less overlap, equal if both zero. Yaya Yolları ve Kaldırımların Tasarım Kuralları Hakkında Yönetmelik Article 1, Official Gazette 32362, 7 November 2023: applicability to this temporary exhibition pending verification; not the basis for the zero-area threshold.
