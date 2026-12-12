# Planetfall Engineer TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Recompose active engineering around the landscape.** In `src/ui.rs`,
  `src/ui/engineering.rs`, and `src/ui/status.rs`, keep the current objective, selected
  device/terrain, required resources, and primary action visible while disclosing reference
  material.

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

- [ ] **P1 — Add persisted Settings and Fullscreen.** Provide a visible route from title and play,
  use toolkit preferences, report write failures, and respect browser gesture requirements.

- [ ] **P2 — Replace permanent teaching with contextual guidance.** Update `src/ui_tutorial.rs` so
  L01 steps retire after completion and essential L02/L03 explanations reopen through Help. Keep
  action feedback temporary while preserving active warnings and results.

- [ ] **P2 — Give title and verification grounds distinct layouts.** Refine `src/game_title.rs` so
  campaign start/continue is clear and lab/device bays remain navigable without overwhelming the
  campaign route.

- [ ] **P2 — Verify all three campaign levels and device bays locally.** Use agent-controlled input
  for tutorial, placement, run/pause, undo/recovery where supported, success/failure, and
  return-to-campaign. Check dense devices, fluid/heat views, and long text at 1920x1080; fix
  reproduced blockers and refresh affected captures.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `title` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
