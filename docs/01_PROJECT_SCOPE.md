# Project Scope: First Playable Slice

## 1. Objective

Deliver a publishable three-level playable slice proving this loop:

> inspect terrain, move around the map, place an engineering intervention,
> recover finite planetary material, establish enough local power, place an
> engineering intervention, run time, understand its visible effect, adapt,
> and hold a stable result before a protected boundary fails.

The slice is an engineering proof, not the full MVP from GDD §25. It MUST be
complete enough that a new player can finish all three levels without external
instructions and an engineer can add a fluid or device through data plus a
bounded implementation module.

## 2. Required deliverables

### PS-01 Runtime foundation

- Native Windows and WebGL builds through `publish.ps1`.
- Deterministic fixed-tick terrain/fluid/device simulation.
- Orthographic 3D heightfield world with stepped terrain meshes, 3D fluids and
  machines, depth-tested placement/picking, camera pan/zoom/quarter-rotation,
  survey cursor, inspect selection, pause, 1x, 2x, and 4x time controls.
- Data-loaded fluids, devices, interactions, tutorials, and missions.
- Save/load of campaign progress and active mission state.
- Restart mission and reset-to-last-checkpoint actions.

### PS-02 Player-facing systems

- Terrain-grade, flow/depth, heat, contamination, and device-status overlays.
- Build palette, ghost placement, validity reasons, cost preview, rotate/cancel,
  and queued placement while paused.
- Selectable planetary deposits, a visible `RECOVER` action, fabrication-stock
  reservation/refund previews, and explicit exhausted-stock recovery guidance.
- A power overlay and ledger showing planetary generation, device demand,
  allocation priority, curtailed supply, deficit, and unpowered device states.
- Objective strip with live progress and a visible stability timer.
- Four alert levels with color-independent icon and text treatment.
- Briefing, tutorial prompts, pause menu, success debrief, and failure/recovery.

### PS-03 Simulation content

- Four slice fluids: water, lava, steam, and toxic slurry.
- Ten slice placeables: channel, pipe, pump, floodgate, reservoir, spillway,
  flow turbine, sensor, filter, and rune relay.
- Three terrain actions: excavate, raise, and seal.
- One finite construction material, fabrication stock (`fabU`), recovered from
  authored planetary deposits and spent by terrain actions and placeables.
- One deterministic mission-wide power grid measured in energy units per tick
  (`eU/tick`), supplied by authored geothermal fixtures and actual turbine flow.
- Required interactions: downhill flow; retention; pressure transport; water +
  lava -> rock + steam; steam cooling -> water; slurry transport and filtering;
  lava/slurry -> vitrified inert ground.

### PS-04 Authored content

- First three campaign levels defined in `06_FIRST_THREE_LEVELS.md`.
- Event-driven interactive tutorial defined in `07_INTERACTIVE_TUTORIAL.md`.
- `lab_fluids_all`, containing one central interaction field and a pool/source
  bay for every implemented liquid or mobile material.
- `lab_field_economy`, proving deposit recovery, reservation, construction
  spending, dismantle refunds, power allocation, brownout, and turbine supply.
- One isolated showcase map for every placeable device. Every later device MUST
  add its showcase map in the same change.

### PS-05 Verification

- Unit and scenario tests for the tick engine and every slice interaction.
- Content-schema and cross-reference validation.
- Deterministic replay hashes for every verification and campaign map.
- Automated UI captures at 1280x720, 1024x768, and 800x600.
- Full `publish.ps1` success after meaningful implementation milestones.

## 3. Explicitly out of scope

The following MUST NOT be added to the slice unless this scope is deliberately
revised first:

- True volumetric fluid dynamics, particle-based fluid authority, or erosion.
- A free-moving player avatar, character combat, inventory, or crafting.
- Freeform mesh sculpting. Terrain edits operate on cells with integer height
  and rebuild the affected 3D terrain chunks.
- Free-pitch cinematic orbit, dynamic shadow maps, physically based rendering,
  reflections, skeletal animation, or authoritative volumetric fluid meshes.
- Fluids beyond the four slice types. Reserved data may exist, behavior may not.
- Devices beyond the ten slice placeables.
- Missions four through eight, other biomes, procedural maps, editor, mods,
  multiplayer, online services, telemetry, achievements, or leaderboards.
- Audio production, cinematics, final art, localization content, or voice-over.
- Efficiency grading beyond pass/fail plus optional-objective flags.
- Workers, population simulation, hauling, inventories per building, factories,
  recipes, production chains, conveyor belts, power cables, batteries, fuel
  logistics, or a persistent colony economy. Resource and power constraints
  belong to each authored restoration contract and reset with that mission.

## 4. Product constraints

| Constraint | Slice requirement |
| --- | --- |
| View | 16:9 reference at 1280x720; usable at 800x600 and common browser sizes |
| 3D camera | Orthographic; fixed 35.264° pitch; four 90° yaw quarters; six zoom levels |
| World scale | Cell width/depth 1.0; each 1,000 `hU` is 0.5 world-height units |
| Input | Mouse + keyboard; every required action has a visible clickable path |
| Mission size | Up to 48x32 cells in campaign; 64x48 in verification maps |
| Simulation | 10 fixed ticks/second at 1x; tick result independent of render FPS |
| Fast-forward | 2x and 4x; no dropped or enlarged simulation ticks |
| Stability | No NaN/Inf; nonnegative volumes; mass error under quality-gate bound |
| Performance | Quality targets are specified in `09_QUALITY_GATES.md` |
| Persistence | Versioned serde payload through macroquad-toolkit save slots |
| Accessibility | UI scale, remapping-ready actions, non-color state cues, reduced motion |

## 5. Compatibility contract with the template

The current 2D survey/action economy is scaffolding, not retained game design.
Engineers MUST replace `PlayerState.points`, regenerating template energy, fog
reveal, and the generic `ActionDef` with the finite fabrication stock and
planetary field grid in these documents. They MUST preserve
useful shared-toolkit seams: virtual UI, notifications, asset loading, capture
mode, persistence, source-size validation, and existing `render3d` foundations.
The existing 2D camera/grid renderer is replaced, not wrapped as the world view.

Before implementing a local replacement for shared runtime, camera, input,
assets, persistence, UI, or capture behavior, inspect `macroquad-toolkit`. If
the capability is generally useful across RustGames, upgrade the toolkit and
consume it here.

## 6. Slice completion criteria

The slice is complete only when all statements are true:

1. A clean save launches `L01`; the tutorial guides camera movement, survey
   cursor movement, placement, time advance, observation, and completion.
2. `L01`, `L02`, and `L03` are completable from their authored starting states
   with at least one documented reference solution each.
3. Every fluid behavior can be observed in `lab_fluids_all` and every device in
   exactly one primary showcase map without unrelated device dependencies.
4. Restarting any map produces the same initial state; replaying the same
   command stream produces the same end-state hash.
5. Invalid placement, fabrication exhaustion, power deficit, overflow, heat,
   and contamination are explained before or when they block the player.
6. Save/load during pause and active simulation preserves state to documented
   quantization tolerances and resumes deterministically.
7. All gates in `09_QUALITY_GATES.md` pass through `publish.ps1`.
8. Every touched Rust file stays within 800 total physical lines, including tests, and module ownership matches
   `02_TECHNICAL_ARCHITECTURE.md`.
9. Every playable and verification map is rendered, picked, built, inspected,
   and captured through the orthographic 3D path defined by §11.
10. Every campaign reference solution recovers its construction stock from the
    map, stays within exact fabrication and power ledgers, and proves its hard
    environmental failure plus documented checkpoint recovery.

## 7. Scope-change rule

A scope addition requires all of: an updated deliverable or explicit deferral,
an acceptance criterion, a data/runtime owner, verification content, estimated
work-package placement, and an explanation of what leaves scope if schedule is
fixed. Unspecified polish does not block the slice; violated behavioral or
quality contracts do.
