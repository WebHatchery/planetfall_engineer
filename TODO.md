# Planetfall Engineer TODO

## Prior completion history

Before the 2026-09-20 audit this file recorded: “No AI-action tasks remain.”
There were no individual tasks or completion checkboxes to preserve. The review
below adds work against the updated shared UI guidance; it does not revoke the
previous slice milestones documented in README.md.

## UI_STYLE review — 2026-09-20

### Scope and evidence

Read AGENTS.md, UI_STYLE.md, CODE_STANDARDS.md, GAME_DEVELOPMENT_GUIDE.md,
README.md, Planetfall_Engineer_GDD.md, and the technical documentation index;
also inspected the quality-gate matrix and camera/input contract. No
PROJECT_AGENTS.md was found. Reviewed the actual HUD, frontend, tutorial,
briefing, terminal, verification, action routing, placement, camera, and picking
code. GDD future systems are not requirements to expand this three-mission slice.

**Visual evidence** means inspection of these existing PNGs in
`docs/verification/`, not a new run or proof that every capture matches HEAD:

| Evidence | Captures inspected |
| --- | --- |
| Normal and small active play | `ui_campaign_l02_active_1280x720.png`, `ui_campaign_l01_active_800x600.png` |
| Opposing camera and briefing | `ui_campaign_l03_active_yaw2_1024x768.png`, `ui_campaign_l03_briefing_800x600.png` |
| Pause and results | `ui_campaign_l01_active_pause_800x600.png`, `ui_campaign_l01_active_failure_1280x720.png`, `ui_campaign_l01_active_success_1280x720.png` |
| Frontend | `ui_title_1280x720.png`, `ui_verification_grounds_800x600.png` |
| Laboratory and device inspection | `ui_lab_field_economy_800x600.png`, `ui_device_pump_1024x768.png` |

**Code-verified** findings below identify concrete rendering/input behavior;
they are not claims of a completed browser or touch playtest. Existing captures
are sufficient to plan the composition changes, so this audit did not run the
game, generate captures, run tests, or publish. Some terminal captures deliberately
inject results and do not prove real hazard/recovery behavior.

Use 1280×720 as the normal/reference canvas, 800×600 as the minimum review
baseline, and 1024×768 as the intermediate aspect-ratio check, following
`docs/09_QUALITY_GATES.md`. Confirm and explicitly declare supported sizes in
the README during task U1. All sizes below refer to the actual canvas, not the
outer browser window. Implementation tasks are ordered by impact and dependency;
complete U1 before committing downstream layout decisions.

### Verified findings and implementation tasks

- [ ] **U1 — Recompose active play around the landscape and the current engineering decision.**
  **Screen/files:** L01–L03 active play; `src/ui.rs::draw_hud`,
  `src/ui/engineering.rs::draw_engineering_panel`, `src/ui/status.rs`, README.md.
  **Observed:** The captures show competing header, guide/tutorial, right-hand
  dashboard, bottom survey banner, and world. The header permanently advertises
  the game title, hash, tick, yaw, and zoom; the dashboard combines mission,
  tutorial IDs, inspection, construction, and time. Bright field buttons outweigh
  the small objective and Commit control. L01 stability appears twice through
  `draw_mission_details` and `mission_secondary_status`. These technical/demo-like
  surfaces remain even though the 3D game presentation is game-specific; template
  ancestry is not established by this audit.
  **Change:** Record UI_STYLE §1 briefs for survey/build/run, briefing/results,
  frontend, and verification. Replace the large title/diagnostic header and
  permanent survey footer with a compact mission/time/urgent-state strip and one
  contextual engineering area. Move hash, raw tick diagnostics, map dimensions,
  and tutorial IDs to optional diagnostics. Give each current fact one home;
  remove “Device none”/“Deposit none” filler and redundant headings/borders.
  Emphasize the relevant next action (terrain edit, queue/commit, or run) without
  inventing a preferred solution. Retain objective, time state, fabrication,
  power deficit, and actionable warning visibility.
  **Accept:** Normal play has at most 2–3 strong attention regions; the world is
  dominant and the next decision is apparent at a glance. Secondary details
  remain discoverable, with no new dashboard occupying the reclaimed area.
  **Verify:** Capture L01 first-use and post-tutorial, active L02/L03, selected
  device, queued build, and critical alert at all three sizes. Review hierarchy
  before decorative polish; check costs/warnings remain next to affected actions.

- [ ] **U2 — Fit the camera to the usable play area and unify world input bounds.**
  **Depends:** U1. **Screen/files:** Campaign and labs;
  `src/game/camera.rs::{new,camera3d,update}`, `src/game/picking.rs::select_from_pointer`,
  `src/game/update.rs::update_camera_and_pointer`, `src/game_render.rs::draw`,
  `src/game_verification.rs::enter_showcase`.
  **Observed:** Captures show terrain/source routes behind guides, the sidebar,
  and footer; the pump demonstration occupies a small patch in a large empty map.
  Code centers on map dimensions, renders the camera across the full framebuffer,
  and derives fovy from UI scale, without reserving the HUD area. Pan/pick guards
  compare raw mouse pixels with fixed logical bounds (82–604 and x<1000), whereas
  buttons use virtual coordinates. This mismatch is code-verified; the resulting
  missed taps/UI drags after resize have not been interactively reproduced.
  **Change:** Define one layout-owned world viewport and exclusion rectangles;
  use toolkit viewport/pointer helpers consistently for rendering, ray picking,
  and camera gestures. Fit the mission's relevant source/route/protected target
  to that area, and focus device showcases on their working apparatus rather
  than the empty map extent. Provide visible zoom, quarter-turn, and focus/reset
  controls; preserve overview and detailed inspection scales. Claim UI gestures
  before camera dragging and distinguish a survey tap from a pan.
  **Accept:** Useful terrain and devices can be seen and selected at every size;
  panels never accept a world drag underneath them, and resize/rotation/zoom do
  not offset selection. Camera controls are usable without a keyboard.
  **Verify:** At all three sizes, tap known edge/center cells and device footprints
  in all four yaws and near/far zoom; drag the world, then drag each UI surface.
  Repeat after resize and browser display scaling. Capture L01–L03, pump bay,
  and all-fluid overview; keep this interaction evidence separate from captures.

- [ ] **U3 — Replace uniform shrinking with readable, touch-sized responsive controls.**
  **Depends:** U1–U2 layout contracts. **Screen/files:** HUD, tutorial, menus,
  briefing and results; `src/ui/engineering.rs`, `src/ui/buttons.rs::draw_button`,
  `src/ui/panels.rs`, `src/ui_tutorial.rs`, `src/game_title.rs`, and matching hit
  regions in `src/game_build.rs`, `src/ui_action.rs`, `src/game_terminal.rs`.
  **Observed:** The 800×600 screenshots have tiny text and tightly packed targets.
  Build/time controls are only 22 logical pixels high and field controls 28;
  a 0.625 virtual scale reduces these to roughly 14 and 18 canvas pixels.
  Many labels use 8–13 logical pixels. The build/resource line visibly runs off
  the right edge even at 1280×720; L03 briefing prose extends beyond its panel.
  **Change:** Reflow/collapse secondary content at smaller canvases rather than
  shrinking the entire desktop dashboard. Use a readable type scale, wrapped
  briefing/notice/inspector text, and deliberate scrolling for collections.
  Target at least 44 CSS-pixel touch controls with separated hit areas at the
  minimum canvas; treat this as the project's acceptance target, not a quoted
  shared-doc numeric rule. Share layout rectangles between draw and input.
  **Accept:** No essential cost, reason, objective, or recovery label is clipped;
  controls can be tapped without precision aiming and no hidden content is made
  “fitting” by tiny text. The primary action remains on-screen.
  **Verify:** All three sizes in native and embedded browser views, including
  long blockage/save-error text, large resource values, ten-device palette,
  expanded inspector, and terminal panels. Measure actual displayed targets and
  exercise edge taps and scrolling with touch; screenshots alone do not pass.

- [ ] **U4 — Separate navigation and recovery from simulation controls and expose complete touch routes.**
  **Depends:** U1/U3. **Screen/files:** Active play, pause, campaign/verification
  boards; `src/game_title.rs::{update_frontend,mouse_choice}`, `src/ui/panels.rs::draw_pause_menu`,
  `src/ui/engineering.rs::draw_verification_controls`, `src/ui_action.rs`,
  `src/game/update.rs`, `src/game/actions.rs`, `src/game_verification.rs`.
  **Observed:** Active PAUSE dispatches `SetTime(Paused)` and does not open the
  Escape-only menu. Campaign/verification boards return to title via Escape
  without a visible Back control. The pause panel groups three gameplay speed
  choices above equally bright Save/Load/Reset utilities; verification Reset,
  Step, and Return share one warning-colored row. Touch players lack clear
  navigation, save, checkpoint, and return paths even where actions exist.
  **Change:** Keep simulation pause/speed together in gameplay. Add a quiet,
  separate Menu entry with visible Resume/Close, save/load, checkpoint/recovery,
  and appropriate board/title routes. Separate verification Step/Reset from
  Return navigation. Add explicit Back controls to both boards, preserve active
  campaign state when visiting verification, and label saved-game loading versus
  in-memory checkpoint restoration accurately. Make reopening help available
  through this utility route (content in U7).
  **Accept:** Navigation never shares a gameplay decision group. A touch-only
  player can leave and return, save/load, and recover while a player who simply
  pauses can still plan/build. Closing a menu need not force 1X/2X/4X running.
  **Verify:** At all three sizes, tap title→board→Back, title→verification→bay→
  Return→Back, and campaign→Menu→save/load/checkpoint→Resume. Check the campaign
  survives a verification visit and the current paused state is respected.

- [ ] **U5 — Make construction and inspection contextual, with costs shown before commitment.**
  **Depends:** U1/U3; uses U4's separation. **Screen/files:** Early campaign,
  selected terrain/deposit/device, queued plan; `src/ui/engineering.rs::{draw_palette,
  draw_cell_details,draw_build_summary,draw_field_controls}`, `src/ui/status.rs`,
  `src/game_build.rs`, `src/game_placement.rs`, `src/game/actions.rs`.
  **Observed:** All ten devices and gate/recovery/power controls are permanently
  shown, even for irrelevant selections or tutorial-locked actions. Buttons draw
  as enabled. Palette taps immediately queue; only the previously selected
  placement type's cost appears in the overflowing `BUILD ... A/R/P/D/B` line.
  A placement ghost is drawn even outside an explicit construction choice.
  Dismantling/refunds are on C without a visible field control; POWER toggles a
  selected device but is ambiguous beside a power-system readout. Existing
  material/grade/flow/heat/contamination overlay switching is Y-only.
  **Change:** Reveal the current tutorial tool first; keep other available tools
  in a discoverable expandable catalog without silently changing mission unlock
  rules. Show cost and demand before queueing (explicit select/preview/queue or
  clearly cost-labeled queue choices), nearby available/reserved fabrication,
  queued count/total, and a prominent valid Commit action. Limit the ghost to
  placement. Expose gate/reservoir settings only for applicable selection, Recover
  for a deposit, and explicit Enable/Disable and Dismantle with refund for an
  eligible device. Show named supply/demand/deficit and device operating/blockage
  state in inspection. Add a visible survey overlay selector and a contextual,
  dismissible legend; keep this distinct from device Enable/Disable. Disable
  ineligible actions with an adjacent reason rather
  than requiring a failed tap. Preserve atomic commits and authoritative costs.
  **Accept:** Players know the action, cost, affected object, and restriction
  before tapping; novice screens reveal relevant complexity while advanced
  controls remain reachable. Selected settings and queued state stay visible
  after feedback expires.
  **Verify:** Touch paths at all sizes: select deposit→Recover; select build→
  inspect cost/rotate→Queue→Commit/Cancel; select reservoir/gate→set; select
  powered device→Disable/Enable→Dismantle. Cover insufficient fabrication,
  protected/occupied terrain, tutorial locks, brownout, and multiple queued plans.
  Select each existing overlay and dismiss its legend without losing selection.

- [ ] **U6 — Separate transient action feedback from durable state and actionable warnings.**
  **Depends:** U1/U5. **Screen/files:** Active play and save/recovery feedback;
  `src/game.rs::Game.notice`, `src/game/actions.rs`, `src/game_build.rs`,
  `src/ui.rs::draw_hud`, `src/ui/engineering.rs::draw_mission_details`.
  **Observed:** `notice` is one persistent String overwritten by later actions,
  with no expiry/history. “Survey target selected” repeats cursor coordinates;
  queued/committed/saved messages occupy a permanent footer. A later selection
  can replace an error. Even ALERT CLEAR is rendered in the yellow emphasis
  used for warnings. Temporary events and current state compete for attention.
  **Change:** Replace the permanent notice banner with restrained transient
  action feedback; maintain selected object, plan, time, and resource state in
  their owning views. Keep unresolved critical hazards/errors visible near their
  affected decision and make important results/errors retrievable in a compact
  history or relevant utility view. Give clear/advisory/warning/critical distinct
  emphasis and text; include the affected location/cause and recovery action
  when available. Use current hazard timing instead of permanent instructional
  prose; do not remove essential forecast lead time.
  **Accept:** Ordinary confirmations expire without losing what changed; critical
  failures cannot be erased by a survey tap. Calm play stays calm and urgent
  feedback identifies what needs attention without relying solely on color.
  **Verify:** At all sizes, queue/commit/cancel, recover/dismantle, trigger a
  rejection/save error then select another tile, and observe surge escalation.
  Wait for confirmations to expire and verify resulting state/history by touch.

- [ ] **U7 — Replace permanent field guides with brief, reopenable contextual teaching.**
  **Depends:** U4–U6 control labels and feedback. **Screen/files:** L01 onboarding,
  L02/L03 active play; `src/ui_tutorial.rs::draw_tutorial_prompt`,
  `src/ui/panels.rs::{draw_mission_overlays,draw_stage_guide}`,
  `src/game.rs::handle_tutorial_prompt_click`, `assets/data/content_registry.json`.
  **Observed:** L02/L03 field-guide rectangles are drawn throughout active play
  with no dismissal. All active screens repeat the footer's “Tap the map…” copy.
  L01 has a real step-based tutorial and hides it on completion, which should be
  preserved, but the dashboard repeats its ID and no help-reopen route exists.
  **Change:** Remove the footer instruction and tutorial-ID readout. Make stage
  introductions dismissible/first-use help, retain one concise current L01 step,
  and anchor prompts so they do not obscure the target. Name the exact new visible
  controls/gestures, including overlay and camera controls. Reopen instructions
  via Help without resetting progress or retriggering source activation. Move
  ongoing hazards/objectives into state UI instead of deleting them with help.
  **Accept:** Completed teaching disappears; an uncertain touch player can find
  it again. Only relevant new mechanics interrupt play, and Skip still leaves
  the established authored puzzle behavior intact.
  **Verify:** Complete/skip and reload L01, dismiss/reopen L02/L03 guides, and use
  every instructed touch path at all three sizes. Check prompt targets remain
  visible and help opening/closing does not advance or reset simulation state.

- [ ] **U8 — Give briefing, pause, and results sole focus and contain their input.**
  **Depends:** U1/U3/U4. **Screen/files:** Briefing, pause, success/failure;
  `src/ui/panels.rs`, `src/game/update.rs::update`, `src/game_terminal.rs`,
  `src/game/actions.rs::dispatch_menu_action`, `src/game.rs::reset_mission`.
  **Observed:** Saved captures leave the full bright engineering dashboard behind
  these panels. Success gives Next Mission and Campaign Board identical grouped
  treatment. Failure always says Retry Checkpoint, although recovery can restart
  when no checkpoint exists. Terminal input returns early only for a handled
  result button; other clicks continue into gameplay routing. The actual scope
  of underlying mutations needs a live regression check, not an assumption that
  all actions bypass terminal guards.
  **Change:** Suppress/dim irrelevant gameplay controls and make each phase own
  its input layer. Keep brief/objective and Begin dominant, give results one clear
  continuation/recovery action, and separate board navigation. Label checkpoint
  availability/fallback explicitly; handle the final campaign mission honestly.
  Retain meaningful failure cause and restart controls with wrapped readable text.
  Remove implementation prose such as “authoritative field ledger” from pause.
  **Accept:** Players can identify the result and valid next action immediately;
  taps on a modal/background cannot select, pan, build, or change time underneath.
  Recovery labels describe the action actually taken.
  **Verify:** All sizes, long genuine failure cause, success through the final
  mission, checkpoint present/absent, pause during onboarding, and background
  taps/drags. Confirm retry and restart reach their advertised states by touch.

- [ ] **U9 — Adapt title and verification screens to their distinct purposes.**
  **Depends:** U1–U4. **Screen/files:** Title, verification selector and bays;
  `src/game_title.rs::{draw_title_menu,draw_verification_menu,draw_button_at}`,
  `src/ui/engineering.rs`, `src/game_verification.rs`, `src/ui.rs`.
  **Observed:** Title presents New Campaign, Campaign Board, and Verification
  Grounds as identical cards beneath technical “deterministic” copy. Verification
  pages repeat Launch for every bay; the pump/economy scenes reuse campaign alert,
  tutorial-none, selection filler, and the full build palette regardless of the
  test decision. The pump's central demonstration is visually underemphasized.
  **Change:** Make the campaign entry primary and verification a quieter separate
  route; replace technical subtitle/repeated Launch copy with purpose-led labels.
  Give each bay its test object, relevant inputs/outputs, current result, and
  Step/Run controls. Defer exact hash/mass ledger to an expandable diagnostic
  view while retaining failures and access to all laboratory tools. Keep Return
  separate, per U4, and use the apparatus framing from U2.
  **Accept:** New players can identify where to begin; testers can see what is
  being demonstrated without interpreting irrelevant campaign UI. Diagnostics
  remain available when the task is verification.
  **Verify:** Title and full eleven-choice verification menu at all sizes;
  launch lab and representative pump/reservoir/relay bays, inspect diagnostics,
  step/reset/return by touch. Confirm every existing bay remains reachable.

### Further inspection and release evidence (not verified defects)

- [ ] **U10 — Complete a current-build browser/touch and dense-state review before accepting the redesign.**
  **Depends:** U1–U9; reproduce suspect input behavior before changing it where
  practical. **Areas/files:** `src/main.rs` capture harness, `src/game.rs::begin_capture_scene`,
  `tests/game_build.rs`, `tests/game_terminal.rs`, `tests/game_title.rs`,
  `docs/09_QUALITY_GATES.md`, `docs/verification/`, `publish.ps1`, game_page.json.
  **Unverified areas:** Real touch/browser event behavior, drag distance and
  display scaling, long/dense later-session inspectors, all fourteen tutorial
  transitions, real surge/brownout warnings, actual save failures, and real
  terminal recovery. The current screenshot set contains fixture text and
  historical variants; no claim that these paths pass or fail follows from a PNG.
  Code also separates draw-button release semantics from several press-based
  handlers, and frontend hit calculations include spaces between rows; determine
  their user-visible effects while testing input containment.
  **Action:** Run current production scenes and a touch-only campaign flow at
  1280×720, 1024×768, and 800×600, native and actual embedded browser canvas.
  Exercise resize, display scaling, world picking, overlay selection/dismissal,
  camera controls, help, costs, queue/commit/cancel, device settings/refunds,
  menu/save/load and recovery. Record uncovered
  defects as bounded follow-ups, rather than claiming the supplied fixtures
  verified live behavior. Capture relevant dense/urgent/selected states and
  replace equivalent files directly in `docs/verification/`; consolidate obsolete
  same-state variants once replacement evidence is identified.
  **Accept:** A concise verification record lists scene, actual canvas size,
  interactions, result, and limitations against every UI_STYLE §9 item. Critical
  state remains interpretable after feedback expires and without color alone.
  Add only meaningful regression tests for changed behavior under `tests/`,
  preserve useful coverage and the five-case feature target, and keep Rust files
  within 800 lines. Run `./publish.ps1` without parameters after each meaningful
  implementation change and report success or the exact blocker; this audit-only
  TODO edit itself does not require a game deployment.

## Settings and display

- [ ] Add a player-accessible Settings option with a persisted Fullscreen toggle.
