export const meta = {
  name: 'pigment-release-0-6',
  description: 'Prepare Pigment 0.6.0 for release: a bug hunt by area over the 0.6 ports with the docs and parity pass, fixes with tests, then a final review that makes the release ready to publish',
  phases: [
    { title: 'Hunt', detail: 'read-only bug finders by area, and the docs and parity writer' },
    { title: 'Fix', detail: 'one engineer per area, in order of severity: reproduce with a test, fix, push' },
    { title: 'Review', detail: 'the last checks, the docs against the code, the version and the release workflow' },
  ],
}

// Restartable: args.steps lists the steps still to run (default: all), args.areas the areas the
// fix step works through and in what order (default: by severity found), args.huntAreas the areas
// to hunt (default: all), args.skipDocs skips the docs writer, args.base is the branch head when
// the hunt started, and args.notes maps a step id ('hunt-<area>', 'docs', 'fix-<area>', 'review')
// to a continuation note. The findings are also written to planpc/build/hunt06-<area>.json, so a
// restarted fix step reads them from there.
const SCR = '/tmp/claude-0/-home-user-claude/02aa60de-818c-5d38-b2f3-33055ac112a1/scratchpad'
const B = `${SCR}/planpc/build`
const BRIEF = `${SCR}/planpc/PORTS.md`
const A = args || {}
const STEPS = A.steps || ['hunt', 'fix', 'review']
const NOTES = A.notes || {}
const BASE = A.base || '01516e22'
const note = (id) => (NOTES[id] ? `\n\n${NOTES[id]}` : '')
const notes = (ids) => ids.map((p) => `PKG-port-${p}.md`).join(', ')

const AREAS = [
  { id: 'adjust', title: 'group A, the adjustments', scope: 'adjustment presets (files, the built-in lists, the Adjustments panel presets and the hover preview), Auto Color Correction Options and Auto in Curves and Brightness/Contrast with the eyedropper targets, the Curves display options and Show Clipping, the on-image tools and eyedroppers of Hue/Saturation, Black & White, Curves and Exposure, the new adjustment kinds (Color and Vibrance, Clarity and Dehaze, Grain) on the CPU and the GPU, HDR Toning methods, Match Color statistics, the Replace Color preview, the solid fill in Properties; as adjustment layers, as direct adjustments and as smart filters, and in PSD and .pigment', notes: notes(['A1', 'A2', 'A3', 'A4', 'A5', 'A6', 'A7', 'review-A']) },
  { id: 'presets', title: 'group P, the presets', scope: 'the Preset Manager for every kind, Export/Import Presets (.pcpresets), tool presets in .tpl files (Pigment\'s, the JavaScript app\'s and Photoshop\'s), noise gradients (the Gradient Editor, fills, layer styles, PSD ClNs, .grd), and Migrate Presets from Pigment 0.4\'s settings folder; hostile and damaged preset files of every kind', notes: notes(['P1a', 'P1b', 'P2', 'P3', 'P4', 'review-P']) },
  { id: 'formats', title: 'group FU, the formats and panels', scope: 'File Info (its tabs, rating, IPTC, GPS, Camera Data; XMP and IPTC-IIM read and write), Targa variants, GIF in Export As, the Color Lookup Table formats (.3dl, .csp, .icc, copyright, size), AVIF open, the Info panel\'s readout modes and 16- and 32-bit values, Default Actions and Insert Conditional, the pen-tablet work (Windows Ink tilt and rotation, the tip turning with the pen, the stylus wheel), Select Similar Layers, and the operating system\'s recent documents on Windows, macOS and Linux. One known defect to report as a major finding with its fix, since honouring the person\'s privacy setting is plainly right: Linux recent documents ignore GNOME\'s remember-recent-files switch (org.gnome.desktop.privacy remember-recent-files; read it without a hard dependency, and when it is off add nothing), and the atomic write replaces a symlinked recently-used.xbel instead of writing through the link', notes: notes(['F1', 'F2', 'F3', 'U1', 'U2', 'U3', 'U4', 'review-FU']) },
  { id: 'type', title: 'group BT, the typography', scope: 'the new type model fields and their engine keys, PSD EngineData and the legacy importer mapping, the layout (No Break, whole-pixel advances, System Layout), the paragraph composers and hyphenation, the justification tiers and hanging punctuation, bulleted and numbered lists, formatted copy and paste and Paste Without Formatting, the Paragraph Text Size dialog, Manage Missing Fonts, and spelling in each run\'s language with the dictionaries folder. One known defect to report as a major finding with its fix: when the composer\'s greedy fallback breaks a hyphenatable word, it can break it mid-letter with no hyphen (reshape without BreakAll first; PKG-port-review-BT.md has the detail)', notes: notes(['B1', 'B2', 'B3', 'B4', 'B5', 'B6', 'B7', 'B8', 'review-BT']) },
  { id: 'filters', title: 'group BR1, the filters and guides', scope: 'Smart Guides equal spacing and distance labels while moving, the Blur Gallery\'s Effects, Motion Effects and Noise, Path Blur\'s curved paths, End Point Speed, blur shapes, Centered Blur and Rear Sync Flash and the paths on the canvas, the Lens Correction workspace and Fix Green/Magenta Fringe, and Shake Reduction; as direct filters and as smart filters, at every depth and colour mode, with cancellation and the working-memory budget', notes: notes(['B9', 'B10', 'B11', 'B12', 'B13', 'review-BR1']) },
  { id: 'select', title: 'group BR2, the selection, shapes, brushes and fills', scope: 'Focus Area (its views, Auto range and noise, Soften Edge, Output To, Select and Mask…) and Select and Mask\'s Object Aware refine mode, Object Selection\'s Rectangle and Lasso modes and Object Subtract, shape pattern fills and strokes (the Pattern tab, Shape Properties, PSD and .pigment) and polygon Smooth Corners and Smooth Star Indents, the Adjustment Brush and the brush leash preferences, and Scripted Patterns in the Fill dialog', notes: notes(['B14', 'B16', 'B15', 'B17', 'B18', 'review-BR2']) },
  { id: 'cross', title: 'where the 0.6 features meet each other and the rest of the editor', scope: 'the features of groups A, P, FU, BT, BR1 and BR2 used together and with the rest of Pigment: 16- and 32-bit documents; Grayscale, CMYK, Lab, Indexed, Duotone and Bitmap modes; smart objects and smart filters (re-editing, stacking, PSD save); layer and vector masks; artboards; history (one step per action, Undo and Redo exact); Actions (recording, playback, .atn import and export of the new commands); batch and scripts; the control channel and MCP tools (agents can call every new command: are their params validated, can a hostile call crash or hang the app?); several open documents and closing or switching one while a job runs; autosave and crash recovery of documents that use the new features; PSD and .pigment save and open of every new feature; the importer of Pigment 0.1–0.4 documents for the features 0.6 ported; the web build (wasm) and what it must hide', notes: 'PKG-port-review-A.md, PKG-port-review-P.md, PKG-port-review-FU.md, PKG-port-review-BT.md, PKG-port-review-BR1.md and PKG-port-review-BR2.md' },
  { id: 'release', title: 'the upgrade from 0.5.0, the packages and the release', scope: 'what a person meets when they install Pigment 0.6.0 over 0.5.0: the version line and About box; settings and preferences written by 0.5.0 read by 0.6.0 without loss (config.toml with the new keys missing, the presets, the tool presets, the actions, the recent files); the new folders and files 0.6 adds (the dictionaries folder, the legacy presets migration, the operating system\'s recent documents) and that nothing is shared with an installed PhotoCraft; any network request made without the person asking; the file associations, MIME types and icons on Windows (WiX), macOS (Info.plist, UTIs) and Linux (desktop entry, metainfo, shared-mime-info) for the formats 0.6 added (AVIF open, .tpl, .pcpresets); packaging/; scripts/pigment-rebrand.py; .github/workflows/pigment-ci.yml and pigment-release.yml, which will publish 0.6.0 (its version job, tags, notes from docs/RELEASE-NOTES-0.6.0.md, checksums, prerelease false as for 0.5.0)', notes: 'pigment/docs/FORK.md and REL-review.md (the 0.5.0 release review)' },
]
const byId = Object.fromEntries(AREAS.map((a) => [a.id, a]))

const FINDINGS_SCHEMA = {
  type: 'object',
  properties: {
    findings: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string' },
          severity: { type: 'string', enum: ['blocker', 'major', 'minor'] },
          where: { type: 'string' },
          issue: { type: 'string' },
          scenario: { type: 'string' },
          test: { type: 'string' },
          fix: { type: 'string' },
        },
        required: ['id', 'severity', 'where', 'issue', 'scenario', 'test', 'fix'],
      },
    },
    checked: { type: 'string' },
  },
  required: ['findings', 'checked'],
}
const DOCS_SCHEMA = {
  type: 'object',
  properties: {
    summary: { type: 'string' },
    commits: { type: 'array', items: { type: 'string' } },
    sample: { type: 'string' },
    notDone: { type: 'array', items: { type: 'string' } },
  },
  required: ['summary', 'commits', 'sample', 'notDone'],
}
const FIX_SCHEMA = {
  type: 'object',
  properties: {
    results: {
      type: 'array',
      items: {
        type: 'object',
        properties: { id: { type: 'string' }, reproduced: { type: 'boolean' }, fixed: { type: 'boolean' }, commit: { type: 'string' }, why: { type: 'string' } },
        required: ['id', 'reproduced', 'fixed', 'commit', 'why'],
      },
    },
    checks: { type: 'string' },
    commits: { type: 'array', items: { type: 'string' } },
  },
  required: ['results', 'checks', 'commits'],
}
const REVIEW_SCHEMA = {
  type: 'object',
  properties: {
    verdict: { type: 'string', enum: ['go', 'no-go'] },
    reasons: { type: 'string' },
    checks: { type: 'string' },
    commits: { type: 'array', items: { type: 'string' } },
    leftFor07: { type: 'array', items: { type: 'string' } },
  },
  required: ['verdict', 'reasons', 'checks', 'commits', 'leftFor07'],
}

const APP = `Pigment is the Rust app in /home/user/claude/pigment, on branch claude/pigment-photocraft: PhotoCraft (upstream 057297b; the version line reads "Pigment 0.5.0 (based on PhotoCraft 0.23.1+057297b)") rebranded as Pigment, plus Pigment's generative AI, its importer of the documents Pigment 0.1–0.4 (the JavaScript app) wrote, and, new for 0.6.0, about forty packages that port the JavaScript Pigment's extra features in six groups (A adjustments, P presets, FU formats and panels, BT typography, BR1 filters and guides, BR2 selection, shapes, brushes and fills). They are the commits after 03ccb71 (\`git log --oneline 03ccb71..HEAD\`). The brief is ${BRIEF}; the specs are ${SCR}/planpc/ports/PORTS-A.md and PORTS-B.md, adjusted by ${SCR}/planpc/ports/REBASE-<group>.md; each package's notes are ${B}/PKG-port-<package>.md and each group's review is ${B}/PKG-port-review-<group>.md. pigment/docs/FORK.md lists what Pigment added and every hook into an upstream file. Pigment 0.5.0 was released on Nov 19 (tag pigment-v0.5.0).`
const NO_CARGO = 'Do not run cargo: other engineers build here, one build at a time on four CPUs. You may read, grep, use git, run python3, and run the binaries already built in pigment/target/debug (with TMPDIR=/dev/shm/pt).'

function hunt(a) {
  return agent(`You hunt for bugs before Pigment 0.6.0 is released. ${APP}

Your area: **${a.title}**: ${a.scope}.

Read FORK.md, then the notes for your area in ${B}/ (${a.notes}): they say what was built and tested, and what was left open on purpose (each group review's "Not fixed" list, each package's "rows not done"). Don't report those again unless you judge one must block the release, and then say why. Items blocked on a craft-libs change are the project owner's decision: don't report them.

Find real defects that a person, a hostile or damaged file, a recorded action, a script or an agent can hit: crashes and panics, hangs, data loss, wrong pixels, an edit that Undo can't undo exactly or that takes more than one History step, a file that opens wrong, not at all, or loses data when saved and opened again (PSD, .pigment, .atn, .tpl, .pcpresets, .grd, the LUT formats, Targa, GIF, AVIF), a setting that is lost, a command that accepts a value it should refuse. Trace each suspicion from a real entry point (a menu item, a tool, a dialog, a command, a file, an action, an agent's call) to the failure in the code. ${NO_CARGO}

Report only what you can state concretely: where (file:line), what goes wrong, the scenario (inputs and steps, then the wrong result), how a test would show it, and the fix you propose, with a severity: blocker (must not ship), major (should be fixed for 0.6.0) or minor. Leave out style, naming and suspicions you could not trace. Write your findings, as the JSON you return, to ${B}/hunt06-${a.id}.json (the engineer who fixes them reads that file). Return the schema; in 'checked', say what you examined and found sound.${note('hunt-' + a.id)}`, { label: `hunt:${a.id}`, phase: 'Hunt', schema: FINDINGS_SCHEMA, effort: 'high' })
}

function docs() {
  return agent(`You prepare the documents for the release of Pigment 0.6.0. ${APP}

1. **Parity page.** Bring pigment/docs/parity/README.md up to date for 0.6.0. The packages marked their rows "Done in 0.6" as they went; check every such row against the code (the package's notes say what was built and what was not) and correct any that claim too much, including rows 21 to 26, which group P's review asked to check. Update the table per area and the counts, the list of entries where the JavaScript app was ahead with their status in 0.6.0, and what is still missing or blocked on a craft-libs change (the project owner's decision; the packages' notes list each request under "For the project's owner"). Check a sample of at least 40 rows spread over the areas against the Rust tree and say how many agreed.
2. **docs/RELEASE-NOTES-0.6.0.md** (new; the release workflow publishes it as the release's notes), **README.md and the user guide (docs/user/)**: written for a person who uses the app. What 0.6.0 adds, group by group, in the words of the menus and panels; what changed from 0.5.0; honest known issues (the open lists in the group reviews ${B}/PKG-port-review-*.md, the craft-libs-blocked parts, the type settings in PSD built without a Photoshop-written sample, the pen-tablet work not confirmed on hardware, nothing tried against live AI accounts, the builds not code-signed); a link to the parity page. Keep the 0.5.0 notes file as it is. Don't add a "## Downloads" section: the release workflow writes it. Use the user guide's existing structure; add a page or a section only where a new feature has none.
3. **docs/FORK.md**: record that upstream PhotoCraft moved on after 057297b (main at cf0753a on Nov 29: 17,282 commits, 2,113 files changed, +149,877 and −34,200 lines), that it was not merged for 0.6.0, and that the merge is planned as its own step after the release, as it was after 0.5.0.

Commit documentation only, with the two trailer lines in ${BRIEF} (section "Commits"), and push. ${NO_CARGO} Before you commit, run \`python3 pigment/scripts/pigment-rebrand.py --check\` and \`bash pigment/packaging/linux/package-docs-test.sh\` (from pigment/); neither needs cargo. Write ${B}/REL06-docs.md. Return the schema; in 'sample', the rows you checked and the result.${note('docs')}`, { label: 'docs', phase: 'Hunt', schema: DOCS_SCHEMA, effort: 'high' })
}

function fix(a, findings) {
  const inline = findings ? `\nThe findings, as the hunt returned them:\n${JSON.stringify(findings)}\n` : ''
  return agent(`You fix the defects found in **${a.title}** before Pigment 0.6.0 ships. ${APP}

Read the rules in ${BRIEF} (section "Rules for every package"): one cargo process at a time with -j 4 and CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0; the test environment; every nextest run with --lib --bins --tests; the disk; fmt, clippy -D warnings and the rebrand check; small hooks listed in FORK.md; commits with the two trailer lines, each pushed at once; snapshots. They all apply to you.

The findings are in ${B}/hunt06-${a.id}.json.${inline}
Earlier fixers' notes are ${B}/FIX06-*.md, if any: skip what they already fixed.

Before you start, look at Pigment CI on the branch (\`gh run list --branch claude/pigment-photocraft -L 4\`). If the newest finished run is red, find out why (\`gh run view <id> --log-failed\`) and fix that first, in its own commit.

Take the findings in order of severity. For each:
1. **Reproduce it first**: a test that fails on the current code (where no test can reach it, a demonstration you record). A finding you can't reproduce is not a defect: drop it and say why.
2. **Fix it** in the smallest correct way, keep the test, and check that it passes and that the tests of the crate still pass. If you added or changed an engine command, run the panic hunt.
3. Commit the fix with its test (one commit per finding, or per closely related group) and push at once.
Blockers and majors must be fixed. Fix a minor when the fix is small and safe; otherwise record it for 0.7.

Write ${B}/FIX06-${a.id}.md: each finding, reproduced or not, fixed or not, its commit, and why. Return the schema. When your work is pushed, return: don't wait for CI on your last push; the next engineer checks it first.${note('fix-' + a.id)}`, { label: `fix:${a.id}`, phase: 'Fix', schema: FIX_SCHEMA, effort: 'high' })
}

function review() {
  return agent(`You are the last engineer before Pigment 0.6.0 is published. ${APP} Read the rules in ${BRIEF} (section "Rules for every package"); they apply to you.

1. **CI.** Look at the newest runs on the branch (\`gh run list --branch claude/pigment-photocraft -L 6\`; \`gh run view <id> --log-failed\`). Fix what is red, in its own commit.
2. **The version.** Set pigment/Cargo.toml's [workspace.package] version to 0.6.0 and update Cargo.lock to match with cargo's own tooling (the workspace members' versions only; no dependency may change). The version line must read "Pigment 0.6.0 (based on PhotoCraft 0.23.1+057297b)". docs/RELEASE-NOTES-0.6.0.md and the metainfo release entry (packaging/linux/*.metainfo.xml.in) agree with it. Where a file carries a release date, use today's date. Search the tree for other places that name 0.5.0 as the current version (the About box, packaging, docs, tests that pin the version line) and update the ones that mean the current version.
3. **Checks on the head**, one cargo process at a time: \`cargo fmt --all -- --check\`; \`cargo clippy --workspace --all-targets --locked --features heif -- -D warnings\`; \`python3 scripts/pigment-rebrand.py --check\`; \`cargo xtask layers\`, \`panel-commands\` and \`scorecard --check\`; \`cargo test -p xtask\`; the tests of every crate changed since the hunt began (\`git diff --stat ${BASE}..HEAD\`), with nextest and --lib --bins --tests, not the whole workspace (CI runs it); the steps of the "CLI smoke test" in .github/workflows/pigment-ci.yml run by hand; \`pigment --version\` and \`pigment-cli --version\`.
4. **The fixes.** Read ${B}/hunt06-*.json and ${B}/FIX06-*.md: every blocker and major is fixed, or has a reason that holds. Re-check two of the fixes adversarially: does the test fail without the fix?
5. **The documents against the code.** README.md, docs/RELEASE-NOTES-0.6.0.md, docs/parity/README.md and the user guide pages for the new features: every claim is true of the code. Fix what isn't.
6. **The release workflow.** .github/workflows/pigment-release.yml must accept a manual run with tag pigment-v0.6.0 on claude/pigment-photocraft, take its notes from docs/RELEASE-NOTES-0.6.0.md and publish a full release (prerelease false), as it did for 0.5.0. Read it and say whether it will; change it only if it won't.

Commit and push. Write ${B}/REL06-review.md. Return the schema: go or no-go for publishing, with the reasons; the checks and their results; your commits; and what is left for 0.7.${note('review')}`, { label: 'review', phase: 'Review', schema: REVIEW_SCHEMA, effort: 'high' })
}

const rank = (r) => (r ? r.findings.filter((f) => f.severity === 'blocker').length * 100 + r.findings.filter((f) => f.severity === 'major').length * 10 + r.findings.length : -1)
const out = { hunt: {}, docs: null, fix: {}, review: null }
let order = A.areas || AREAS.map((a) => a.id)

if (STEPS.includes('hunt')) {
  phase('Hunt')
  const ids = (A.huntAreas || AREAS.map((a) => a.id))
  // A barrier on purpose: the fix step orders the areas by what all the finders found.
  await parallel([
    ...ids.map((id) => () => hunt(byId[id]).then((r) => { out.hunt[id] = r; return r })),
    () => (A.skipDocs ? Promise.resolve(null) : docs().then((r) => { out.docs = r; return r })),
  ])
  if (!A.areas) {
    order = ids.filter((id) => out.hunt[id] && out.hunt[id].findings.length > 0).sort((x, y) => rank(out.hunt[y]) - rank(out.hunt[x]))
    const empty = ids.filter((id) => !out.hunt[id] || out.hunt[id].findings.length === 0)
    if (empty.length) log(`No findings (or no result) for: ${empty.join(', ')}; the fix step skips them.`)
  }
  log(`Fix order: ${order.join(', ')}`)
}

if (STEPS.includes('fix')) {
  phase('Fix')
  for (const id of order) {
    out.fix[id] = await fix(byId[id], out.hunt[id] ? out.hunt[id].findings : null)
  }
}

if (STEPS.includes('review')) {
  phase('Review')
  out.review = await review()
}

return out
