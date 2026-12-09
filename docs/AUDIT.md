# P12 independent audit

**Status: technical checks passed. Asude K. Çoban selected the test cases and reported the classroom review sufficient. Real-site release BLOCKED.**

## Calculation and workflow

Tested committed model `1d6a8a4c982a548b1bf6a1c822840b68250affe3` from the frozen [K1 project](exports/project.json). Codex ran the pre-audit. No peer selected or witnessed this run. [Observed checks](evidence/P12_review.md)

| Challenge | Observed result |
| --- | --- |
| Does a small penetration count differently from exact contact? | A / event-a at Y = 26.875 m penetrated the 21–27 m band by 0.125 m and overlapped by 3.00 m². At Y = 27.000 m the overlap was zero. B / event-b remained unchanged. |
| Can a changed deck dimension be identified in the selected output? | A at width 18.50 m and height +0.38 m showed 111.00 m² overlap. The PDF dimension measured 74 mm at 1:250 and the XYZ max Z was +0.38 m. Selecting B restored its 96 mm dimension (24 m) and +0.15 m Z range in both selected outputs. |
| What happens to invalid and draft cases? | Width −0.125 m and a duplicated object ID were refused. An A moved 2 mm outside the site was reported as a draft and refused for drawing export. Repeating the valid A project returned 111.00 m². |

## Design claim and source scope

Within the K1 classroom model, B leaves the assumed walking strip unoccupied by the deck footprint. The cut is horizontal, and zero overlap at contact leaves zero buffer for queues, equipment or movement tolerances. The model supports the placement comparison with a common datum and route. It supplies no field evidence about separate accessible approaches, portal clearance, stair geometry, loading or crowd conditions. [Placement decision](DECISION.md)

The Anıtkabir Komutanlığı description identifies the ceremonial plaza as 129 × 84.25 m and describes the Aslanlı Yol approach and stepped access from the flagpole side. It therefore supports identifying the reference plaza and the potential approaches. The K1 teaching rectangle, its entrance locations and the 6 m strip remain assumptions. No coordinate registration or traversal suitability follows from those published dimensions. [Anıtkabir Komutanlığı, Anıt Blok Hakkında](https://www.anitkabir.tsk.tr/02_insaasi/anit_blok_hakkinda.html)

Article 1 of the pedestrian paths and pavements regulation describes the scope for new and qualifying renewed routes under implementation plans and addresses special rules for protected areas. The named site contact is Anıtkabir Komutanlığı. The actual access scenario, authority permission and applicability to this temporary exhibition remain unresolved. The positive-area threshold is a classroom geometry rule. [Resmî Gazete, 7 November 2023, no. 32362](https://www.resmigazete.gov.tr/eskiler/2023/11/20231107-1.htm) · [Site register](site/site.json)

## Release disposition

Keep the real-site release blocked until the entrance pair, access and permission, registered geometry and north, and measured rim step, grade, crossfall, route width and headroom are supported. The reviewer-selected inputs and digital sheet measurement are recorded below. Real-site release still requires field verification. The other team member subsequently reported repeating the P11 workflow. The team subsequently reported measuring 40 mm on the physical P11 A3 print. No code or export repair was required by this pre-audit. The six screenshot slots are present. The separate studio board and release receipt are pending.

## Additional workflow and review handoff

A live check on B showed that shifting the 6 m band 1.25 m toward an unchanged edge deck creates 30.00 m² of overlap. This challenges a design claim that B would remain clear if the route alignment moves. The zero-overlap result depends on the frozen teaching alignment. A zero-width route was refused without displacing the prior drawing. The [B technical sheet](screenshots/P12_selected_b.png) documents the separate height and placement edit.

The independent reviewer has been asked to name their own input change and negative case. Ask them to record the original and changed value, one observed measurement or rejection, and a reason the teaching geometry does or does not support the design claim. The technical replay above remains separately credited to Codex.

Named P12 reviewer: **Asude K. Çoban**.

## Reviewer-selected test

Asude K. Çoban chose the +0.30 m height and −2 m width cases. Codex applied both. The new height matched the section and selected outputs, and the negative width was refused without replacing the previous geometry or measurement. The K1 overlap remained 144.00 m². Asude subsequently reported the classroom review sufficient. [P12 observed results](evidence/P12_review.md)

### Review disposition

Asude K. Çoban selected +0.30 m height and −2 m width, then indicated that the review was sufficient. The P12 review is recorded for the classroom comparison. The frozen B placement has zero plan overlap under the tested alignment. Field access and clearance remain unverified, and real-site release remains blocked.
