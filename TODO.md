# Planetfall Engineer TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Unify camera framing and input bounds.** Update `src/game/camera.rs` and
  `src/game/picking.rs` to use the actual unobscured play area. Verify terrain/device picking after
  resize and while panels are open; preserve deterministic simulation coordinates.

- [ ] **P1 — Reflow controls and contain modal input.** Replace uniform shrinking in
  `src/ui/buttons.rs` and panels with readable compact layouts. Give briefing, pause,
  success/failure, and lab navigation sole input ownership with visible Back/Continue/Retry.

- [ ] **P1 — Make construction quotes and cancellation explicit.** In `src/game_build.rs` and
  engineering views, show cost, eligibility, queued-plan status, and refusal reasons before
  placement. Placement preview now shares footprint, queued-plan and stock checks with the queue;
  include mission/tutorial restrictions and make the complete quote readable before commitment.
  The 1920x1080 active-level capture still clips the build readout at the right edge. Keep
  simulation controls separate from navigation and recovery.

- [ ] **P2 — Verify all three campaign levels and device bays locally.** Use agent-controlled input
  for tutorial, placement, run/pause, undo/recovery where supported, success/failure, and
  return-to-campaign. Check dense devices, fluid/heat views, and long text at 1920x1080; fix
  reproduced blockers and refresh affected captures.

## Desktop resolution

- [ ] **P2 - Verify the native client and exported capture dimensions.**
  `main.rs` requests 1920x1080. On this 1920x1080 desktop, a windowed request
  cannot fit: the wrapper settled at 1904x1022 client (outer 1920x1061). We did
  not force fullscreen or change desktop settings.
  The Settings page fills its captured area and remains readable in both size
  checks, but exported title/Settings images measured 1888x983 for the
  verified 1904x1022 client; pause measured 1904x1022. Settings at a requested
  1280x720 measured 1264x681. Resolve this capture/client discrepancy and verify
  pointer alignment in a native launch on a host that can fit 1920x1080 before
  marking this resolution check complete.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Engineering and placement** (`src/ui/engineering.rs`, `src/ui.rs`, `src/ui/buttons.rs`, `src/game_render.rs`).
  In ui_campaign_l01_active.png at 1920×1080 the BUILD BLOCKED line crosses the
  panel and is cut off at the right edge. Implement the quote task above with a
  wrapping refusal beside Commit and Cancel. Move tick hash, camera numbers and
  map dimensions to diagnostics. Drop clear-alert and empty deposit lines, extra
  button outlines and inactive tool banks. Keep objective, selected terrain or
  device, resources and active tool visible. Check exhausted fabrication, fluid
  controls and 800×600.

- [ ] **Briefing, pause and result** (`src/ui/panels.rs`, `src/ui/buttons.rs`).
  Remove underlying palette emphasis and repeated mission plates. Defer
  engineering detail. Keep objective or failure cause with Continue, checkpoint
  retry or next mission. Check pause during placement and both outcomes with
  exclusive input.

### P2

- [ ] **Title, campaign board and verification grounds** (`src/game_title.rs`, `src/ui/panels.rs`).
  Drop duplicated field-command headers and lab card surrounds. Lead with campaign
  start or continue. Expand one level brief and open device bays separately. Check
  locked L03 and return from each lab.

- [ ] **Lessons** (`src/ui_tutorial.rs`).
  Remove permanent instruction backing after each L01 action. Keep one anchored
  step and active warnings. Make L02 and L03 explanations reopenable via Help.
  Check completed steps, transient feedback and retained results.
