# P00 setup protocol for Type 14 — Square Layout Studio

Copy the numbered starting frame into your student repository as SETUP_PROMPT.md. Add your own setup paragraph and commit it with prompts/AUTHORSHIP.md. The course package stays in a separate folder. The assistant runs this as a conversation in the student repository.

## 1. Interview with the repository held read-only

Ask one question per reply, then wait. Use the following keys to record the pair's answers. Do not infer a site, person, source, original test or approval from the files. If an input is unresolved, record exactly which claim is blocked.

1. team — who are the two students, and who drives first?
2. tool — which assistant and environment will you use?
3. decision — who uses this tool, what decision can change, and why?
4. site — what is the site ID, which authority is responsible and what permission or access is confirmed?
5. registration — what file or field record fixes horizontal control, Z datum and the independent scale segment?
6. comparison — what do Existing, A and B show? Which quantity and comparison frame stay fixed?
7. edit — identify the real object, parameter, unit, expected geometry and measured view.
8. boundary — what is your own exact boundary, nearby perturbation, expected result and independent way to measure it?
9. rejection — which invalid input do you propose, what behaviour proves refusal and which valid state remains?
10. scope — which verified rule or stated teaching assumption drives the decision? Name source, clause, scope and date where applicable.

The JSON also contains type, set to "14". Summarise the ten answers and the proposed destination paths. Pause for the pair's explicit approval to create P00 files.

## 2. Create the working repository after approval

Run the course-package helper using paths you can resolve. Read its interview field list with:

    python "<course-pack>/02_SETUP/tools/repo_setup.py" --fields

Pass the approved JSON as a temporary file or on standard input with --answers -. First check the destination and original authored commit with:

    python "<course-pack>/02_SETUP/tools/repo_setup.py" --project . --answers <approved-json> --dry-run

Check the paths in the plan. Apply the same inputs after the pair approves the scaffold:

    python "<course-pack>/02_SETUP/tools/repo_setup.py" --project . --answers <approved-json> --apply

The complete setup creates these in the project root:

- AGENTS.md, README.md and .gitignore. If the interview identifies Claude Code, add CLAUDE.md pointing at AGENTS.md.
- context/PLAN.md, SKILLS.md, MEMORY.md and ANTI_AMNESIA.md.
- docs/BRIEF.md, SPEC.md, TEAM.md, HANDCHECK.md and the DECISION.md, RECOVERY.md and AUDIT.md worksheets.
- prompts/00_kickoff.md, P00_scaffold.md, PROMPTS.md and reviewable drafts for all thirteen later phases. Preserve the pair's committed prompts/AUTHORSHIP.md and SETUP_PROMPT.md.
- A reference/ folder with the selected type, K1, site templates, official source index, contract and project-format notes.
- Empty src/, tests/fixtures/, docs/site/, docs/exports/, docs/screenshots/ and docs/evidence/ directories.

The helper reuses identical files and refuses conflicts before writing. Preserve existing student work. Keep calculations, Rust source, dependencies and generated evidence for their own phases. The pair authors the hand checks and reviews the prompts.

## 3. Verify and stop

Check that the expected files exist and compare git diff and git status with the dry run. In context/PLAN.md show P01 as next and later gates as NOT_RUN. Report the authored commit, what was created, any unresolved facts, and the next exact prompt. End after P00; the pair reviews the diff and decides when to start P01.

## Type 14 interview anchors

- Spatial operation: Build a stepped or flat public-ground model with movable event decks, walking bands and trees. Intersect deck footprint and walking band on the same datum.
- Ask the pair about this input: Identify the plaza authority and access scenario. Measure rim step, grade, crossfall, width and headroom where the public route crosses.
- Shared K1: Use a 72 m × 48 m base. A horizontal walkway occupies y = 21–27 m. Set an event patch 24 m × 10 m with its lower y coordinate at 19 m. Expected: Event footprint: 240 m². The patch overlaps the walkway by 6 m depth, or 144 m² across its 24 m width, when entirely across the route horizontally.
- Reject or warn: A patch beyond the site is a flagged draft. An invalid polygon or size must not replace valid geometry.
- Independent physical proof: Change an event deck height from +0.15 to +0.45 m and locate its changed access threshold in section while retaining the horizontal route conflict. The second door and unchanged ground datum stay visible.
- Required technical view: Two square axonometrics and one measured circulation plan or section with event deck and preserved path.


## Proposed project — Anıtkabir Ceremonial Plaza

For Type 14, we propose studying where to place a temporary exhibition
deck in Anıtkabir Ceremonial Plaza, Ankara. The design question is how
to accommodate visitors stopping at the exhibition while keeping a
continuous walking route between two plaza entrances.

Alternative A places the deck near the centre so visitors can approach
it from several directions. Alternative B places the same deck along
the edge to leave more of the central space open. Both alternatives use
the same plaza boundary, entrance pair, walking route and deck footprint.
In the editor, moving the deck will redraw the overlap with the walking
route and report its area in square metres. If the deck only touches
the edge of the route, the overlap is zero.

For the 3D check, we will raise the deck from 0.15 m to 0.45 m at the
same position. A measured section will show the resulting 0.30 m rise
at the deck entrance. The plan will show whether the deck still
overlaps the walking route.

The published plaza dimensions are 129.00 m by 84.25 m. The exhibition
and walking route are proposed for this classroom study. The exact
entrance pair, route width and site levels are pending verification.
The 72 m by 48 m K1 example will be used separately to test the editor.