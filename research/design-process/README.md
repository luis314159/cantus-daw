# Designing Cantus's screens first: research and a workflow

Round 47, 2026-12-08. The question: how should the drum grid and its cards, the insert panel and input row, the transport section, the arrangement toolbar and a new mixer be designed before they are coded, and how can Claude help do it well? Sources are listed at the end, numbered [n].

## 1. How professional product teams design

- **Tokens first, then components.** Colour, type, spacing, radius, stroke and elevation are named values, and design and code read the same values. A shared format now exists: the W3C Design Tokens Community Group published a stable Format Module (2025.10) [1]. Cantus already has tokens (themes) and a kit, so it is halfway there. What it lacks is a *design-side* copy that a design tool reads.
- **Components with variants and states.** Each control is drawn once with every state (default, hover, pressed, on, disabled, focus, armed or recording) and every size. Screens are built from instances, never redrawn. Figma's MCP tools and Code Connect exist so that "generated code reuses" real components: "Without it, the model is guessing" [2].
- **Diverge, then converge.** In the Double Diamond (Design Council, 2005), each diamond explores widely and then narrows [3]. Ableton's Note team drew three options for each feature, from very simple to very complex, and their seventh rule is "push past the obvious: create several variations" [4]. FabFilter's founders are "often toying with multiple ideas, trying them out to see what works and what doesn't" [5].
- **Critique as a ritual.** Figma's design team runs timed critiques in a set order: context, clarifying questions, feedback, follow-ups. It also runs silent written critiques for remote work and large volume, and the presenter says what kind of feedback is wanted [6].
- **Hand-off and design QA.** The developer reads the style guide and raises gaps before building. Afterwards a design-QA pass puts the build beside the approved frame at the same zoom and logs spacing, type and colour drift as defects. This is separate from visual regression, which compares one build with an earlier build, not with the design [7][8].

## 2. Designing with Claude (December 2026)

**What Anthropic documents**

- **Why Claude's designs look generic.** Without direction, Claude samples the most common choices in its training data. Anthropic calls this *distributional convergence*: "safe design choices … dominate web training data". The fix is explicit art direction on typography, colour, motion and background, plus an instruction to vary choices, because bans alone just move Claude to the next default [9]. The current frontend-design skill adds:
  - a list of the looks AI designs cluster around;
  - a two-pass method: write a compact token plan, check it against the brief for anything generic, then build;
  - "spend your boldness in one place";
  - self-critique from screenshots ("a picture is worth 1000 tokens") [10].
- **Claude Design is now part of Claude.** Since 1 December 2026 it lives in Claude, and the standalone claude.ai/design closes on 14 December [11].
  - The designer who built it suggests asking "for ten options, then remix"; wireframing first; naming fonts, colours or moodboards; and doing the final touches with direct editing, which costs no tokens [12].
  - It imports a design system from a repository and "checks its output against your design system … before you see it". `/design` and `/design-sync` connect it to Claude Code, and export is to PDF, PPTX or HTML [13].
  - It has no image model, so it is not for logos [12].
- **What the Design artifact is, in practice.** Read from its type definition: a canvas of HTML artboards (`.dc.html`) with an index of frames, sticky notes and pages, and an installable design system (`tokens.json`). People with edit rights type over text directly, and Commenter access lets people leave comments. Icons are inline SVG. It is HTML/CSS, not a vector editor, but inline SVG gives exact vector shapes.
- **Claude Code best practice.** Give Claude a check it can run that answers pass or fail, for example "a browser screenshot next to the mockup", and ask for the evidence rather than "all tests pass" [14].

**Design tools Claude can drive**

- **Figma MCP (official).**
  - Read tools: `get_design_context`, `get_variable_defs`, `get_screenshot`, `get_metadata`, and `download_assets`, which exports nodes as SVG or PNG.
  - Write tools: `use_figma`, plus `generate_figma_design` and `html_to_figma` for capture. Comments are readable through `get_comments` [15].
  - The Starter plan and View or Collab seats get **6 tool calls a month**. That is useless here: a paid Dev or Full seat is needed [2].
  - Writing to the canvas is free during the beta and will later be usage-billed [2].
  - The Professional Full seat costs about US$16 a month billed annually, or US$20 monthly, per secondary sources [16].
  - Default output is React with Tailwind, so we would use the geometry, variables and SVG, not the code [2].
- **Penpot MCP (official, open source).** A plugin runs in the browser tab and connects to a local or hosted MCP server. Its tools include `execute_code`, `export_shape` and `import_image`. Claude Code connects with `claude mcp add --transport http penpot …`. The tab must stay awake, and starting read-only is advised [17]. Penpot itself is free.

**Where Claude is weak at visual work**

- **Vision.** Anthropic lists its limits: coordinates are "approximate", counts are approximate, and accuracy drops on images under 200 px [18]. Images over 2 576 px on the long edge (high-resolution tier) are scaled down [18]. So a whole 4K screen is judged at reduced detail: crop it into tiles at 1:1.
- **Layout.** In the Design2Code benchmark, models fell short mostly in "recalling visual elements … and generating correct layout designs" [19].
- **Critique.** In UICrit, few-shot examples and visual prompting raised the quality of LLM design feedback by 55 %, but it "still trails human experts" [20].
- **What these imply.** Claude must be given exact measures and reference pictures. Numbers should do the checking. Taste should be judged by a fresh agent, not the author, and finally by the owner.

## 3. How the best audio software is designed

- **FL Studio** moved its whole GUI, including instruments and effects, to vectors in FL 12 so it scales sharply on high-resolution screens. Image-Line is still converting its older plug-ins to vector [21][22].
- **u-he.** Urs Heckmann advises SVG over PNG ("only by using pure vector graphics are the large spline editors fast and snappy"). On scaling in 10 % steps, he says the best grid is 20×20 px, with 10×10 next best, because elements then land on whole pixels [23][24].
- **FabFilter** aims to break from hardware imitation and "create new ways of interacting with software". Its plug-ins "focus on the task you're performing at that specific moment" [5][25]. It treats resizing as more workspace, not just bigger pixels [26].
- **Ableton** has light, dark and high-contrast themes in Live 12 [27]. Its Note team used three explorations per feature and kept iterating until users valued the minimal look, which one tester first took for a wireframe [4].
- **Bitwig** rewrote its graphics engine to run on the GPU for high-resolution screens [28].
- **Arturia** says Pigments' modulation "required the development team to think long and hard about the user interface" [29]. Arturia moved from fixed plug-in sizes towards sizes that fit any display [30].
- **Native Instruments.** I found no public write-up of its UI process.
- **Bitmap versus vector.** Filmstrip knobs (KnobMan and similar) are prerendered frames: photoreal, but memory-heavy and fixed in resolution. They are kept today mainly for copying a photographed knob, and an odd frame count (127 or 129) is used so the centre notch has its own frame [31]. A painter UI like ours is on the vector side.
- **What makes these UIs read as first-rank.** This is a synthesis of the above plus the plug-in designers MusicRadar quoted [32]:
  - restraint, with one hero area per window (Pro-Q's display);
  - consistent hit targets and a pixel grid that survives scaling;
  - clear states;
  - few typefaces;
  - contrast that holds in every theme;
  - "as few choices as possible but in a powerful way".

## 4. Design-to-code fidelity for a painted UI

1. **Spec, not picture.** Each approved screen ships with:
   - `spec.json`: frame size, and for each element its id, rectangle, radius, stroke, the token names it uses, and its states;
   - `icons/*.svg` on a fixed grid (for example 20 px with 1.5 px strokes, with u-he's whole-pixel rule [24]);
   - a token diff, if any token changes;
   - PNGs at 100 % and 200 % for each state.

   An HTML artboard gives the rectangles through `getBoundingClientRect`, and Figma gives them through `get_metadata` and `download_assets` [15].
2. **Copy vectors, don't retype them.** Convert each SVG into painter paths at build time with an SVG parser crate (check its licence with `xtask notices`), so that a hand-drawn part is the designer's exact curve. Measures become kit constants or tokens; no literal numbers go in views (the existing lints).
3. **Check by numbers first.** Have `shoot` also write a geometry dump: the rectangle the kit drew for each element, by id. A small tool compares it with `spec.json` and passes when every element is within ±0.5 px at 100 % (±1 px at 200 %). This catches what Claude's vision cannot.
4. **Then check by pixels.** Text rendering in egui and in the browser will never match to the pixel. So:
   - mask text boxes and compare everything else with a pixelmatch-style YIQ threshold of 0.1 [33];
   - also score SSIM per tile; above 0.99 usually means no visible change, but SSIM misses small regressions [33];
   - check text separately by its measures: baseline, cap height and width.

   `odiff` is a fast native binary with anti-aliasing detection and ignore regions [34], but a 150-line Rust or Python tool avoids a new dependency.
5. **Show the owner an overlay.** An HTML page with design and build side by side, a 0–100 % opacity slider, a blink toggle, and a heat map of the pixels that differ.

## 5. Recommended workflow for Cantus

**Roles.**
- An art-director agent writes briefs and rubrics.
- Two or three designer agents work in parallel, each with a different art direction.
- A fresh judge agent scores blind and never designs.
- One builder writes the painter code.
- The integrator runs the gates.
- The owner decides.

**Step 0: references (owner, about 1 hour, once).**
- At 100 % and 200 % scale, capture FL Studio's transport, channel rack, mixer, insert panel and arrangement toolbar, plus Ableton, Bitwig and Pro-Q equivalents, at the same window size and with the same content. `cantus-work/fl-research` may already hold some.
- Mark on each capture what he likes. Pictures from him are the strongest compensation for Claude's taste.

**Step 1: design-side system (one agent, 1–2 days).**
- Export Cantus's themes as `tokens.json` (W3C format [1]) and install it in a Design artifact.
- Draw the kit as a component sheet: every button, knob, fader, socket, LED, field and card, in all states, at 100 % and 200 %, and in Slate Lapis plus one light theme.
- Gate D0: the owner approves the sheet. This sheet, not the code, becomes the source of truth for look.

**Step 2: pilot, the transport section and arrangement toolbar.** They are small, seen all the time, and finite in states (play, stop, record, loop, count-in, armed, punch, metronome, hover, pressed, disabled). They also set the icon and button language every other screen reuses.
- 2a. **Brief.** Purpose, content, sizes, every state, the FL reference at the same scale, and the rubric.
- 2b. **Divergence.** Three agents, each with a named direction, produce 3–4 options each at real size (1:1, at the actual window width), including every state. That gives about 10 options, following Parrott's "ten, then remix" [12].
- 2c. **Blind scoring.** A fresh judge scores each option blind on a fixed rubric from 0 to 3 per item:
  - hierarchy and calm;
  - legibility at 100 %;
  - states distinguishable without colour;
  - grid and whole-pixel alignment;
  - consistency with the kit;
  - contrast in every theme (3:1 for non-text, 4.5:1 for text);
  - hit targets at or above the kit's minimum size;
  - no collisions;
  - an FL comparison at the same scale ("which would a pro pick?").

  It crops to 1:1 tiles for anything under 200 px [18].
- 2d. **Owner page.** A local HTML page in the existing preguntas style: large sharp PNGs at 100 % and 200 % beside FL at the same scale, then «Hoy», «Se implementaría» and «Recomiendo» for each question, radio buttons, and a copy-answers button. The Design canvas link goes in for comments and direct tweaks.
- 2e. **Convergence.** A remix of the chosen option, with every state, at 100 % and 200 %, in all themes.
- Gate D1 (before any code):
  - the owner has approved it;
  - the rubric scores at least 2 on every item;
  - spec, SVG icons and tokens are exported;
  - no new literal value outside tokens.
- 2f. **Build.** One builder ports it: SVG to paths, measures to kit constants or tokens, plus the end-to-end test through `assemble`.
- Gate D2 ("done"):
  - geometry within ±0.5 px;
  - the masked pixel diff passes, with SSIM of 0.98 or more per tile;
  - the theme-legibility test is green;
  - the frame budget is unchanged;
  - the owner has seen the overlay page;
  - a judge has compared it with FL at the same scale.
- 2g. **Retrospective.** Note what the rubric missed and add it.

**Order after the pilot.**
1. Drum grid and its cards.
2. Insert panel and input row.
3. Mixer redesign, last: it is the largest and reuses everything before it.

Each screen goes through 2a–2g. Keep at most about 6 design agents per step [the owner's review-cost rule].

**Figma or Penpot?** Not needed for the pilot.
- Use **Figma** if he wants true vector editing, variants and comments in a professional tool. He would need a Professional plan with a Full or Dev seat (about US$12–20 a month), the remote MCP added to Claude Code with `claude mcp add --transport http figma-remote-mcp https://mcp.figma.com/mcp`, and a sign-in through `/mcp` [2][15][16]. The free Starter plan's 6 calls a month are not enough.
- **Penpot** is the free, open alternative. It is SVG-native and fits a free DAW's values, but its MCP is younger and needs the browser tab kept open [17].
- My pick: the Design artifact now, and Penpot only if direct vector editing becomes the bottleneck.

**Where Claude stays weak, and the counter for each.**

| Weakness | Counter |
| --- | --- |
| Taste drifts towards defaults | The owner's references and named directions |
| Imprecise vision | Numeric geometry checks, 1:1 crops |
| Lenient self-judgement | A fresh, blind judge with a rubric; the owner decides |
| Detail lost in big images | Tiles under 2 576 px |
| Slow, uncertain logo and illustration work | A human or the owner's existing marks |

## Sources

1. W3C DTCG, "Design Tokens specification reaches first stable version" — https://w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/ ; format: https://www.designtokens.org/tr/2025.10/
2. Figma MCP server guide (tools, seats, rate limits) — https://github.com/figma/mcp-server-guide (README)
3. Double Diamond — https://en.wikipedia.org/wiki/Double_Diamond_(design_process_model)
4. Figma blog, "Pablo Sánchez's 7 rules for designing the unexpected" (Ableton Note) — https://www.figma.com/blog/pablo-sanchezs-7-rules-for-designing-the-unexpected/
5. MusicRadar, "Meet the programmers: FabFilter" — https://www.musicradar.com/news/tech/meet-the-programmers-fabfilter-574996
6. Figma blog, "How we do design critiques at Figma" — https://www.figma.com/blog/design-critiques-at-figma/
7. Infinum handbook, design implementation checklist — https://infinum.com/handbook/devproc/day-to-day-work/design-implementation-checklist
8. Hypermatic, visual regression testing vs design QA — https://www.hypermatic.com/articles/pixelay-visual-regression-testing-vs-design-qa/
9. Anthropic, "Improving frontend design through Skills" — https://claude.com/resources/articles/improving-frontend-design-through-skills
10. Anthropic frontend-design skill (plugin `frontend-design` 1.1.1, SKILL.md), also in https://github.com/anthropics/skills
11. Claude changelog, "Claude Design has moved into Claude" — https://claude.com/changelog?feature=artifacts
12. Anthropic, "How the product designer who built Claude Design uses it…" — https://claude.com/resources/articles/how-the-product-designer-who-built-claude-design-uses-it-to-explore-ideas-before-building-them
13. Anthropic, "Claude Design now stays on brand for daily work" — https://claude.com/resources/articles/claude-design-stays-on-brand-for-daily-work
14. Claude Code docs, best practices ("Give Claude a check to run") — https://code.claude.com/docs/en/best-practices
15. Figma developer docs, MCP tools and prompts — https://developers.figma.com/docs/figma-mcp-server/tools-and-prompts/ ; code to canvas: https://developers.figma.com/docs/figma-mcp-server/code-to-canvas/
16. Figma pricing (secondary summaries; confirm at https://www.figma.com/pricing/) — https://www.activepieces.com/blog/figma-pricing-2026-plans-seats-and-billing-costs
17. Penpot help, MCP server — https://help.penpot.app/mcp/
18. Claude API docs, Vision (limits, resolution tiers) — https://platform.claude.com/docs/en/build-with-claude/vision
19. Si et al., "Design2Code" — https://arxiv.org/abs/2403.03163
20. Duan et al., "UICrit" (UIST 2024) — https://arxiv.org/abs/2407.08850
21. MusicRadar, FL Studio 12 review — https://www.musicradar.com/reviews/tech/image-line-fl-studio-12-624510
22. Image-Line forum, vectorising older plug-ins — https://forum.image-line.com/viewtopic.php?p=1078513
23. KVR, Zebralette 3 GUI design thread (Urs on SVG) — https://www.kvraudio.com/forum/viewtopic.php?p=8856957
24. KVR, "Creating u-he skins?" (Urs on 20 px grid, 10 % steps) — https://www.kvraudio.com/forum/viewtopic.php?p=8774627
25. FabFilter, About — https://www.fabfilter.com/about
26. FabFilter user forum on resizing — https://prod.fabfilter.com/forum/add-comment/1962
27. Ableton Live 12 release notes — https://www.ableton.com/en/release-notes/live-12/
28. MusicRadar, "10 years Bitwig" — https://www.musicradar.com/news/10-years-bitwig
29. MusicRadar, the story of Arturia Pigments — https://www.musicradar.com/music-tech/soft-synths/we-put-a-lot-of-effort-into-making-sound-design-easy-and-visual-and-year-after-year-we-try-to-emphasise-this-even-more-the-story-of-arturias-pigments-synth-from-early-challenges-to-the-huge-milestone-of-version-6
30. MusicRadar, "How should plugin GUI design account for mixed screen sizes?" — https://musicradar.com/news/tech/how-should-plugin-gui-design-account-for-mixed-screen-sizes-624735
31. JUCE forum, filmstrip frame counts and vector alternatives — https://forum.juce.com/t/whats-the-recommended-specifications-of-a-spritesheet-for-png-knobs/54725 ; https://forum.juce.com/t/i-knobman-still-a-good-custom-ui-option/45177
32. MusicRadar, "Predicting the future evolution of plugin design" — https://www.musicradar.com/music-tech/plugins/the-biggest-driver-right-now-is-people-wanting-everything-fast-predicting-the-future-evolution-of-plugin-design
33. Pixelmatch guide (threshold, limits, SSIM) — https://camoa.github.io/dev-guides/testing/visual-regression/pixelmatch/pixelmatch-limitations/
34. odiff — https://github.com/dmtrkovalenko/odiff
