# Progress

Current handoff: [status.md](status.md). Entries below are chronological; later milestones supersede earlier pending-work notes.

## 2026-10-28 — implementation start

Initialized Git and committed the unmodified plan. Both adjacent references match the plan and are clean. Read Horizon's contribution/data isolation rules and the native packaging/CLI implementation.

Created reproducible static inventory tooling, discovery evidence and a machine-readable feature ledger. Entries remain `not-started`; only explicitly approved online exclusions have completion-like status. Phase 0 remains open: behavioral specification and discovery completeness need manual review.

Built the pinned mixin tool after inspecting its CLI execution/trust boundary and manifests. No reference Java code/tools have been run. No upstream files have been edited.

Next: a modular testable runtime, deterministic source packer/export/hash audit, real tick/input/HUD plan and host compilation. Prepared 26.3 resources were not found at the plan's standard Horizon location; gameplay/visual validation will need the user's compatible resources. Do not generate or download Mojang assets.

## Native integration slice

Added a standard-library-only modular runtime with coordinates/FPS enabled states, toggle/hold/release binding logic, repeat suppression, panic cleanup, HUD snapshot formatting and first-client-tick diagnostic. Current native controls are F8 (coordinates), F9 (FPS), F10 (panic); all displays start disabled. These controls/layout are integration scaffolding pending the complete reference UI/settings implementation.

Added Rust xtask for deterministic module flattening, content-hash source map, committed-source export, source drift detection, exact mixin tool pin/cleanliness enforcement, real plan/apply, and an AST audit that permits only exact expected hooks/module. Repeated staging reported `stage_changed: false`. Source export compares the entire tree against a fresh export of the committed pin; adjacent checkouts remain clean.

Validation: standalone 10 runtime + 2 audit tests passed; emitted payload's 10 tests passed; standalone Clippy with `-D warnings` passed. Exact pinned client `cargo check --locked --offline -p horizon-client --no-default-features --bin horizon-client` passed after correcting adapter types. Host reports three dead-code warnings for APIs not yet exposed through adapters. Full executable build and resource-backed scenarios are in progress; no feature marked validated and Phase 0/1 gates remain open.

The user supplied the Horizon home; compatible prepared resources were located in the launcher nightly's `.local/horizon-client/26.3`. Use only read-only resources and new scratch homes, never that player's actual home/world data.

## Native build and input tooling concern

The pinned Horizon executable and horizon-ctl built with `cargo build --locked --offline --no-default-features --bin horizon-client --bin horizon-ctl --profile fast` (3m11s). This is an actual host binary with the runtime payload and three hooks, not a standalone fixture. The source manifests are restored to that working translated-key integration.

A scratch launch rejected the incorrect test flag `--distance`; scenario tooling now uses source-verified `--render-distance`. No player data was touched. Resource manifests from the launcher nightly report Minecraft 26.3. Gameplay/render scenarios have NOT passed.

Tracing control input showed normal `horizon-ctl key … tap` calls `key_pressed` directly, bypassing `mapped_key`; its repeat path uses mapped_key. The same raw `debug_key` boundary sees both real keyboard events and controlled key presses/releases. An attempted HEAD on `game::debug_keys::Game<'_>::debug_key` failed in the pinned native planner with `E_UNSUPPORTED_MACRO` (method contains opaque macros). The diagnostic is recorded in docs/evidence/physical-input-plan-error.json. The failed experiment was removed from active manifests; no fake successful key scenario or no-op adapter was substituted.

User requested stopping on concerns. Asked whether to extend and pin a development fork of the mixin tool with regression coverage, or retain the pin and investigate other hook boundaries. Awaiting that direction before continuing input integration. Full implementation remains unfinished; no feature is validated. Next work must resume the decision and Phase 0/1 gates, then the remaining complete plan.

At the user's request, filed the upstream HEAD/body-macro support request: https://github.com/horizon-rust/horizon-mixins/issues/1. The report records both pins, the rejected target/diagnostic, why the shared physical-key boundary matters, and requested regression coverage. No tool fork or implementation pin change has been authorized by filing this issue.

Development packaging, CI and a scratch-only scenario driver were added. The development bundle is source-only and deterministic; native launcher installation and real rendering are not yet validated. README documents actual commands and limits. No release or registry submission has been made.

## Build on upstream PR #2

User explicitly authorized treating the upstream PR as merged for development. Inspected PR #2 and pinned its exact head `29a8f8f84b253ea89422c0049ff5e8bfda36f1fb` (no local fork changes). This supersedes the earlier pending tooling decision. Horizon remains `e1b2b0b2fdf5962a30fb5de31b0c1bd6829d9083`.

Moved client-input from translated `mapped_key` to shared physical `debug_key`, passing the host key/action enum. Added the new source file to pinned hashes and the exact AST audit. The bundle's native manifest derives the new tool revision from compatibility.json. README records the PR pin and its development status.

Validation so far: all 5 upstream macro-filtered integration tests passed, including preservation/negative cases; native plan/apply succeeded on the previously rejected target; exact source audit passed; 12 standalone tests, emitted runtime's 10 tests, formatting and standalone Clippy passed. Actual pinned client cargo check passed. Executable rebuild and isolated scenarios follow; no full module parity claim is made.

### PR integration validated in the running client

The PR resolves the original macro rejection. Added one narrow cancellable HEAD on the host control-key parser because its existing parser omits F8/F9/F10. The helper maps just those three names and leaves all other names to the original function. Updated the source audit to verify this fourth hook, including free-function/cancellable-hook coverage. It does not toggle modules itself; tests send the actual keys through the shared physical handler.

Corrected scenario isolation: for a custom executable, horizon-ctl inherits its caller's working directory. The driver now supplies a fresh scratch working directory as well as fresh HORIZON_HOME, HORIZON_LAUNCHER_HOME, XDG_DATA_HOME and XDG_CONFIG_HOME. The earlier test's generated cache/random test name/world were moved from the project root into that failed scenario's ignored target directory. No existing worlds or player settings were touched. Changed the repeat scenario to hold the key while repeating, then release it; added F1 hide/restore captures.

Validation: 13 standalone tests, emitted payload's 10 tests, 5 upstream macro integration tests, standalone fmt/Clippy, pinned host check and optimized client/ctl build passed. The exact audit removes four expected HEAD hooks and one support module and restores all original ASTs/other input hashes.

Actual native game scenarios completed in fresh worlds on the integrated server: 20 successful control commands, one client-start diagnostic, seven real rendered captures each. Inspected captures demonstrate disabled defaults, actual coordinates/FPS rendering, held-key repeat suppression, F1 hide/restore, panic removal, and no toggle from a pause-screen press. Both games quit via their own control sockets. Artifacts and capture hashes are recorded in docs/evidence/pr2-native-validation.json.

Coordinates/FPS ledger rows are now `implemented-core`, not `validated`: full reference layout/typography, biome/direction details, settings/UI/persistence and complete parity remain unfinished. The source bundle was rebuilt with the exact PR head in its native manifest (7 source files, SHA-256 in the validation report). Adjacent reference checkouts remain clean.

Next dependency: finish Phase 0 behavioral specification and lifecycle/session ownership, then the complete settings/binding/profile/UI foundation. PR #2 need not merge before this development continues; no automatic pin movement is needed on merge. Public release, launcher installation, independent remote-server scenarios, cross-platform coverage and performance remain open.

Inventory regeneration preserves the new evidence/status fields; CSV output now uses LF line endings so Git whitespace checks pass reproducibly. README/CI explicitly fetch the pinned PR commit before checkout, including when it is not on the default branch.

## Shared settings, profiles and binding foundation

Resumed the original complete plan after the user correctly pointed out that stopping at the PR integration was premature. No module subset or prototype endpoint replaces the original scope.

Added typed boolean/number/range/choice/color/text/list definitions, conditions, validation, normalization diagnostics and unknown-setting round-trips. Added local JSON schema/version handling, import without activation, named profile CRUD/import/export APIs, private atomic file replacement, bounded reads and preservation of invalid current files. Runtime adapters load/save instance-owned current preferences and apply actual HUD settings. No dependencies were injected into Horizon: runtime JSON uses the host's existing locked serde_json 1.0.151, audited at staging. Emitted payload tests now use a separately committed Cargo lockfile with that dependency.

Static tracing corrected binding fidelity: multiple keys are a chord, not alternatives. Core supports toggle/held chord behavior, repeat suppression, release of any member, context/focus cleanup and cleanup using the old mode when changing a binding. Module activation choices match reference TOGGLE/HELD; release-edge machinery remains internal for event/macros work. Full mouse capture and event cancellation remain open.

Validation: 25 runtime tests plus 3 tooling audit tests passed, emitted payload's 25 tests passed, formatting/Clippy and exact native source audit passed, and actual pinned host check/optimized build passed. Real native profile scenarios passed on the integrated server, including restart, chord press/release, panic persistence, unknown data preservation, and corrupt-file preservation while the client remains usable. Inspected rendered artifacts show real vertical layout, scale/color/background edits and retained settings after restart. Evidence: docs/evidence/settings-profiles-validation.json. Partial cross-cutting ledger rows are implemented-core, not validated.

Traced client foundation/UI source contracts in docs/specs/client-foundation.md, including the actual 400×240 main frame and retained Modules/Friends/Profiles sections. Next: implement and integrate those local UI interactions, then continue the complete feature ledger and remaining plan. The full port is not complete.

## Native local GUI foundation

Added the source-specified 400×240 main frame with 40 header, Modules/Friends/Profiles sections, category sidebar, module search/favorites, module setting sidecar, typed edits and key/chord capture. Reference single/multi binding capture is event-driven rather than spawning a polling thread. Local profile buttons perform actual save/load/rename/confirmed-delete/import/export; imported files never activate modules. Local people editing supports names/UUID strings, aliases, friend target flags and enemy exclusive flags. These are partial feature rows, not full source/UI parity.

Integrated physical text/mouse/IME events, custom HUD rendering, game/control key capture, mouse bindings, and a frame lifecycle hook so GUI close/save continues while world ticks are paused. An owned vanilla pause state suspends gameplay input; the native GUI replaces that surface's vertices and restores Playing/capture only after the close event is consumed. Glyph upload patches remain intact. Added `rshift` to the narrow native control-key name helper. Profiles list is cached rather than scanning disk every rendered frame.

The audit now checks every declaration against the plan (target, typed bindings, cancellation and exact helper source), removes all ten expected hooks and the exact support module, and compares all affected ASTs/other inputs. It requires pinned hashes for every affected source file. This avoids a hardcoded hook count as the complete port adds integrations.

Validation: 29 runtime and 3 audit tests, emitted payload tests, fmt/Clippy, exact native plan/apply/audit, actual pinned client check/optimized build all passed. Actual GUI scenarios passed on the integrated server, with 28 captures: real setting/bind edits, local profile CRUD/import/export/load, friend/enemy edits, GUI movement/attack isolation, safe closing/reopening and restored HUD settings. Captures were inspected. A test initially called the gameplay-only `mouse` command on a paused screen; its expected host rejection was corrected to an actual outside-window pointer click. Evidence: docs/evidence/gui-foundation-validation.json.

Adjacent Horizon HEAD advanced independently to b7df7bd9e0b2b61cebd73d88194acd0b5956c6ed during development. Staging/builds remain on the original committed e1b2b0… pin; subsequent host inspection uses that pristine export. No adjacent checkout was edited.

Continue immediately with the HUD drag/snap/scale editor and remaining reference widget behavior, then the remaining shared runtime and full feature plan. Fonts/icons/animations and full visual parity are still open; no prototype completion claim is made.

## Native HUD editing

Added native widget dragging, viewport bounds, screen/widget edge snapping (Shift bypass), wheel scaling, settings navigation and enable/disable controls. Disabled widgets appear only as dim editor previews using actual host values; previewing does not enable them. Placement and scale use normal settings persistence. Reference minimum FPS/coordinate panel dimensions are retained; full widget contents, typography and visual parity remain unfinished.

Validation: 30 runtime + 3 audit tests, emitted payload's 30 tests, fmt/Clippy, ten-hook exact source audit, pinned host check and optimized build passed. Real HUD editor and bound-input capture scenarios passed on the integrated server, including restart persistence, Shift snapping bypass, no movement from a bound W key and no attack from a bound left mouse button. Inspected actual editor/scaled captures. Evidence: docs/evidence/hud-editor-validation.json. No row was promoted to full `validated` parity.

Next: complete text editing/selection and modal input isolation, then remaining typed controls, widget details, shared lifecycle and the complete feature ledger. Full plan remains active.

## Native text editing and modal isolation

Added character-indexed caret navigation (arrows/Home/End and word navigation), Shift selection, forward/backward deletion, replacement, visible selection/caret and clipped horizontally scrolling fields measured with the actual host font. Added explicit copy/cut/paste through Horizon's clipboard trait; no clipboard reads occur without the user's paste shortcut. Invalid typed setting edits retain their buffer for correction. Profile delete confirmation blocks background clicks and typing, including events arriving before a new frame. Extended the test key-name helper only for Home/End/Delete.

Validation: 32 runtime + 3 audit tests, emitted payload's 32 tests, fmt/Clippy, exact ten-hook native audit, actual pinned host check and optimized build passed. Real scenarios passed in both execution modes with private Xvfb clipboards, demonstrating selection/replacement/deletion, actual profile save, copied/cut/pasted alias persistence and modal isolation/cancel. Captures inspected. Initially removing all display variables failed winit startup; private Xvfb fixed isolation. Two concurrent xvfb-run invocations raced for one display during cleanup; the affected case was rerun sequentially and exited cleanly. Evidence: docs/evidence/text-editor-validation.json. Full typed widgets, click-to-position caret, fonts/icons/animation and all-module parity remain open. Corrected the HUD-editor ledger row to implemented-core with its actual preceding milestone evidence.

### Next lifecycle dependency: confirmed native state limitation

Before stateful gameplay, the runtime must stop sharing a thread-local singleton across Game instances. A plan-only minimal probe on the committed host export rejects state on lifetime-only `Game<'a>` with E_BRIDGE_TARGET (generic owners unsupported). A probe on adjacent nongeneric `chat::UiState` rejects its wholly-public fields with E_STATE. Neither changes the host or weakens construction guards. Evidence: docs/evidence/lifecycle-state-probes.json; human-readable request: docs/upstream/lifetime-state-request.md. Existing HUD/UI remain usable, but per-client ownership/session lifecycle is unfinished. User requested stopping on concerns; raise this tool contract gap before extending/pinning another tooling change. No new upstream message has been sent.

## Owned native client runtime

User explicitly directed continuing until the complete plan is done, including the reported tooling dependency. Implemented local development tool commit e83e49f4ceca0dbb3156617d6d86f3996c2341cc atop PR #2: state supports lifetime-only owners without weakening bridge/type/const-generic or layout/public-construction guards. Constructor transformations append only the new initializer to visible literals and preserve original macros/`?`; hidden macro constructors must fail the mandatory staged Cargo check. Exported the change as tools/mixin-patches/0001-lifetime-state.patch with SHA-256 in compatibility.json. Staging reconstructs and verifies the patched tool from the clean base in target/mixin-source; neither reference checkout is edited or used dirty.

Replaced the thread-local runtime with an owned Arc/Mutex state on each Game. Temporary handle clones end the Game field borrow before host effects; all input/HUD/GUI adapters use that instance. The AST audit now validates the state declaration, removes only its exact field, final constructor initialization, initializer and lifetime-correct accessors, and restores the original host AST alongside the existing hooks/module. Added negative initializer audit coverage and independent runtime ownership/move coverage.

Validation: all 70 tool CLI integration tests passed, tool fmt/Clippy passed; 33 runtime + 4 audit tests and 33 emitted tests, mod fmt/Clippy passed. Exact native state plan/apply/audit and actual pinned host check passed. Optimized host binary built from the same production source (the new ownership regression test was added under cfg(test) afterward). Re-ran real settings/profile/chord/panic/restart/corrupt-file scenarios on both execution paths, all passed with clean exits. Evidence: docs/evidence/client-ownership-validation.json.

Public native packaging is explicitly gated: the launcher cannot apply a development tool patch from a mod bundle, so tools/bundle.py refuses a misleading artifact while patches are configured. A published compatible tool pin remains a release dependency. No new upstream issue/PR/message has been sent. Continue with session generation/invalidation and transient cleanup before stateful gameplay; the full specification and complete module/UI parity remain unfinished.

## Session generations and real transition cleanup

Added typed client session epochs, generation-qualified entity handles and context/death observation. Added seven native transition hooks (open/close, dimension, respawn, join/leave and remote dimension replacement). Invalidations release held/chord state, close owned GUI when appropriate and retain ordinary toggle preferences. Profile replacement and panic use the same cleanup path. No world names/addresses are included in mod epoch diagnostics. Repeated unchanged frames do not churn generations. This establishes the lifecycle dependency; future action/rotation/inventory/packet systems still need their own cleanup integration and real scenarios.

Validation: 35 runtime + 4 audit tests, 35 emitted tests, fmt/Clippy, exact 17-hook/state/module audit, pinned host check and optimized executable build passed. Actual native lifecycle scenarios passed cleanly on the integrated server: Nether travel, kill/death, UI respawn, pause, save/quit and second-world open, with held FPS release, retained coordinates preference, reactivation in next world and strictly increasing epoch diagnostics. Inspected next-world capture. Evidence: docs/evidence/lifecycle-validation.json. Native manifest binding rules rejected an enum literal binding during implementation; moved constants inside small typed helpers instead of widening the binding contract.

Continue the shared registry/action ownership and retained UI/settings/HUD behavior, then the full inventory/combat/movement/packet/AI feature plan. No complete module/visual parity or distribution claim is made.

## Rich coordinate layouts and live compass

Replaced fixed per-module booleans/bindings with a registry of implemented module states. Added actual Compass registration/binding/persistence/UI. Coordinates now render live biome text, direction arrows and dividers with horizontal/vertical source dimensions. Biome lookup uses actual player-height client chunks as the explicit modern 3D interpretation. Compass draws a wrapped live-yaw strip with 5-degree ticks, cardinal/15-degree labels, center arrow and heading. FPS follows its fixed 50x20 centered frame. Pure layouts accept actual host font measurement.

Added a shared host-specific HUD painter support module used by both gameplay and editor previews. Updated the audit to verify all declared support module sources against current editable source (including expanded runtime) and restore every exact module, rather than assuming one. No unimplemented catalogue entries are registered. Source geometry is authored; copied fonts/image assets are not bundled, and exact visual/localization parity remains open.

Validation: 38 runtime + 4 audit tests, 38 emitted tests, fmt/Clippy, exact native 17-hook/state/two-module audit, actual pinned host check and optimized build passed. Native detail scenarios passed on both host paths with all four cardinal headings, biome/coordinate layouts, Compass bind/GUI toggling, restart and F1 captures. Inspected north/horizontal captures. Existing HUD drag/snap/scale/restart and bound movement/attack isolation scenarios were rerun on both paths and passed cleanly with the new painter. A first detail scenario used the wrong yaw JSON path; corrected to actual player.yaw. Evidence: docs/evidence/hud-details-validation.json; specification: docs/specs/hud-layouts.md.

Continue retained rendering/GUI widgets and shared gameplay ownership, then the remaining complete feature ledger. Module rows remain implemented-core, not full validated parity. Public launcher packaging still needs a published tool pin containing the development patch.

## NoHurtCam native render module

Added the actual retained NoHurtCam module with common activation/bind/profile/UI behavior and no invented HUD-placement settings. A narrow cancellable HEAD on Game::bob_matrix dispatches to the host's existing camera math with a copied render snapshot and suppressed hurt phase. Actual health, timers, options and physics remain untouched; view bobbing and death roll are retained. Disabling continues through the original method. Specification: docs/specs/no-hurt-camera.md.

Validation: 38 runtime + 4 audit tests, 38 emitted tests, fmt/Clippy, exact 18-hook/state/three-module audit, pinned host check and optimized build passed. Two actual embedded native camera tests passed (`cargo test ... --bin horizon-client game::vape_camera::tests`), checking hurt removal, retained view bob/death and unchanged input snapshot. Real damage/GUI/bind/restart/panic scenarios passed on both host paths and exited cleanly. Inspected enabled-hurt capture. The first integrated-server scenario observed health before the asynchronous server update; fixed it to wait for authoritative damage/hurt state. Evidence: docs/evidence/no-hurt-camera-validation.json. Module remains implemented-core while full shared UI/icon fidelity is open.

Continue shared action/inventory ownership and AutoTool's full settings/state machine, without pruning weapon swap, delays, guards or interruption cleanup. Other UI/HUD/render modules and all remaining phases stay in scope.

## User scope change — exclude AI behavior

Removed AI behavior from plan.md's retained features and implementation/release gates. SilentAura remains in scope with PID and its other non-AI behavior. Marked the AI submode, both AI model options and the cross-cutting inference/assets row excluded-approved. Inventory regeneration enforces those approved exclusions while preserving historical source discovery and all other implementation evidence. No AI runtime code or assets have been implemented, so no runtime removal was necessary. This decision supersedes prior progress references to future AI work.

Validation: regenerated the static inventory twice and verified stable ledger/discovery output, four approved AI exclusions and retained PID/module status. No game test is needed for this scope/documentation change. The rest of the full implementation plan remains active.

## AutoTool hotbar/action baseline

Added typed bounded hotbar slots, generation/owner/priority/serial leases, conditional selection actions and stale/user-change authorization checks. Implemented AutoTool's pure selection/delay/swap-back/guard state machine and all nine retained settings, with no dummy options. Pending actions and claims reset on disable, profile/panic, world/session and context transitions. Added friend-use behavior for inventory guards through the existing local people data. Native adapters snapshot nine actual slots/target/tool stats, use host metadata/enchantment calculations, and select through the same field and packet ordering as normal host hotbar input. No inventory items are moved or simulated. Specification/modernization details: docs/specs/auto-tool.md.

Validation: 45 runtime + 4 audit tests, 45 emitted tests, fmt/Clippy, exact 19-hook/state/four-module audit, pinned host check and optimized build passed. Actual AutoTool baseline scenarios passed cleanly in both host paths: stone broke in eight ticks with a cobblestone drop, diamond pickaxe durability changed while the golden pickaxe stayed unused, swap-back ran, manual hotbar input canceled restoration, panic stopped switching, GUI enable and restart preferences worked. Inspected manual-selection capture. Fixture failures were corrected by creating the platform before the final teleport, waiting for block updates and clicking within the real centered World sidebar rectangle. Evidence: docs/evidence/auto-tool-baseline-validation.json.

AutoTool and hotbar arbitration rows are implemented-core, not fully validated. Continue native weapon/guard/context interruption cases immediately, then remaining inventory transaction adapters/modules and the rest of the retained plan. AI remains explicitly excluded by the latest user decision.

## AutoTool option/interruption scenarios

The already-running expanded AutoTool suite completed before the user's testing preference changed. Fourteen fresh native scenarios passed across the two host paths: pending cancellation on disable/menu, no replay across dimension changes, sneak/use/recent-damage guards and cooldown expiry, mouse requirement disabled without synthetic attacks, weapon swapping enabled/disabled, instant/delayed selection and Sharpness changing the preferred weapon. These used the 2f0b433 implementation. Evidence: docs/evidence/auto-tool-guards-validation.json. Nearby-player/friend threat combinations and cross-module combinations remain open.

User now requests implementation focus with fewer tests and explicitly permits subagents when optimal. Keep quick compile checks as needed, defer broad gameplay/visual suites until larger feature batches are implemented, and preserve final validation gates. A worker is implementing retained UI editors and then the macro engine while root continues modules/adapters. AI remains excluded.

## Typed editor implementation batch

Worker implemented retained choice popups, quantized drag number sliders, ordered dual-handle range sliders, ARGB channel popup sliders/swatches and click/drag text caret selection. Existing Paint/Action APIs are preserved. Pointer text placement currently uses compact character-cell metrics; exact proportional-font placement remains open and documented in docs/specs/typed-editors.md.

Validation at this stage is quick offline workspace cargo check, rustfmt and whitespace checks only. Gameplay/visual regression is deferred under the user's implementation-first preference; these edits are not promoted to fully validated parity. The worker continues the macro engine independently while root implements more live HUD modules.

## Widgets, local macros and inventory implementation batch

Following the user's request, implementation is now batched ahead of validation. No new gameplay/visual scenarios or broad test suites were run for this batch. Quick runtime/native compilation and exact source staging remain the integration checks; compile evidence does not promote any row to `validated`.

Implemented four additional native HUD modules: Clock (analog/digital/date/24-hour), Keystrokes (key/mouse styles, spacebar, CPS-only), Armor Status (host item models, compact/detailed durability/broken warnings), and Potion Status (actual effects, positive/negative filters, duration/progress). Gameplay and editor use the same painter/snapshots. Registry/binds/profiles/layout settings are connected. Authored icon geometry, typography, localization and platform date conventions remain parity work. Specification: docs/specs/hud-widgets.md.

Implemented local profile macros with a bounded engine, named physical chords, command/item classification, randomized delays/double clicks, hotbar ownership, manual-selection interruption and cleanup. Added a native Macros editor with create/update/remove, binding capture and delay options. Native effects use the existing chat/command path and normal remote use-input queue or local item-use path. No backend or OS automation is involved. The fishing-rod early hook shortcut and custom/localized item-name matching remain open; regular delayed fishing-rod use is connected.

Implemented AutoArmor, Refill and ChestSteal planners and native dispatch using live menu contents, fingerprints/session/state IDs, the normal local/remote menu click pipeline, and a serialized frame-based randomized-delay scheduler. AutoArmor scores actual host armor attributes/protection. Refill opens/closes inventory and honors its retained item/arrangement options; ChestSteal honors menu/best/keep/shuffle/blacklist options. Open/close behavior uses the normal inventory screen lifecycle. Pending clicks require changed live state; a queued/sent click is never called server acceptance. Harmful splash potion classification and exact reference scoring/selection parity remain open. Creative inventory automation is currently guarded out pending its distinct menu protocol. Specifications: docs/specs/inventory-planners.md and docs/specs/inventory-host.md.

Validation: runtime workspace cargo check passed; exact native plan/apply/audit passed (19 HEAD hooks, one owned state, six support modules), and pinned horizon-client cargo check passed. A separate current-source audit confirmed the staged sources still match. Evidence: docs/evidence/widgets-inventory-macros-compile.json. No executable rebuild, gameplay suite or visual test was run. The seven new module rows and macro feature are implemented-core only; full plan and parity gates remain open.

## FastPlace, Fullbright and inventory metadata

Added FastPlace with retained All/Blocks/Projectiles filters (either hand) and 0–4 tick delay (default 1). It only shortens the existing host repeat-use delay, preserves item cooldowns/placement rules and yields to active item macros. It runs at the existing client tick hook, with all gameplay guards. No synthetic use is produced. Fixed the initial worker draft's default/timer/numeric extraction during integration before commit.

Added Fullbright's default Night Vision and Gamma modes, Gamma-only Fade, live renderer ownership/restoration and immediate world/profile/panic cleanup. Night Vision is a client render override rather than a fake gameplay potion; real potion effects and saved options remain untouched. Gamma retains 0.4/10ms fading toward 10.0. Shader-pack-specific uniforms and real visual parity remain open (docs/specs/fullbright.md).

Replaced the initial inventory potion-ID approximation with actual decoded potion contents: Refill selects splash healing/regeneration and explicit soups; ChestSteal recognizes the reference's harmful splash effects. Inventory requests now verify the carried cursor fingerprint, and local revision fingerprints include item IDs and cursor contents. Macro chords accept unrelated held movement keys while still requiring a physical edge on one of the bound keys.

Validation: runtime cargo check and exact native stage/audit passed (20 HEAD hooks, one state, seven support modules); pinned horizon-client cargo check passed. No tests/gameplay/visual suites run, per the implementation-first preference. Evidence: docs/evidence/fast-place-fullbright-compile.json. Fullbright/FastPlace are implemented-core; complete module parity and the full plan remain open.

## AutoFish, Clear Water and input delays

Added real AutoFish cast/reel/recast behavior, ground/caught options, hotbar rod replacement and delayed main-inventory refill. Native bite detection reads actual local/remote DATA_BITING. A HEAD observer retains only this client's authoritative hook-target metadata in session-owned mod state, enabling remote caught-entity behavior and the macro fishing shortcut without editing Horizon's hook model. Rod replacement uses normal menu transactions and waits for changed revision after sending. Remote on-ground state is not mirrored by the pinned host; full remote Recast-ground fidelity remains open (docs/specs/auto-fish.md).

Extended shared claims to use-input and container resources. Macros have priority over fishing use; fishing/refill/armor/chest actions serialize container ownership, and tool preemption invalidates lower-priority hotbar claims. Shared combat guards now survive AutoTool being disabled or a menu opening; only session cleanup resets them. Normal macro completion restores the selected slot; safe GUI/focus/panic restoration remains a follow-up.

Added Clear Water using a guarded cancellable HEAD and preserved pinned native fog calculation. It clears only underwater environmental fog to the existing terrain distance, preserves native colors/caps and leaves blindness/darkness intact. The attempted RETURN approach was rejected by the tool's closure guard; the implemented HEAD keeps the original body for every disabled/non-water case. The temporary unused RETURN-audit experiment was removed.

Added NoJumpDelay and NoClickDelay against the actual native jump gate and attack-miss timer, under gameplay guards. The obsolete NoClickDelay 1.8.9 gate is explicitly modernized against Horizon's unified current miss timer; normal combat cooldowns and collisions remain host-owned.

Validation: runtime cargo check, exact native stage/audit (22 HEAD hooks, one owned state, nine support modules) and pinned client cargo check passed. No gameplay/visual suites or broad tests run. Evidence: docs/evidence/fishing-water-delays-compile.json. All four module rows are implemented-core only; complete plan/parity/distribution gates remain open. BlockOverlay source exploration is unregistered pending a complete geometry insertion path; it is not claimed implemented.

## Current batch close-out and documentation handoff

At the user's request, finished the current macro-cleanup work and stopped starting new features. Macro completion and safe GUI/focus/panic/profile cleanup now emit a separate restoration effect. A valid same-session hotbar claim and unchanged selection are required; manual selection (including after cleanup was queued), preemption, death and world/dimension/connection replacement discard stale restoration. Owned use input is released. Added three focused runtime cases for menu cleanup, manual selection and panic versus dimension changes.

Updated README.md, plan.md, decisions, the complete hook catalogue, macro specification and feature evidence. New docs/status.md lists all 18 connected modules, actual evidence levels, compatible resource path, unfinished fidelity/dependencies and ordered next work. AI remains excluded; the rest of the full plan remains open. Historical prototype/pending notes above are superseded only where a later milestone provides evidence.

BlockOverlay remains unregistered. Moved its partial outline/options code out of shipping source paths into documentation-only drafts, preserving the exact proposed fishing-line outline hook and transparent-fill/tool capability dependency in docs/specs/block-overlay.md. These drafts were not compiled or gameplay validated and do not promote the feature ledger status. No new mixin-tool patch or host source change was made for them.

Close-out verification: 48 runtime tests and 4 audit tests passed; workspace formatting and Clippy (all targets, warnings denied) passed. Corrected six lint findings in the recent batch without broadening feature scope. Exact final native stage/audit passed with 22 HEAD hooks, one owned state and nine support modules, restoring original host ASTs and other input hashes. The final pinned-client compilation result is recorded in docs/evidence/macro-cleanup-closeout.json. No new executable build, game/visual suite, remote scenario or distribution validation was run. The adjacent Horizon checkout has unrelated working-tree changes; exports still use only the immutable pinned commit under target, and no adjacent changes were made here.

## Visible isolated manual testing

In response to the user's usability/testing question, rebuilt the current native client from the close-out runtime (source commit 3f0462a). Exact staging/audit passed again; optimized fast-profile build passed (1m17s compile, existing 17 dead-code warnings). This replaces the older executable under target/host-cargo/fast/horizon-client. No new game execution or visual/gameplay validation is claimed.

Added tools/play.py as a visible manual entry point using the existing NativeSession isolation. Each invocation allocates fresh homes and working directory under target/scenarios/manual-*, uses approved prepared resources read-only, opens a normal survival world, retains its log/world/preferences for inspection, and closes only its owned process. Optional --creative is available; the three inventory automation modules require survival. CLI help passed. The development build has audio/controllers disabled. README and docs/status.md now include the exact launch command and controls. Evidence: docs/evidence/manual-playtest-build.json.

## Targeting and rotation primitives (partial batch)

Added pure session-qualified target filtering and distance, yaw, armor, threat and health ordering, plus bounded shortest-path yaw/pitch stepping. Candidate input explicitly carries friend, enemy, team, visibility and health observations; none is yet wired to native entity snapshots. Mixed player/non-player armor or threat sorting falls back to distance for the whole eligible set: the reference pairwise fallback can be non-transitive, so this is an explicit deterministic modern interpretation. Reference AimAssist maps Threat to its armor-value comparator and Armor to its equipment-value comparator; host score construction must preserve that mapping when connected. No dependent module or rotation/input/action host hook is implemented in this slice.

Validation: workspace fmt and Clippy passed; 51 runtime and 4 audit tests passed, including three new focused tests; emitted payload 51 tests passed. Exact native stage/audit passed (22 hooks, one state, nine support modules), and pinned horizon-client cargo check passed after correcting a payload namespace import. No executable gameplay scenario was run. Evidence: docs/evidence/targeting-foundation.json. The feature ledger is unchanged because these isolated primitives do not establish an integrated feature. Continue live entity snapshots, reference score calculation, rotation ownership and normal host action/input paths before enabling combat modules.

## Sprint host-input baseline

Registered Sprint and its default-off Cancel Invis setting. The existing client tick adapter feeds the host sprint key used by local and remote movement, tracks its per-client synthetic ownership and preserves a physically held key during cleanup. Host sprint eligibility and movement remain in the normal native path. This is an incomplete baseline: shared movement arbitration, Scaffold integration, reference condition parity and controlled-input interactions remain open. No live targeting/rotation snapshots or other requested modules were added.

Validation: workspace formatting and Clippy (all targets, warnings denied) passed; 52 runtime and 4 audit tests passed, including a focused per-client ownership/defaults test; 52 emitted runtime tests passed. Exact stage/audit passed with 22 hooks, one state and nine support modules; pinned client check result is recorded in docs/evidence/sprint-core.json. No executable build or resource-backed scenario was run. Sprint is implemented-core only; no full port or host validation is claimed.

## World render foundation batch

Added host-independent world-space line/box primitives and a bounded projectile
integrator. The integrator applies the reference's 0.99f drag before gravity,
accepts a host collision query, stops at the returned impact and caps work at
4096 steps. Returning the impact position instead of the reference's
post-collision full-step vertex is an intentional modern interpretation; the
caller must select the nearest block/entity impact. This is a foundation only:
there is no native line adapter, entity/block snapshot, world-text or filled
geometry path, projectile launch/collision adapter, module registration or
visual validation. None of the assigned feature rows has been promoted.

Validation: 52 runtime tests (including four new focused cases), four audit
unit tests, 52 emitted-payload tests, rustfmt and workspace Clippy with warnings
denied passed. Exact native stage/audit passed (22 HEAD hooks, one owned state, nine support
modules); the pinned client cargo check passed. No game executable or resource-backed scenario ran.
BlockOverlay's transparent-fill boundary remains unresolved.

## Inventory consumable Refill fidelity batch

Corrected Refill hotbar-clear allow-list handling to retain one stack per item,
initialized scatter's random state so it does not remain zero, and wait for an
empty user cursor before starting a new transaction. Existing revision and
container claims still govern each click. The optional reference double click,
custom item matching, remaining inventory modules, and host scenarios remain
open. No new module or full port is claimed.

Validation: 51 runtime and 4 audit tests passed; 51 emitted payload tests,
formatting and Clippy (all targets, warnings denied) passed. Exact native
stage/audit passed with 22 hooks, one state and nine support modules; the pinned
client cargo check passed. No game execution was performed.

## HUD client Panic batch

Added Panic as a bindable Utility module, retaining the existing F10 default. The reference's optional Re-enable setting records the active modules and restores them on the next activation; a module change or session/profile transition clears the pending restore. Panic remains momentary, and imported profile state cannot trigger it. Reference default visibility remains open. No other HUD family modules, Text GUI or ClientSettings fidelity are claimed in this batch.

Validation: workspace formatting and Clippy (all targets, warnings denied) passed; 49 runtime and 4 audit tests passed, including a new restoration/invalidation case. Final payload tests passed (49); exact native stage/audit passed (22 HEAD hooks, one owned state, nine support modules), and the pinned client cargo check passed. No game executable or real host scenario was run, so Panic is implemented-core, not validated.

## HUD helper and legacy mouse triage

Reviewed MouseDelayFix against the pinned host's current-orientation attack rays and classified its 1.8.9-specific interpolated-look workaround as not applicable. Classified ScoreboardVisibleScorePredicate as an internal helper rather than a separate module; its owner filtering remains required by the unfinished Scoreboard. Details and limits are in docs/specs/hud-triage.md. No HUD module is newly registered and no host scenario or visual parity is claimed.

Validation: workspace fmt and all-target Clippy passed; 51 runtime and 4 audit tests passed, as did 51 emitted-payload tests. Exact staging and audit passed with 22 HEAD hooks, one owned state and nine support modules. Pinned-client cargo check passed. No executable game scenario was run.

## World-line host integration and partial StorageESP

Registered an initial StorageESP module with real loaded block-entity
enumeration and chest/furnace color and toggle settings. A cancellable HEAD on
`Game::fishing_line` preserves the pinned host fishing lines and appends
world-space outlines to the real renderer's depth-tested line batch. The
normal module registry, binds, profiles and panic apply. The specification in
`docs/specs/storage-esp-baseline.md` records the copied host source hash and
substantial missing behavior. This is an initial partial module, not parity:
fill and through-wall rendering, other containers and controls, open-chest
handling, model bounds, and double-chest behavior remain open. All other
requested render modules, entity/camera snapshots, text/quads and collision
queries remain unfinished; no shared targeting adapter was introduced.

Validation: 53 standalone runtime tests, four audit tests, 53 emitted-payload
tests, formatting, and workspace Clippy with warnings denied passed. Exact
native stage/audit passed with 23 HEAD hooks, one owned state and ten support
modules; pinned host client cargo check passed. The initial flattened-payload
import failed the host check and was corrected before the successful rerun.

The optimized pinned client and control tool built successfully. Fresh isolated
resource-backed integrated-server chest scenarios completed
and exited cleanly; enabled captures visibly showed the outline, and the
integrated disabled capture showed its removal after the binding toggle.
Artifacts remain under `target/scenarios/storage-esp-nlz84kyn` and
`target/scenarios/storage-esp-znyv8l1n`; they are not committed. The first
integrated attempt failed because its block-targeting call ran before the
server's block update arrived; the final scenario uses a fixed camera and was
rerun in a fresh home. These tests do not validate furnace, occluded storage,
other features or reference parity.

## AutoTotem survival transaction baseline

Added a host-connected AutoTotem baseline. It observes the actual offhand,
opens the survival player inventory when configured, and swaps the first
available totem through the normal menu engine using the shared container
claim, cursor fingerprint and revision gate. It closes only an inventory it
opened itself. Inventory-only and open/close options and a delay range are
persisted. Creative is guarded out. Silent opening, randomized slot choice,
extra timing randomization, the count display, and actions without a visible
inventory remain unfinished; this is not full reference parity.

Validation: 53 runtime tests, 4 audit tests and 53 emitted-payload tests passed;
formatting and all-target Clippy passed. Exact native stage/audit and pinned
client check results are recorded with this milestone. No game scenario was
run, so the feature remains implemented-core.


## HUD resource-name localization

The coordinates biome and potion effect labels now resolve their resource keys through Horizon's active language, falling back to readable resource IDs if a translation is absent. Namespace handling is covered by a focused runtime test. This is a partial localization improvement, not full HUD or client localization; translated glyph coverage and real host language scenarios remain open.

Validation: formatting and Clippy (all targets, warnings denied) passed; 50 runtime tests, 4 audit tests and 50 emitted payload tests passed. Exact native staging/audit passed (22 HEAD hooks, one owned state and nine support modules), and the pinned client cargo check passed. No game or visual scenario was run. ClientSettings, Text GUI, icons, typography and Windows date conventions remain unfinished.

## Movement-input and Parkour work in progress

Started a per-tick input request resolver and routed the existing Sprint injection through it. Added an experimental Parkour adapter that checks the host player collision box at the current position and one block ahead, and temporarily presses jump when both checks are clear. Its ownership cleanup preserves a physically held jump key. This is not a complete shared movement arbitration layer: other axes, competing module requests, controller input, lifecycle interactions and real host behavior remain to be integrated and validated. SafeWalk, KeepSprint, WTap, NoSlowdown and AutoLadder remain unimplemented. Parkour is not claimed shipped or validated.

Workspace formatting and Clippy passed; 53 runtime and 4 audit tests passed. The first exact native stage/audit and pinned-client check passed for the input foundation before Parkour was added; the updated exact stage/audit (22 hooks, one state, ten support modules), emitted 53 tests and pinned-client check also passed. No resource-backed scenario has been run for this work.

## Parallel implementation round integration (2026-10-29)

Ran combat/movement, render, inventory and HUD/UI workers concurrently in separate worktrees and merged their branches into main. Shipped this round: Sprint (baseline native sprint input), Panic (configurable bind and optional re-enable), partial StorageESP (depth-tested chest/furnace outlines through the world-line pipeline, with integrated-server host scenarios), partial AutoTotem (guarded survival offhand swap), experimental Parkour (host collision query + jump input), Refill selection/scatter/cursor fixes and localized biome/potion HUD names. Added unconnected groundwork: targeting filters/sorts/rotation stepping, world line/box/projectile primitives, clicker Normal/Extra timing and an initial movement-request resolver. Triaged MouseDelayFix (not applicable on the pinned host) and the scoreboard predicate (internal helper).

Most worker assignments ended well short of scope; AimAssist, TriggerBot, both clickers, SafeWalk/KeepSprint/WTap/NoSlowdown/AutoLadder, ESP/Tracers/Nametags and the other render modules, InventoryManager and the consumable modules, ClientSettings, Text GUI and the HUD-module family remain unimplemented with no external blocker identified. docs/status.md lists the remaining work per area.

Merge fixes: unioned the ModuleId registry (23 modules), combined the world-lines and parkour mixin support modules, and replaced an inner doc comment in the clicker timing file that xtask staging rejects. Updated hooks.md for the parkour support module.

Validation on integrated main: fmt and all-target Clippy (warnings denied) passed; 67 runtime, 4 audit and 67 emitted-payload tests passed; exact native stage/audit passed with 23 HEAD hooks, one owned state and 11 support modules; pinned client cargo check passed. The optimized executable was not rebuilt after the merge and no post-merge game scenario was run. Evidence: docs/evidence/parallel-round-integration.json.

## Post-merge validation, re-pin and shared input/inventory recovery (2026-10-29)

Re-pinned Horizon from `e1b2b0b` to Nightly `9669600` (`nightly-source/2026-10-28-9669600`, which includes the stable hook points and Windows native builds). All 23 hooks resolved unchanged, the official stage/audit/check passed and the source hashes were updated. Main HEAD `c6af857` was also evaluated: it plans and compiles, but it isn't a tagged Nightly. The stable hook points fit only tick/frame/HUD; the remaining hooks have no stable equivalent. Details and the packaging time-box are in docs/decisions.md and docs/evidence/repin-packaging-eval.json.

Inventory transactions are now bounded. The gate resolves each click by its visible slot/cursor effect, a revision change without effect, or a 1.5 s deadline, and stays stalled after a no-op until content changes. Planners close only inventories they opened. A 5 s scheduler watchdog recovers any planner that holds the container claim without progress. AutoFish uses the same gate. This also removes a latent remote hang: a vanilla server sends no state-id change for a click that matches the prediction.

Movement input has one final writer. It works from the host's canonical keys and toggle mappings, records host key events through the `mapped_key` and `control_key_down` adapters, never reads raw Left Ctrl/Space, and hands owned axes back on screens, pause and unfocused frames. Sprint and Parkour are ported onto it.

`xtask build` writes a build identity beside the executable. `play.py` and all scenarios refuse stale or unidentified executables, which corrects the earlier "current client was rebuilt" ambiguity. New fresh-home scenarios: `tools/smoke_scenario.py` (integrated server) and `tools/lan_scenario.py` (controlled localhost LAN with two owned processes). They found an AutoArmor bug: vanilla armor attribute modifiers use slot groups, so every piece scored 0 and upgrades never happened. Fixed.

The ledger gains a `kind` column. `tools/ledger_triage.py` resolved all 243 "inherited/HUD; review" rows from the reference text: 28 modules, 43 submodes, 27 submodules and 145 helpers. Sprint, Parkour, AutoTotem, AutoArmor and Panic move to `integrated` with state-machine/cleanup/conflict fields. None is `validated`, because reference parity remains open. The module registry is now one table (`src/core/registry.rs`; the generated values were checked identical against the old matches), and `ui/gui.rs` is split into `gui/{mod,input,render}.rs`.

Validation: fmt, Clippy (all targets, warnings denied), 85 runtime + 4 audit tests, 85 emitted-payload tests. Exact stage/audit: 23 HEAD hooks, one owned state, 11 support modules. Optimized build and horizon-ctl rebuilt from the same stage. Scenarios on that build: integrated 27/27, LAN 16/16 (docs/evidence/postmerge-validation.json). Not covered: window focus loss, real keyboard rebinding events, switching between two different worlds, and third-party servers.

Not done this round: the entity snapshot/rotation, packet, camera/world-text foundations and their consumers (next round's worker table is in docs/status.md); moving tick/frame/HUD to stable hook points; the packaging owner decision (user) and launcher install proof; and splitting `core/mod.rs` beyond the registry (1750 lines).

## Build tooling fixes (2026-10-29)

`xtask build` now compiles `horizon-ctl` in the same cargo invocation as the client and records its hash (`control_sha256`) in the build identity. `native_session.verify_build` checks both executables. The audit compares the plan with the packed `target/bundle` snapshot that plan/apply consumed, not the live sources. The build identity is taken from that snapshot after staging, so editing sources during a build can neither fail the audit nor mislabel the result.

Verified by making an AST edit to `mixins/vape-rs/parkour.rs` during staging. The build succeeded, the edit was absent from the staged source, `verify_build` refused the build as stale while the edit existed, and accepted it after the revert. xtask Clippy (warnings denied) and its 4 tests pass; the integrated smoke scenario passed 27/27 on the rebuilt executables.

AGENTS.md now says milestones are committed directly to main, with branches/worktrees only for subagent or parallel-worker tasks. Removed about 2 GB of re-pin/packaging evaluation output and 30 uncited debugging scenario directories from `target/`. Scenario directories cited in docs/evidence and manual playtests are kept. Re-running `tools/stock_bundle.py` needs the evaluated horizon-mixins revision rebuilt first (`git archive` from target/upstream/horizon-mixins, then `cargo +1.95.0 build -p horizon-mixins-cli`).

## Entity snapshots, target filter and AimAssist (2026-10-29)

Started the next round's Worker A dependency inline. `targeting::entities` holds owned per-frame entity views: ids are paired with the session epoch, positions are interpolated at the render partial tick, each view carries the tick box, health, invisibility, held/worn items with armor and weapon scores, and line of sight. It also holds the reference rotation math (`RotationUtil.C/a/p/H/T`). `targeting::filter` ports `EntityTargetFilterValue`: its seven toggles, local friends/enemies, ignore naked/invisible/behind walls and the summary text. `inventory::item_limit` ports the `ItemLimitData`/`ItemHelper` groups (swords, axes, pickaxes, shovels, blocks, fists, food, potions, beds, `slotN`, id/display name). The host module `vape_combat` builds snapshots from `Game::mobs` (remote players named through `remote_player_names`), plus LAN guests when hosting.

AimAssist's Simple mode is a step-for-step port of `AimAssistRotationSubModule`, including its forces, velocity buffers, boosts, drift and sensitivity scaling, with all reference settings and defaults. It runs from a new `aim-assist-look` HEAD on `pad_look`, between host mouse look and render, and turns through the host `Entity.turn`. Disabling it, changing a setting, a session change or a non-interactive context clears its state. Adaptive mode is not ported. Teammate and bot checks wait for AntiBot.

Validation: fmt and Clippy (all targets, warnings denied) pass; 95 runtime + 4 audit tests and 95 emitted-payload tests pass. Exact stage/audit: 24 HEAD hooks, one owned state, 12 support modules. Pinned client check and fast build pass. New fresh-home `tools/aim_assist_scenario.py`: integrated 14/14. It covers no turn while disabled, behind a screen, with Mobs off, or without attack held under Require mouse down; turning to within 0.6 degrees of a NoAI zombie; and profile restore across a restart. Smoke regression: 27/27. Evidence: docs/evidence/aim-assist.json. Not covered: Adaptive mode, player and LAN-guest targets, remote servers, strafe increase, vertical aim, and friends, enemies and walls in the host.

Next: TriggerBot and the clickers on the same snapshot; SafeWalk through an edge back-off hook (Worker C); the packet boundary (Worker B); world text/camera (Worker D).

## SafeWalk, TriggerBot and Velocity (2026-10-29)

SafeWalk ports the reference move-only sneak flag. A library-side support module (`vape_safe_walk`) marks the local `PlayerMotion` from the movement writer before each tick. A cancellable HEAD on the host's `staying_on_ground_surface` then makes Horizon's own edge back-off run, without a sneak key, crouch pose or slowdown. Direction Check is ported.

TriggerBot is a full port of the reference tick/input state machine: 50 ms press gate, synthetic click and release, Require mouse down with Ignore activation click, Air crits, Shield check, Select first hit with its 1 s grace, mouse-over delay, extra delay, and early-hit and miss chances. It reads the client attack-strength ticker and clicks through the host input path (`vape_macros::attack_once`).

Velocity ports the entity-motion and explosion rules, delayed Ticks scaling, Kite mode, the facing checks and the reference `scaleMotion` truncation. The inbound-packet boundary is an observe-only HEAD on `handle_packet`, because its body has macros. Replacements land right after the host's own assignment, guarded by the exact received motion. Explosion packets use a cancellable HEAD on `remote_explode`.

Host scenarios found two bugs, both fixed. TriggerBot initially read the integrated server's `attack_ticks` and landed one hit in 40 ticks. A disabled AimAssist reset Velocity every frame through a shared reset; resets are now per module, with a regression test.

Validation: fmt and Clippy pass; 102 runtime + 4 audit tests and 102 payload tests pass. Stage/audit: 27 HEAD hooks, one owned state, 13 support modules. Host check and fast build pass. Fresh-home scenarios on one build (docs/evidence/combat-movement-round.json):

| Scenario | Integrated |
| --- | --- |
| TriggerBot | 12/12 |
| AimAssist | 14/14 |
| SafeWalk | 13/13 |
| Velocity | 10/10 |
| Smoke | 27/27 |

AutoClicker's engine (Normal/Extra/Extra+ timing, hold/release cycle, jitter, break blocks) is drafted in `docs/drafts/clicker.rs` but not yet registered. (Registered 2026-10-30; the draft was removed.)

## Single player on the integrated server only (2026-10-29)

At the user's request, the mod supports and tests single player only on Horizon's default integrated server thread. All scenarios, `play.py` and `scenario.py` lost their alternative-path options, and `native_session.py` pins `HORIZON_SERVER_THREAD=1` so an inherited environment can't switch modes. Three hooks that only ever fired on the alternative path were removed: Velocity's two local knockback hooks and `session-dimension`, whose callers run only in the server Game here. That leaves 26 HEAD hooks, one owned state and 13 support modules. Evidence, ledger and docs now record integrated-server and LAN results only.

Validation after the removal: fmt, Clippy, 102 runtime + 4 audit tests and 102 payload tests pass. Stage/audit: 26 HEAD hooks. Fast build passes. On that build: AimAssist 14/14, TriggerBot 12/12, SafeWalk 13/13, Velocity 10/10, smoke 27/27, LAN 16/16 and lifecycle 7/7. Lifecycle's dimension invalidation now comes from `session-remote-dimension`. Evidence: docs/evidence/combat-movement-round.json (`single_player_only_build`).

## Re-pin to Horizon main (2026-10-29)

Re-pinned from Nightly `9669600` to Horizon main `cc7bcbf` (781 commits; Minecraft 26.3 / protocol 777 and all 26 hook targets unchanged; `NATIVE_HOOKS_API` 2). The drift was small. `hud.rs` moved into the new `horizon-client-render` crate (still re-exported as `horizon_client::hud`), so its pinned hash path changed. Clear Water's copied `frame_fog` snapshot gained the three new `FogInputs` fields and the Horizon fog toggle.

Validation: fmt, Clippy, 102 runtime + 4 audit tests and 102 payload tests pass. Stage/audit: 26 HEAD hooks. Host check and fast build pass. Passing scenarios:

- smoke 27/27, LAN 16/16, lifecycle
- AimAssist 14/14, TriggerBot 12/12, SafeWalk 13/13, Velocity 10/10
- profile, NoHurtCam, AutoTool, AutoTool guards, StorageESP, `scenario.py`

TriggerBot first scored 7/12: on this main a NoAI zombie burns in daylight, and Fire Resistance did not stop that damage. The scene now runs at night with `spawn_mobs` off.

Failing: the GUI, HUD editor and HUD detail scenarios fail in the same way on the previous pin, so they were already stale (GUI clicks and drags at fixed coordinates no longer have the expected effect). The text editor scenario under `xvfb-run` also fails at a GUI-dependent step; it was not re-run on the previous pin. Evidence: docs/evidence/repin-main.json.

## Shippable .hnmod on the published mixin tool (2026-10-29)

At the user's request, the project now builds as a `.hnmod` that Horizon's launcher can build. This settles the open packaging decision (docs/decisions.md).

- The tool pin moved to published, unpatched horizon-mixins main `07dab17`. At Horizon `cc7bcbf` it plans all 26 hooks; the four macro-target rejections recorded earlier no longer occur. The lifetime-state patch, the PR #2 pin and `tools/stock_bundle.py` are removed. CI builds the bundle instead of the patch test.
- The runtime owner is the `client-owner` support module: one `Arc<Mutex<Runtime>>` per thread behind the unchanged accessor, which now returns the `Arc` by value. The stock tool cannot put state on `Game<'_>`, and no lifetime-free Game field has a struct-literal constructor it could extend. The audit now rejects any owned state; its state stripper and test are gone (3 audit tests).
- The mod id is `vape_rs`: the registry's ids refuse hyphens. The settings folder is still `native-mods/vape-rs`.
- `tools/bundle.py` now emits `dist/vape_rs-0.1.0-dev.hnmod` (42 source files), and Horizon's own `cargo horizon-mod check` accepts it. The new `tools/launcher_build.py` follows the launcher's `native_mods::build` from the `.hnmod`: `cargo install --git` of the pinned tool with Rust 1.99.1, the GitHub archive of `cc7bcbf`, apply, and a release build with `horizon-client/mods`. `VAPE_RS_BUILD=launcher` makes the scenario tools run that executable.

Validation: fmt, Clippy, 102 runtime + 3 audit tests and 102 payload tests pass. Stage/audit: 26 HEAD hooks and 14 support modules on `07dab17`; host check and fast build pass. The launcher-route release build passes smoke 27/27. On the fast build: smoke 27/27, LAN 16/16, lifecycle, profile, AimAssist 14/14, TriggerBot 12/12, SafeWalk 13/13, Velocity 10/10. Evidence: docs/evidence/hnmod-packaging.json.

Not covered: an actual installed `horizon-launcher native-build` run (it writes to a real launcher home), Windows and macOS, and a tagged Horizon pin for a public release. The GUI, HUD editor and HUD detail scenarios were already stale before this change and were not rerun.

## Classic V4 click GUI (2026-10-30)

The user asked for the GUI to match the reference's classic Vape V4 click GUI, so the single window with a sidebar was replaced by the reference's frame layout:

- **Navigation frame.**
  - A "VAPE V4" header with search, settings (gear) and save (sync) icons. Search filters modules inside the navigation frame.
  - Combat/Render/Utility/World/Inventory/Network rows with icons, then a MISC section (Friends, Profiles with the selected-profile badge, Macros).
  - Footer: a Favorites star and a HUD-editor icon.
- **Frames.**
  - Every category, Favorites, Profiles, Macros, Friends and client Settings is a 110-unit frame with an icon, a title and a collapse chevron. Frames are draggable, raise on click and scroll when they don't fit.
  - A newly opened frame takes the top of the shortest column and keeps that spot.
  - Positions, open state and collapse state persist in `ui.frames` (the old `ui.window` is ignored). A loaded document without frames, such as an imported profile, keeps the current layout.
- **Module rows.**
  - A click toggles the module, which is accent-filled when on. Binds show right-aligned.
  - The dots, or a right click, expand inline settings with a favourite star.
  - Setting labels now truncate to the room left by their value.
- **Profiles.** CREATE NEW and IMPORT, then a name entry with an arrow submit. Rows show the active profile in white. A dots menu offers save, rename, export and delete; delete still uses the confirmation modal. The reference's online PUBLIC button is replaced by local import.
- **Macros and Friends** use the reference's "Type item name" entry with an arrow, and friend/enemy buttons, a "Use friends" switch and person rows.
- HUD and legit modules are listed in the HUD editor's centred frame.
- Registry categories now match the reference: AutoArmor/AutoTotem/Refill → Inventory, AutoFish → World, Sprint → Combat.
- Icons are authored 7×7 pixel bitmaps, not the reference images.
- The adapter draws scaled, aligned host-font text.

The six GUI-driving scenarios (GUI, HUD editor, HUD detail, text editor, AutoTool, NoHurtCam) were rewritten for the new coordinates. The rewrite surfaced two problems:

- The HUD editor's shift-drag grabbed the overlapping Keystrokes preview rather than Coords. The scenario now presses clear of it.
- The FPS widget's toggle sits under the centred HUD frame, so the scenario toggles FPS from its frame row.

Validation: fmt, Clippy, 104 runtime + 3 audit tests and 104 payload tests pass. Stage/audit: 26 HEAD hooks and 14 support modules; host check and fast build pass. On that build, in fresh isolated homes, all of these pass: GUI (11 checks), HUD editor plus binding capture, HUD detail, text editor (private Xvfb display), AutoTool, NoHurtCam, lifecycle, profile plus corrupt profile, and smoke 27/27. Evidence: docs/evidence/classic-gui-validation.json. Ledger: client.ui, client.profiles and client.friends → `integrated`.

Not covered: Macros frame editing, header search, and frame drag/collapse/scroll in a real session (unit tests only); GUI scales other than 1 and windows other than 800×600. The Text GUI overlay and notifications are not ported.

## Clickers, Reach and blatant movement modules (2026-10-30)

New core modules, all compile-only:

- AutoClicker and RightClicker. RightClicker adds a start delay and a sneak-only option.
- Reach, in Normal and Advanced chance modes.
- HitBoxes and Timer.
- Fly, using the 45° strafe speed logic with vertical speed.
- NoFall, in Normal and AntiCheat. AntiCheat sends a MovePlayerStatus true/false pair.
- NoSlowdown, with an item whitelist and deferred knockback.

Fly, NoFall, HitBoxes and Timer sit in the "Other" category, which the GUI lists only on an exact name search. NoSlowdown is "Hidden" and never listed.

New host hooks:

- entity-pick: Reach and HitBoxes ray range and box expansion.
- remote-attack: the Reach post-attack hook.
- timer-advance: a scaled `FixedStep::advance`.
- no-slowdown: suppresses the item-use slowdown.
- fly-move: replaces `move_self`.
- send-state, plus send-state-ground (MODIFY_ARG on the `on_ground` argument of `position_sender.update`).

The xtask audit now also verifies MODIFY_ARG declarations: selector, argument, ordinal and require. It strips their `({ helper })(arg)` wrappers when restoring the AST. `clock.rs` gained a pinned source hash.

Validation:

- `cargo check --all-targets` passes.
- Stage/audit passes with 33 hooks (32 HEAD + 1 MODIFY_ARG) and 17 support modules.
- The pinned horizon-client check passes with warnings only.
- No game scenario was run; these are not validated.

Not ported:

- Reach Misplace.
- HitBoxes interact-at clamp.
- NoSlowdown's Sprint re-enable.
- NoFall's jump-key detail.
- RightClicker's use claim and offhand whitelist.
- Reach and HitBoxes for LAN guests.

KeepSprint stays deferred. Evidence: `docs/evidence/clickers-reach-blatant-compile.json`.

## Click GUI interface font and GUI scale release (2026-10-30)

Text:

- The click GUI no longer scales the bitmap game font. All text and edit fields are drawn in Horizon's bundled interface font (Geist, through `ui_theme::Ui`), rasterized at the final on-screen size.
- A new support module, `smooth-text` in `ui_theme.rs`, exposes the theme's crate-private measure and line drawing as `Ui` methods.
- Fills, text and clips are now placed directly in screen space.
- Truncation and caret placement use a proportional advance estimate for that font instead of a fixed 6-pixel cell.

GUI scale: the slider's value still tracks the drag, but the layout only rescales on release. Rescaling mid-drag moved the slider under the cursor.

Validation:

- `cargo check --all-targets` and 108 lib tests pass.
- Stage/audit passes with 33 hooks and 18 support modules.
- The host check and fast build pass.
- A fresh isolated-home screenshot shows the main, Combat and Settings frames with crisp text and untruncated labels at GUI scale 1.
- The scale-on-release behaviour was not exercised in a live session.

## HUD/Game legit groups; Time Changer, Weather, Anti-AFK, Step, WTap (2026-10-30)

Category fix: the old "Legit" category put NoHurtCam, Clear Water,
NoJumpDelay and NoClickDelay under HUD. The reference's `HudModuleGroup`
splits legit modules into HUD (Coords, FPS, Compass, Clock, Keystrokes,
Armor Status, Potion Effects) and Game (the rest). The registry now uses
those two categories, and the HUD editor frame has the reference's
Favorite/All/HUD/Game tab bar (`HudModuleSelectorFrame`), defaulting to All.

New modules (compile-only):

- Time Changer (Game): the client world's time of day follows the hour
  setting every frame (the day count is kept).
- Weather (Game): Clear zeroes rain and thunder strength, Raining sets rain
  to 1; the strengths saved on enable come back on disable.
- Anti-AFK (World): random start delay, then small view turns and 100-200 ms
  walks towards a random point within a block (Keep close returns to the
  origin); the user's movement keys restart the delay. Walks go through the
  movement writer.
- Step (Other): a transient +0.4 `step_height` modifier while on the ground
  and not sneaking.
- WTap (Combat): on a remote attack against a (vulnerable) player, with the
  chance, forward is released through the movement writer after the release
  delay and handed back after the re-press delay. The writer runs again at
  attack time so the release hits the attack's tick.

Not ported: the HUD editor search box; Step's position packets and timer
slowdown; Anti-AFK silent aim. KeepSprint stays deferred.

Validation: `cargo check` passes; stage/audit passes with 33 hooks and 19
support modules; the pinned host check passes. No game scenario ran. The GUI
scenarios that click HUD-editor rows need their coordinates moved 16 units
down for the tab bar. Evidence:
`docs/evidence/legit-groups-wtap-afk-step-compile.json`.

## 2026-10-30 — Speed, LongJump, AntiFall (compile-only)

New modules, all on the client tick HEAD next to Fly:

- Speed (Hidden, as in the reference): Bhop ports BhopSpeed's stages
  (0.25 ground start, 2.149 jump multiplier, 0.66 and 1/159 decay, the
  vertical-collision stage reset) and AntiCheat B ports MineplexSpeed (jump
  on vertical collision, 0.42 strafe). Speed levels add 0.15 each and Jump
  Boost adds 0.1 per level to the jump.
- LongJump (Other): Boost 4.1, with Toggle turning it off on landing; ports
  the base/air speeds, the 0.666 and 1/50 decay and the movement yaw.
- AntiFall (Other): Speed Check and Fall Dist; above the void past Fall
  Dist, one pending pre-motion and then a lagback up by the fall distance
  (horizontal motion and fall distance zeroed). The 250 ms window or landing
  clears it, and so does the server position packet (now observed in the
  inbound hook).

The Fly move hook now binds the host's move, and a NaN component keeps the
host's value, so Speed and LongJump replace only the horizontal move unless
they jump. Fly takes precedence, then LongJump, then Speed.

Not ported: LongJump's vine/ice surface factors, the effect-duration gates,
AntiFall's Freecam check (Freecam not ported). OmniSprint is empty in the
reference (no behaviour). Strafe needs AimAssist's current target exposed.

Validation: `cargo check` passes; stage/audit passes with 33 hooks and 19
support modules; the pinned host check passes with 0 warnings. No game
scenario ran. Evidence: `docs/evidence/speed-longjump-antifall-compile.json`.

## 2026-10-30: tiled GUI frames, StorageESP through walls, Game group moved to Render

User-requested fixes before the next plan batch:

- Click-GUI frames tile in a grid of 116-unit columns. Each frame sits
  directly under the one above it in its column, so expanding module
  settings pushes the frames below down instead of overlapping them.
  Dragging a frame floats it under the pointer; releasing drops it into the
  nearest column at the row under the pointer. `ui.frames` stores
  `column`/`row` (old `x`/`y` positions are ignored, except the HUD editor
  frame's). Newly opened frames go to the bottom of the shortest column.
- StorageESP outlines now draw through walls. The fishing-line hook marks
  them with a negative width; a new cancellable HEAD hook on
  `horizon_client::gizmos::camera_relative` (support module `vape_on_top`)
  removes marked lines from the frame's depth-tested set and appends them to
  its always-on-top set on the next call. `render` itself cannot be hooked
  (closures/`?` are rejected by the mixin planner).
- NoHurtCam, Clear Water, NoJumpDelay, NoClickDelay, Time Changer and
  Weather moved from the HUD editor's Game group to the Render category; the
  HUD editor tabs are Favorite/All/HUD.

Validation: `cargo check`, fmt and lib Clippy pass; stage/audit passes with
34 hooks and 20 support modules; pinned host check passes. No game scenario
ran (implementation-first request), so through-wall rendering and the grid
drag are compile-only.

## 2026-10-30: ESP, Tracers, StorageESP container types

- StorageESP covers the reference toggles and colours for chests, trapped
  chests, hoppers, furnaces (plus blast furnaces and smokers), dispensers,
  droppers and shulker boxes, identified by block name. Ender chests have
  no host block entity and stay pending (needs a block scan), as do fill and
  Outline open.
- ESP (`render.esp`, 3D mode only): through-wall boxes around other
  players at their interpolated position, grown by the HitBoxes expansion
  with "Hitbox" and HitBoxes on, plus the true box in the inverse colour at
  alpha 70 with "Show Normal".
- Tracers (`render.tracers`): through-wall lines from the first-person eye
  (one block ahead) to players, mobs and animals at eye height, with
  per-group toggles, distance ranges and colours, Color by distance, and
  Highlight if focusing (players looking at you within 5 degrees, using new
  `EntityView::look` head angles).
- Friend/enemy recolour settings (`friends.recolor`/`friends.color`,
  `enemies.use-color`/`enemies.color`) appear in the Friends frame and
  apply to ESP and Tracers.
- The runtime's `world_lines` builds all three; `world-lines-hook`
  converts them to host lines that go through the existing on-top path.

Validation: `cargo check`, fmt and lib Clippy pass; stage/audit passes with
34 hooks and 20 support modules; pinned host check passes. No tests were
added or run and no game scenario ran (implementation-first request), so
all of this is compile-only.

## 2026-10-30: Trajectories

- Trajectories (`render.trajectories`) predicts the held bow (drawn power,
  at least 0.1; "Ghost Bow Charge" draws a full shot while not drawn),
  snowball, egg, ender pearl, splash/lingering potion, experience bottle
  and trident (after 10 use ticks) with the modern launch speeds, gravity
  and pitch offsets, through the existing `world::predict` integrator.
- Each step stops at the host's block clip (`Game::clip_ray`) or the
  nearest live entity box grown by 0.3. The arc takes the aiming colour
  when it ends on an entity, whose box gets the target colour; otherwise
  it uses the trajectory colour with a small box at the landing point.
- Pending: the shooter's own velocity, crossbows, and the reference's
  exact aiming/target colour semantics.

Validation: `cargo check`, fmt and lib Clippy pass; stage/audit passes with
34 hooks and 20 support modules; pinned host check passes. Compile-only, with no tests and no game scenario.

## 2026-10-30: NameTags and ItemESP

- New cancellable HEAD hook `name-tags-hook` on
  `game::names::Game::name_tag_geometry`, with support module
  `vape_name_tags` placed in `names.rs` so it can call the host's private
  `name_tags` and `name_tag_quads`. Tags are drawn with the host font and
  background into the see-through set (through walls) and scaled about the
  camera, so a tag's size follows the reference scale without new geometry.
- NameTags (`render.name-tags`): players, animals and mobs groups with
  Health (half-hearts, coloured by fraction), Distance, Effects (absorption,
  currently always 0 because the host mob has no absorption field), Max
  Distance, Strength Indicator (weapon plus armor score against the local
  player's), Ignore Invisibles, Hide bots (no AntiBot yet), Auto Scale,
  Scale and Opacity (applied when not in line of sight). Friends show
  their alias and the friend colour. While players render, the host's own
  player tags are left out. Pending: equipment row and enchantment
  overlay, creative `[C]` for remote players, Calculate Effects.
- ItemESP (`render.item-esp`): tags over dropped items with names,
  `xN` counts, Distance, Group Items (proximity groups rebuilt each frame),
  Auto Scale, Scale, Whitelist Only and Allowed Items.

Validation: `cargo check`, fmt and lib Clippy pass; stage/audit passes with
35 hooks and 21 support modules; the pinned host check passes (its existing
private-interface warnings are unchanged). Compile-only: no tests and no
game scenario ran.

## 2026-10-30: Outbound packet modules

- New cancellable HEAD hook `outbound-packet` on `game::remote::Game::send`
  (every serverbound play packet the client sends to a remote server), with
  support module `vape_packets` in `remote.rs`. The decision core is
  `src/modules/blatant/outbound.rs`; the host keeps held packets in send
  order with due times and releases them directly to the session.
- Blink (`blatant.blink`, Utility): outgoing only; every packet held until
  Blink turns off, leaves the world or Auto send reaches Send threshold;
  Breadcrumbs every fifth held movement packet while moving, drawn as world
  lines. Pending: Bi-directional, Spawn fake, the GUI-screen stop.
- FakeLag (`world.fake-lag`, Utility): Latency holds each packet for Delay
  ms; Repel holds an attack on a living target whose hurt time is within
  ceil((Delay + 0..100 ms) / 50) ticks and everything after it until the
  deadline or the next attack. Pending: Repel's pre-tick hurt-time flush;
  Dynamic is 1.7-only in the reference.
- NoItemRelease (`combat.no-item-release`, Other): drops RELEASE_USE_ITEM in
  any screen, or when the held item matches Allowed items (swords, food,
  potions by default).
- PotionSaver (`blatant.potion-saver`, Other): drops movement packets while
  effects are active, on the ground, with no movement input.
- Regen (`blatant.regen`, Other): below Health x2 with food above 16, on the
  ground, not jumping, in water or riding, every fifth tick (tick count % 5
  == 1) sends 40 airborne status packets. Modern servers do not heal per
  packet, so this is a literal port with no expected effect there.

Validation: lib build, fmt and lib Clippy pass; stage/audit passes with 36
hooks and 22 support modules; the pinned host check passes (0 errors, the
existing private-interface warnings unchanged). Compile-only: no tests and
no game scenario ran.

## 2026-10-30: AntiDebuff; InvWalk and KeepSprint blocked

- AntiDebuff (`render.anti-debuff`, Render): every client tick, Remove
  Nausea and Remove Blindness take those effects off the local player's
  client effect list; Remove Slowness (with Remove Effects) takes off
  slowness and its `minecraft:effect.slowness` movement-speed modifier.
  Difference from the reference: Remove Blindness without Remove Effects
  is render-only there, but here it also lifts the client's blind sprint
  block, because the host reads blindness from the same list. No new hook;
  it runs from the existing client tick hook (`vape_legit::anti_debuff`).
- InvWalk is blocked on a host capability. `Game::tick` gates movement keys
  with a local `playing = screen == Playing` before building `Keys`, and
  the existing hook kinds (HEAD, MODIFY_ARG on a call) cannot reach it.
- KeepSprint is not ported. The host applies no client-side attack
  slowdown (vanilla's motion x0.6 and sprint stop in `Player.attack`), so
  the module has nothing to modify. Revisit if the host adds it.

Validation: fmt and lib Clippy pass; stage/audit passes (36 hooks, 22
support modules, unchanged); the pinned host check passes with 0 errors.
Compile-only: no tests and no game scenario ran.

## 2026-10-30: Cancellable inbound packets; InvWalk route

Rechecked blockers 2 and 3 against upstream. Neither horizon main
(`fca2169de`) nor horizon-mixins main (`5140cdf`) changes them, and no
open PR in either repo touches them.

- The inbound boundary was misdiagnosed. The pinned tool (`07dab17`) keeps
  macro bodies under cancellable HEAD too (its
  `cancellable_head_preserves_macros_on_continue_and_skips_them_on_break`
  test), as long as the helper returns `core::ops::ControlFlow<Result<()>>`
  spelled as the target writes it. `inbound-packet` is now cancellable.
  Every path still continues, so behaviour is unchanged. JumpReset,
  KnockbackDelay, Backtrack and Bi-directional Blink now need only
  holding and replay, not a host or tool change.
- InvWalk no longer needs a Horizon PR. Body-rewriting hooks can't reach
  `playing` inside `Game::tick`, because the function has closures and `?`
  (still true on mixins main). But both the local and remote paths pass
  their `Keys` to `MotionWorld::controlled_simulation_tick` (`Keys` is
  `Copy`), and `mapped_key` keeps `self.keys` filled behind every screen
  except chat and options. The planned route: the `Game::tick` HEAD
  records InvWalk keys in the `motion-flags` support module, and a
  cancellable HEAD on `controlled_simulation_tick` re-runs it once with
  them, behind a re-entry guard.

Validation: stage/audit passes (36 hooks, 22 support modules); the pinned
host check passes with 0 errors. Compile-only: no tests and no game
scenario ran.

## 2026-10-30: GUI frames reflow off-screen overflow

User request: tiled click-GUI frames reorder themselves when they run below
the screen.

- Each frame, after placement, a reflow pass measures every open frame's
  full unscrolled height (collapsed frames count only their header). A
  frame whose bottom would pass the screen bottom (6-unit margin) moves to
  the bottom of the shortest other column it fits in whole; the frames
  below it move up. Frames that fit nowhere stay and scroll as before. The
  frame being dragged is excluded. Moves change the stored `column`/`row`,
  so they persist with the next `ui.frames` save, like newly opened frames.
- Fixed newly opened frames always landing in column 0: the shortest-column
  choice read `panel_rects` after they had been cleared for the frame. It
  now uses the same measured heights. This was why
  `navigation_opens_category_frames_whose_rows_toggle_modules` failed on
  the previous commit.

Validation: 109 lib tests pass (new
`frames_past_the_screen_bottom_move_to_a_column_with_room`), fmt and
all-target Clippy with `-D warnings` pass; stage/audit passes (36 hooks, 22
support modules); payload tests and the pinned host check pass. No game
scenario ran.

## 2026-10-30: inbound packet holding and replay; JumpReset and KnockbackDelay

User request: hold and replay packets on the cancellable `inbound-packet`
boundary, replay through `handle_packet` with a guard, a bounded queue
flushed on disable/disconnect/world change, connection-critical packets
kept out, and JumpReset and KnockbackDelay on top.

- `vape_packets` now owns an inbound queue (256 packets). Replay calls the
  host's `handle_packet` with a thread-local guard so the hook steps aside;
  Velocity and the other observers still see replayed packets. Overflow
  replays the whole queue. A critical packet flushes the queue first and
  passes. Disable, disconnect, world open/close, respawn and dimension change
  flush through new calls in the session adapters; with the connection gone,
  the queue is dropped instead.
- KnockbackDelay (`modules/combat/knockback.rs`): holds the local player's
  velocity packet and everything behind it for the air delay (fewer than 3
  grounded ticks) or the ground delay, with chance, water check and the
  reference's 475 ms re-hit gap. JumpReset: remembers a suitable velocity
  packet, waits until the player's motion shows it, then taps jump through
  the movement writer (`Owner::JumpReset`) after the accuracy roll.
- Not ported or interpreted: JumpReset's `PotionRegistry.Z` check (unknown
  effect), the reference's hit counter (read as grounded ticks), and its
  target search (any player we face within 6 blocks).

Validation: fmt, all-target Clippy with `-D warnings`, and 113 lib tests (4
new knockback tests) pass; stage/audit (36 hooks, 22 support modules) and the
pinned host check pass with 0 errors. Compile-only: no game scenario ran, so
features.csv marks both `implemented-core`, not validated.

## 2026-10-31: Backtrack, Blink Bi-directional, Repel pre-tick flush

User request: build Backtrack and Blink's Bi-directional mode on the inbound
hold/replay, add FakeLag Repel's hurt-time pre-tick flush, and test ordering,
flush/drop rules and reconnect cleanup in a controlled LAN scenario.

- Inbound queue entries now carry an owner (KnockbackDelay, Backtrack, Blink)
  and a due time never earlier than the entry before (order preserved across
  owners). Limit raised to 1024. Blink holds everything non-critical until it
  sends; turning Blink off, switching to Outgoing only, or auto send releases
  the queue.
- Backtrack (`modules/blatant/backtrack.rs`): follows the target's true
  position through every move/sync/teleport packet, holds updates while the
  target backs off along the line of sight, flushes on a new/removed target,
  our own velocity packet, no target, or disable/world change. Draws the
  server-position box. Latency is a range setting.
- Repel: tracks attack-to-damage delays (hurt event/animation) and flushes
  held outbound packets in the client tick when the target's hurt time falls
  to the expected delay.
- `tools/inbound_hold_scenario.py`: LAN host + guest, isolated homes. 27/27
  checks: held chat order, flush before a teleport, drop on disconnect (old
  lines never replay, new connection holds from empty), Backtrack lag and
  convergence, chat order behind held updates, disable release, Repel hold
  and deadline, no panics.

Validation: fmt, Clippy -D warnings, 118 lib tests, payload test, stage/audit
(36 hooks, 22 modules) and host check (0 errors) pass. Not covered by a game
scenario: Repel's hurt-time flush itself (unit test only); Blink fake player
still not ported; blink inbound delay differs from the reference (critical
packets pass).

## 2026-10-31: re-pin to Horizon main 8f91f89, horizon-mixins 0e9229d

User request: bump the pins to the latest remote main.

- compatibility.json and the mixin manifest name Horizon `8f91f896a5d47d034318569940e775d8bd854bd6` and horizon-mixins `0e9229d88d7b6ab18add048de680d873f04cd9b5`; source hashes refreshed; the deleted `game/mod_input.rs` hash removed.
- `mixins/vape_rs/name_tags.rs` passes the new `unit` argument (`NAME_TAG_UNIT`) to `name_tag_quads`.
- KeepSprint's Horizon dependency (remote-attack slowdown, #3251) is now in the pin.

Validation ([repin-main-2026-10-31.json](evidence/repin-main-2026-10-31.json)): fmt, all-target Clippy `-D warnings`, 118 lib tests and the payload test pass; stage/audit (36 hooks, 22 support modules) pass; host check and fast build pass. Fresh-home scenarios on the new executable: smoke 27/27, LAN 16/16, inbound hold/replay (LAN) 27/27.

## 2026-10-31: render worker (branch worker/render)

Render modules on real host data, plus two new hooks (38 hooks, 25 support modules):

- `overlay-hook` (HEAD, `fov::draw_spyglass`) and support module `vape_overlay`: screen-space overlays from a projection built from the gizmos camera with the host's FOV, view bobbing and nausea spin. Used by ESP 2D (bounding box, health bar, name, background, priority-only), Health, Arrows, the NameTags equipment row and creative marker, SpawnerFinder and MurdererFinder.
- `esp-outline-hook` (cancellable HEAD, `glowing::mob_outline`): ESP Outline goes through the host's glowing-outline pass.
- `vape_remote_tab`: player-list display names and game modes (creative marker, Use Displayname).
- StorageESP: fills, ender chests and shulkers (host block entities), outline-open. Explosions: TNT fill. Tracers: player/enemy/bot filters.
- Trajectories: vanilla shooter motion (horizontal only on the ground), loaded crossbows (arrow 3.15, firework straight 1.6 with no drag), drag-parameterised prediction.
- Search: StringList `id[=AARRGGBB]`, range, only-caves, tracers. Loaded chunks are scanned two per frame, sections skipped with `may_hold`, and the state match is cached. The cache resets when the query changes.
- SpawnerFinder: spawner block entities (`next_data().id()`), mob whitelist, distance-scaled label.
- MurdererFinder (World): players holding a listed item, cleared on world change; the chat callout is not ported.
- PropHunt (World): falling blocks (interpolated) and inbound `BlockUpdate` positions for 200 ticks, boxed and filled.

Validation (after merging main): fmt, all-target Clippy `-D warnings`, 148 + 3 lib tests and the payload test pass. Stage/audit (38 hooks, 25 support modules) passes. Host check passes (0 errors; the existing visibility warnings only). Not yet run: the fast host build and `tools/render_scenario.py` (on/off screenshot diffs for single player and LAN). This was stopped at the coordinator's wrap-up, so no render module from this branch is `validated` yet.
## 2026-10-31: validation — GUI reruns, movement scenario, NoSlowdown hook fix

Validation worker (branch `worker/validation`, pin 8f91f89 / 0e9229d).

- GUI scenarios rerun on the re-pinned build, all pass: gui 11, text editor 6
  (private display), HUD editor 9, binding capture 2, HUD detail 7, profiles
  6, corrupt profile 2, lifecycle 7 ([validation-gui.json](evidence/validation-gui.json)).
  `gui_scenario.py` coordinates follow the Render frame order and Friends rows.
- `tools/movement_scenario.py`: fresh survival home on the integrated
  server; each module toggled through its bind. Timer (client/server tick
  ratio 1.0 / 2.0 / 1.0), Fly (rise, hover, Speed 0.5, gravity back), NoFall
  Normal (13-block drop 10 -> 0) and AntiCheat (10 -> 1, the reference's
  3-block status pairs), Speed Bhop (15.2 vs walk 8.5 blocks per 40 ticks,
  hops) and AntiCheat B (16.8), LongJump (7.6 vs sprint jump 3.6, toggles
  off), Step (climbs a 1-block wall), AntiFall (lowest 142.4 vs 116 off;
  lagback zeroes horizontal motion only, as the reference, so on this
  vanilla-like server the player bobs below the edge), NoSlowdown, Anti-AFK
  (acts after the 10 s delay, stays put), no kick. Distances are scaled by
  the client ticks that really passed. **52/52**
  ([validation-movement.json](evidence/validation-movement.json)).
- Bug fixed: NoSlowdown had no effect after the re-pin (shield walk 1.24 on
  and off). Its hook targeted `MotionWorld::controlled_simulation_tick`, which
  the pinned `game.rs` no longer calls; it now targets
  `controlled_simulation_tick_with_sprint_window` (off 1.23 / on 6.32 / walk
  6.18 blocks per 30 ticks).

## 2026-10-31: validation — combat scenario, LAN PvP scenario, NoItemRelease and JumpReset fixes

Pinned Horizon 8f91f896a / horizon-mixins 0e9229d, fresh isolated homes.

- `tools/combat_scenario.py` (integrated server, survival): **39/39**
  (`combat-unwn75pj`). AutoClicker holds at 11.0 server-logged attacks/s
  for 10-12 CPS, stops on release and on disable; RightClicker 13 snowballs/s
  and FastPlace 16 (stack of 16 used up) against the host's 5/s repeat, back
  to 5 after; HitBoxes takes a click 0.25 beside a cow, misses off/after;
  NoItemRelease: a 14-tick eat finishes server-side (0 / 1 / 0 apples with
  off / on / after, 44-tick full hold eats 1).
- `tools/pvp_scenario.py` (LAN host plus a vape-rs guest): **23/23**
  (`pvp-guest-ht8rynoz`). KnockbackDelay 500 ms: the push lands 503 ms after
  the hurt (0 ms off); disabling mid-hold released it 41 ms after the tap; a
  push held over a disconnect never replays after reconnecting. JumpReset:
  push-arc peak 0.965 off and after, 1.252 on (a jump). WTap: 4 unsprinting
  ticks after a sprint hit against 1 off.
- Fixed: NoItemRelease matched `PlayerAction` action 5, which is DROP_ITEM in
  this protocol; RELEASE_USE_ITEM is 6 (`mixins/vape_rs/packets.rs`).
- Fixed: JumpReset never jumped. Its landed-motion check ran in
  `vape_packets::tick` after the same tick's input resolution, so the jump
  key came a tick later with the player in the air. The packet tick (held
  packet replay, JumpReset, outbound flush, Regen) now runs first at the
  client tick HEAD, as packets precede the tick in vanilla
  (`mixins/vape_rs/adapters/tick.rs`). inbound_hold_scenario to be rerun.
- Reach: the client pick extends (cow at 3.64 picked with 3.9, none off and
  after) but the server records no attack. Horizon's integrated/LAN server
  re-picks a guest attack with its own 3-block reach (`lan_actions`
  guest_attack -> look_at_entity + attack) instead of attacking the sent id
  as vanilla handleAttack does. Blocked on Horizon.
- Regen and PotionSaver: off and on measure the same (health +3 in 1 s; a
  speed effect 599 -> 519 ticks over 4 s). This server ticks the player once
  per server tick whatever movement packets arrive, so neither can change
  its clock here. Host-limited, not validated.
- Evidence: docs/evidence/validation-combat.json, validation-pvp.json.

## 2026-10-31: validation — render/legit frames, inbound hold rerun, Time Changer and AntiDebuff fixes

Pinned Horizon 8f91f896a / horizon-mixins 0e9229d, fresh isolated homes.

- `tools/legit_render_scenario.py` (integrated server, frames from the host's
  own screenshots): **40/40** (`legit-render-8bkfza5i`).
  - Time Changer hour 0: the client reads 18000 while the server stays at
    6002. Sky luma goes 185 -> 8 -> 189, and the server's time is back after.
  - Weather Raining under a clear server sky: sky luma 189 -> 93 -> 190. The
    server's weather stays clear.
  - Fullbright in a sealed room at midnight. Night Vision: luma 8.5 -> 70 -> 8.3.
    Gamma (relaunched with the mode): 8.3 -> 87 -> 8.2.
  - Clear Water under water: frame diff 20.5 on, 2.1 after a fresh dive.
  - AntiDebuff (Remove Effects on): slowness, nausea and blindness leave the
    client list, and walking goes back to 6.33 from 2.53 blocks per 30 ticks.
    Disabled, new debuffs stay and slow again.
  - ItemESP: diff 2.47 for an item behind a wall, 0.0 after.
  - NameTags (animals): diff 1.32 for a still cow, 0.10 after.
- Fixed: Time Changer left the forced time in place after disable. The modern
  server only sends the clock when it jumps, so the module kept writing over
  the only copy. It now tracks the real clock beside the written one and
  restores it on disable (`mixins/vape_rs/legit.rs`).
- Fixed: AntiDebuff removed slowness from the effect list, but the speed
  attribute modifier stayed (the server's attribute sync re-adds it), so
  walking stayed slow. The modifier is now stripped every tick while the
  module is on (`mixins/vape_rs/legit.rs`).
- `tools/inbound_hold_scenario.py` (LAN host plus a vape-rs guest): **27/27**
  (`hold-guest-p1v7oao5`) after the packet-tick reorder.
  - Blink Bi-directional, including the teleport flush and a reconnect with
    nothing replayed.
  - Backtrack: the pig is 3.42 behind its server position while held, 0.31
    without, and released at once on disable.
  - FakeLag Repel: the first hit is not delayed; the hit on a hurt target is
    held and lands by its deadline.
  - Test fixes: the Backtrack baseline now allows interpolation lag (< 1.2),
    and the Repel check is timed on two attacks three ticks apart.
- Evidence: docs/evidence/validation-legit-render.json, validation-hold.json.

## 2026-10-31: validation — utility modules, delay removals, a frame-time measurement

Pinned Horizon 8f91f896a / horizon-mixins 0e9229d, fresh isolated homes.

- `tools/utility_scenario.py` (integrated server, survival): **18/18**
  (`utility-kppox6bq`).
  - Refill moves 4 soups from the main inventory into the free hotbar slots in
    0.6 s, leaves the stone alone, closes the inventory and turns itself off.
    Off, nothing moves.
  - ChestSteal takes all three stacks and closes the chest in 0.59 s. Off, the
    open chest is left alone. Closed by the player mid-steal, the clicks stop
    with the screen (1 of 78 items taken, the rest stays in the chest).
  - Binds do not reach a menu screen, so the toggle is not used mid-steal.
  - AutoFish: a Lure III cast catches nothing in 40 s without the module. With
    it, the bite is reeled in and a catch arrives (24 s).
- `tools/delays_perf_scenario.py`: **39/39** (`delays-perf-_xnqd1x5`).
  - NoJumpDelay under a two-block ceiling: 7 / 21 / 7 take-offs in 60 ticks
    with off / on / after.
  - NoClickDelay: a click on a cow right after a missed click is dropped
    without the module (0/3), lands with it (3/3), and is dropped again after
    (0/3).
- Performance (ctl bench, 10 s each). The run had twelve render/HUD modules on
  (hud coordinates/fps/keystrokes/armor/potions, ESP, Tracers, StorageESP,
  NameTags, ItemESP, Trajectories, Fullbright) in front of 24 cows and
  8 chests.
  - CPU per frame: avg 1.75 -> 4.11 -> 1.86 ms for off / on / after.
  - CPU p99: 5.5 -> 40.5 -> 7.8 ms. Spikes like these with the modules on are
    a real cost and are not yet profiled.
  - The frame rate (118 / 30 / 30 fps) followed the compositor's pacing of the
    window and is not attributed to the modules. In an earlier run, frames
    with every module off after the bench ran at 30 fps too.
  - The check is on CPU time (within 3 ms of plain).
- Not covered: localization (client.localization is not-started, nothing to
  validate).
- Evidence: docs/evidence/validation-utility.json, validation-delays-perf.json.

## 2026-10-31: inventory worker, arrangement planners (InventoryManager, InvCleaner, AutoHotbar, ArmorSwitch)

- Snapshot additions (`mixins/vape_rs/transactions.rs`): per-item `ItemMeta` (custom name, potion contents, splash/lingering flag, food, block, hardness, enchantments, mining speed) and player `Vitals` (health, max health, selected slot, ground, effects, using item). `Click::Throw`/`ThrowStack` map to `Input::Throw` (button 0/1) and `Click::SwapHotbar(n)` maps to `Input::Swap`.
- `src/inventory/rules.rs`: InventoryManager rule model (matchers, categories, conditions, presets, slot and inventory filters, profiles). The JSON shape follows the reference's.
- `src/inventory/session.rs`: shared click session (open inventory, open wait, one gated click per snapshot, close wait, close). `src/inventory/arrange.rs`: shared armor and placement helpers.
- Planners: `inventory_manager.rs`, `inv_cleaner.rs`, `auto_hotbar.rs`, `armor_switch.rs` in `src/modules/utility/`. Each step re-plans from the snapshot.
- Runtime: `src/core/inventory_extra.rs` maps settings to planner options and steps to scheduler outcomes. The round-robin scheduler takes a module slice, so the four modules share the container claim, the stall watchdog and the gate with ChestSteal, AutoArmor, Refill and AutoTotem. On Key runs disable themselves when finished; ArmorSwitch always does. The reference "Activation" mode is stored as `<module>.trigger`, because `.activation` is the generic bind mode.

Validation: fmt, all-target Clippy `-D warnings`, 131 lib tests and the payload test pass; stage/audit (36 hooks, 22 modules) pass; host check reports 0 errors. No game scenario has run yet.
## 2026-10-31: inventory worker, use sequences, InventoryFill, Refill and AutoTotem extras

- **Throwpot, ThrowDebuff, AutoHeal: one use-sequence executor.** `src/modules/utility/throw_items.rs` holds the plans and the sequencer; `src/core/throw_runtime.rs` holds the claims and settings.
  - Throwpot (`inventory.throw-pot`): Type both/pots/soup, Mode dynamic/single, Delay, Scroll, Scroll delay, Random, Throw bowls.
  - ThrowDebuff (`inventory.throw-debuff`): Mode all/one-of-each/first, and Harming, Weakness, Poison and Slowness toggles.
  - AutoHeal (`inventory.auto-heal`, Hidden category):
    - Legit mode: select, use, swap delay, restore.
    - Bowl Mode stack/throw/none and Replace, as clicks through the shared session.
    - Silent mode and Potions are blocked: Horizon has no silent held-item or use API.
  - Host side: `vape_transactions::dispatch` turns the executor's effects into slot selection, `use_once` and drop.
- **InventoryFill** (`src/core/inventory_fill.rs`, `inventory.inventory-fill`): shift-clicks the hovered container slot while Shift and the left button are held, at the CPS setting.
- **Refill:**
  - Adds the double-click: a 20 % second shift-click, sent only when it can still move something.
  - A run now finishes, closing and disabling, once the inventory it worked in is closed. Before this fix it reopened the inventory. The host scenario found this.
- **AutoTotem** adds Random slot, Extra randomization (the reference's delay distribution) and the Show totem count value. Silent open and Silent move delay are blocked: Horizon has no API to click the player inventory without a screen.
- **Scenarios:**
  - `tools/throw_scenario.py`: Throwpot, ThrowDebuff, and AutoHeal on and then off.
  - `tools/inventory_scenario.py`: Refill interrupted and then completed, ChestSteal closed mid-run and then reopened, and AutoTotem Random slot.

Validation:
- fmt, all-target Clippy `-D warnings`, 140 lib tests, 3 integration tests and the payload test pass. The host build passes.
- `tools/throw_scenario.py` passed in survival in a fresh isolated home (evidence `docs/evidence/inventory-throw.json`):
  - Throwpot healed 10 → 20 HP with two of three Instant Health pots and restored slot 5.
  - ThrowDebuff one-of-each threw one poison and one weakness and kept the second poison.
  - AutoHeal Legit healed 6 → 15 HP using 2 of 4 pots; once disabled it threw nothing more at low health.
- `tools/inventory_scenario.py`: the first run failed on the Refill reopen bug above; the rerun is recorded in the next entry.

## 2026-10-31: inventory worker, recovery scenario through the bounded gate

- `tools/inventory_scenario.py` passed in survival in a fresh isolated home against the host build of 5204104 (evidence `docs/evidence/inventory-recovery.json`, scenario dir deleted after the run):
  - Refill (soup): closing its inventory mid-run disabled it with 1 of 3 hotbar soups moved and the screen back to playing; a second run completed (3 hotbar soups, 2 left in main) and closed the screen.
  - ChestSteal: escape after 3 of 6 diamonds left 3 in the chest; reopening took the remaining 3 and closed the chest.
  - AutoTotem (random slot): one of two main-inventory totems moved to the offhand and the screen returned to playing.
- AutoFish recovery has no scenario yet; it stays integrated.
- Validation on worker/inventory (main 604d679 already merged): `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` clean; `cargo test --workspace --locked --offline` 140 lib + 3 integration passed; `cargo run -p xtask --locked --offline -- payload-test` 140 passed.

## 2026-10-31: validation — merged main, verification

worker/validation was merged with main, which brings the inventory worker's
arrangement planners, use sequences and Refill extras. After the merge:

- `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass
  (140 + 3 tests).
- `xtask payload-test`, `stage` and the host `check` against Horizon
  8f91f896a pass. The audit restores the original AST after removing 36 hooks
  and 22 support modules.
- The Refill run above was made before the merge. Main's Refill extras are
  covered by the inventory worker's own scenarios.

## 2026-10-31: combat worker, shared rotation, KillAura, SilentAura, KeepSprint

- `modules/combat/rotation.rs`: the shared rotation claim (priority owners,
  pending takeover on release) and the managed rotation. The managed rotation
  steps toward its target in 50 updates per tick with sensitivity-quantised
  deltas, then returns to the view before the claim is released.
- KillAura: swing/attack range, max angle (half on each side), max targets,
  Distance/Yaw/Armor/Threat/Health sort, APS, perfect swing, require mouse,
  GUI check, limited items, disable on death and use release/reuse around the
  attack.
- SilentAura: the PID rotation mode, Center/Closest target area, random aim,
  switch, shield check, extra swing and the clicker. Its clicker
  (SilentAuraClicker) ray-tests the managed rotation, not the view. AI modes
  stay excluded-approved.
- KeepSprint: runs at the `remote_player_attack` HEAD. It runs the host body
  once under a re-entry guard, then replaces the 0.6 cut and sprint stop with
  the configured slowdown and sprint. Includes buffer abuse and only-in-air.
- Hooks: `send-state-rotation` (MODIFY_ARG on the motion packet's rotation)
  and `keep-sprint` (HEAD, cancellable). New support modules: `vape_aura`
  (client tick) and `vape_combat_remote` (attack by id, miss, swing,
  KeepSprint). Stage/audit: 38 hooks, 24 modules.
- `tools/aura_scenario.py` (single player, NoAI 1000-health zombie): 16/16.
  KillAura hits off-crosshair inside its angle; it does not hit outside the
  angle, behind a screen, or after disable. SilentAura hits while the view
  stays unchanged, does not hit outside its angle, and stops when disabled.
- `tools/keep_sprint_scenario.py` (LAN host + guest, fresh homes): 13/13.
  Without KeepSprint, guest KillAura hits on the host show the ~0.78 speed
  dip. With KeepSprint at slowdown 1.0: 0 dips over 6 hits and sprinting
  throughout. After disable the dip returns.

Validation: fmt, Clippy -D warnings, 131 lib tests and the payload test pass.
Stage/audit (38 hooks, 24 modules) and the host check/build pass. Evidence:
docs/evidence/combat-aura.json and combat-keep-sprint.json.

Not ported or limited:
- The managed rotation does not cover the riding rotation packet.
- No third-person render of the managed rotation, and no movement fix.
- The mouse-over and block raytrace are not redirected; the wall check uses
  the target filter's visibility.
- SilentAura's Render type (Ring/Box) is not ported.
- A SilentAura miss in single player only swings.
- KeepSprint changes only hits on remote players, because that is where the
  host applies the cut.

## 2026-10-31: combat worker, merge of main and open combat items

Merged main (inventory planners, use sequences, recovery scenario) into
worker/combat. Conflicts were additive only (core module list, registry,
docs) and keep both sides.

Validation after the merge: fmt, Clippy -D warnings, 153 lib tests and the
payload test pass. Stage/audit pass (38 hooks, 24 support modules). Host
check: 0 errors.

HitSelect has been researched but not implemented. Notes for the next pass:
- The reference's two obfuscated tick constants are `(int)` casts of longs.
  They give COOLDOWN_TICKS = 8 (Right-click use cancel) and
  VELOCITY_RESET_TICKS = 7 (Normal).
- The attack-to-damage timing it needs is already tracked by
  `blatant::outbound` (expected hurt ticks, average hit delay).
- Cancelling the click locally can use the integrated `attack_clicks` count
  at the client-tick HEAD.
- On a server it needs a cancellable HEAD on `remote_start_attack`. The
  existing `remote-attack` HEAD is not cancellable, and
  `InteractionInput.clicks` is private.

Not started: HitSelect, BlockHit, HitFlick, AntiBot, HitSwap, AutoMace,
ShieldBreaker, CrystalAura, BowAimbot, AimAssist Adaptive, Reach Misplace,
and SilentAura's Render type.

## 2026-10-31: movement/world worker (Scaffold Legit, InvWalk, WindCharge, NoSlowdown sprint, Step)

- Scaffold Legit: the reference's edge sneak (`world_actions.rs` requests a Sneak
  override at the edge; the timing and whitelist follow `canActivate`).
  GodBridge and TellyBridge are not ported (they need the shared rotation
  owner). `modules/movement/rotation.rs` is a small isolated controller.
- InvWalk: the physically held movement keys (and Rotate's arrow keys) apply
  behind screens through the new `inv-walk-keys` HEAD on the controlled
  simulation tick. Limitations: the input packet's key byte and text-field
  check (see decisions.md).
- WindCharge: selects the charge, throws it at the feet with silent aim (UseItem
  rotation swap), jumps, restores the slot and disables itself.
- NoSlowdown: with Sprint on, `item_use_slows_sprint` is cleared too.
- Step: a recognised step resets Speed's stage and runs the 0.45 timer for
  100 ms. The reference's two intermediate positions are not sent: a 26.3
  server takes one position per client tick and disconnected the player
  ("Invalid move player packet received") in the first scenario run.
- LongJump vine/ice factors and NoFall's jump-key release: implemented,
  no scenario.
- xtask's audit peels stacked HEAD hooks in any order.
- `tools/world_movement_scenario.py` (fresh isolated creative home): 28/28
  checks: Scaffold Legit (baseline fall, edge sneak, stays on, runs with any
  item when the whitelist is off), InvWalk walk and Rotate, NoSlowdown full
  bow-walk speed (1.14 vs 5.60 blocks), Step over a one-block ledge without a
  kick (baseline blocked), WindCharge slot, launch to y 111.5, unchanged
  camera pitch, self-disable and restore. The sprint flag stays on while
  drawing even without NoSlowdown on this host, so the sprint re-enable is
  recorded, not proven.

Validation (after merging main): fmt, Clippy -D warnings, 153 lib tests,
payload test, stage/audit (37 hooks, 24 support modules), host check and
build pass; scenario 28/28 (docs/evidence/movement-world.json). Main's
tools/movement_scenario.py was not rerun on this branch.

## 2026-10-31: Text GUI module list (HUD worker)

- New HUD panel module `hud.text-gui` ("Text GUI", default off, anchored top-right) ports `TextGuiSettings` and the overlay. It lists enabled modules that have a reference `guiColor`. Sorting is by rendered length (name plus suffix, longest first) or alphabetical. Colour modes are Module color, Match GUI color (the GUI accent) and Custom color. Suffix modes are Basic, Extended and None. Further settings: shadow, row background, smooth/game font, watermark, custom text (`&` codes), hidden modules list, and slide/fade animation at the reference rate (±0.08 per 10 ms).
- Suffixes (`src/core/hud_extras.rs`) follow the reference value display formats:
  - Basic: NoFall, Speed and FakeLag mode; Blink's held-packet count.
  - Extended: Backtrack/AutoClicker/RightClicker/KnockbackDelay/Reach ranges, JumpReset chance, Velocity `h/v`, FakeLag `mode delay ms`, AimAssist and WTap values.
  - Extended falls back to Basic.
- Painted by `hud_painter.rs` with live text measurement. It anchors to the screen half it is in. A drop against the right edge stays right-anchored.
- Not ported: click-to-disable on rows, rounded row corners, the logo-image watermark (text `vape v4` instead), rainbow colours (no GUI colour/rainbow setting exists), the KnockbackDelay "Holding", FakeLag queued-red and AutoArmor "In Combat" states, and a list placed mid-right keeping its right edge when it shrinks.

Validation: fmt, Clippy -D warnings, 126 lib tests (3 new hud_extras, 5 text_gui), payload test, stage/audit (36 hooks, 22 support modules), host check and fast build pass. `tools/text_gui_scenario.py` (fresh homes, 7 restarts, 11 screenshots) passes; evidence in docs/evidence/hud-text-gui/. It covers: Basic/Extended suffixes, both sorts, three colour modes, plain font without background, left anchoring with watermark and custom text, hidden list, a bind removing a row, and the Text GUI's own bind.

## 2026-10-31: ClientSettings and notification toasts (HUD worker)

- `src/ui/client_settings.rs` defines the remaining ClientSettings and PublicProfileSettings values:
  - GUI bind indicator, Show tooltips and Search bar style (Floating/Integrated/None).
  - Notifications, with Toggle alert and Profile switch shown only while Notifications is on.
  - LWJGL-style bind text (`RSHIFT`, `LCONTROL + G`).
- `src/ui/notifications.rs` ports `NotificationManager`:
  - A bottom-right stack of at most 20 toasts. Each slides in from the right edge with the reference `interpolateToward` step.
  - The countdown starts when the toast is first drawn and shows as a progress bar. The toast slides out when it ends.
  - Boxes have the reference size and colours, plus an authored "i" badge.
  - Toggle alerts reuse one toast per module. Profile loads suppress them.
- `hud_painter::notifications` paints the stack after the HUD panels; it is a new call in the HUD adapter.
- Notifications raised:
  - Toggle alert (1.5 s): `Name` / `Enabled` or `Disabled`.
  - Profile swap (1.5 s): `Profile swap to name` / `N modules enabled`.
  - On first entering a world (5 s): `Loaded` / `Press <bind> to open the GUI`.
- Search bar styles:
  - Floating: a 110-wide frame at the top centre. Its magnifier focuses the field and turns into a clear button once there is a query; results are listed below it.
  - Integrated: the existing navigation-header search.
  - None: no search UI.
- Ctrl+F clears an active query or focuses the style's search field.
- Not ported or limited:
  - Show tooltips is stored but has no effect yet (there is no hover tooltip).
  - The GUI blur toggle is not ported: the host always blurs behind the menu.
  - Rainbow speed is not ported because there are no rainbow colours.
  - The legit-mode switch button, friend notifications and the online-account toasts are not ported.
  - Toasts are hidden while the click GUI is open, because the GUI pass replaces the HUD batch.
  - Toast messages are single-line; they cannot be clicked to dismiss.
  - The TAB bind view is superseded: every module row always shows its bind, as the v4 module cards do.

Validation:
- fmt, Clippy -D warnings, 132 lib tests (4 new), payload test, stage/audit (36 hooks, 22 support modules), host check (33 warnings, 0 errors) and fast build pass.
- `tools/client_settings_scenario.py` passes: fresh homes, 4 restarts, 12 screenshots. Evidence is in docs/evidence/hud-client-settings/. It covers:
  - the bind indicator;
  - the toggle alert on a real bind press, updated in place on the second press;
  - expiry;
  - the floating frame idle, with results for "sp", and cleared by Ctrl+F;
  - the integrated header search via Ctrl+F;
  - the None style ignoring Ctrl+F;
  - the bind indicator disabled;
  - the Notifications master switch suppressing toasts;
  - persistence across restarts.
- The profile-swap toast is unit-tested only.

## 2026-10-31: HUD modules: Target Info, Reach Display, Scoreboard, Inventory Blur; Keystrokes/Clock verification (HUD worker)

Added:
- Target Info (`hud.target-info`): name, health bar, hit and combo counters, damage and hits comparators, Show Hovered, a 3 s timeout, and a 1 s clear on death. Attacks are fed from the remote-attack and auto-tool attack adapters.
- Reach Display (`hud.reach-display`): the last landed hit's distance along the host pick ray, as "N.NN blocks", reset after 5 s.
- Scoreboard (`hud.scoreboard`, a movable HUD panel, Show score numbers): new HEAD hook `scoreboard-sidebar` on `scoreboard::Game::draw_scoreboard` cancels the vanilla sidebar. The panel paints the host's `hud_overlays::sidebar` draws from a cloned board with the numbers blanked.
- Inventory Blur (`render.inventory-blur`): new HEAD hook `inventory-blur` on `Game::menu_blur`, for the survival and creative inventories. The radius is the menu-blur option, or 5 when that option is off.
- Health: dropped at merge in favour of main's render Health (`src/modules/render/health.rs`, same id).

Not ported or limited:
- Freelook and Motion Blur are blocked on Horizon hooks (see decisions.md).
- Blockhit Animation and Hit Color are not applicable on 26.3.
- Panic default visibility needs per-module GUI visibility.
- Target Info:
  - No head preview.
  - Pots-used is always 0.
  - The damage comparator ignores enchantments.
  - The click GUI pass replaces the HUD batch, so HUD panels (and toasts) are not shown under the open GUI. The GUI preview captures show no panel.
- Scoreboard text replacements are not ported.
- Digital clock with date: with our font metrics, the date touches the minutes. The layout follows the reference coordinates.

Validation:
- Pre-merge, on the HUD branch: host check passed with 33 warnings and 0 errors, and the fast build passed. Five host scenarios passed in fresh isolated homes:
  - target_info 8/8
  - hud_readouts 7/7: Reach 1.73 and 2.54 blocks, then reset to 0.00. The Health colours were checked on the since-removed centre stack.
  - inventory_blur 3/3: blurred, sharp with the module off, creative blurred.
  - scoreboard 4/4: vanilla, moved with numbers hidden and shown, persistence.
  - hud_modes 5/5: keyboard/button/analog, arrow/icon/digital+date, no space bar with 24 h and no date, CPS-only, each idle and with W + left held.
- Evidence is in docs/evidence/hud-{target-info,readouts,inventory-blur,scoreboard,modes}/.
- Scenario fixes: survival worlds have no cheats, so commands now go through ctl `command` instead of chat. The 26.3 gamerule is `natural_health_regeneration`. Creative mode is switched with `gamemode`.
- After merging main: fmt, Clippy -D warnings, 194 + 3 tests and payload-test pass. Stage/audit restored 43 hooks and 29 support modules, and the host check passed with 68 warnings (all in other workers' merged code) and 0 errors. The fast build passes.
- Scenarios have not been rerun on the merged build.

## 2026-10-31: worker round merged into main

All six worker branches (inventory, validation, combat, movement, render,
HUD/UI) are merged into main at `4390bc3`; worktrees and branches removed.
Merge conflicts were append-only (registry entries, manifest blocks, hook
tables, dated doc sections) and kept both sides. HUD's duplicate Health was
dropped in favour of render's.

Validation on main `4390bc3`: fmt and all-target Clippy `-D warnings` clean;
194 lib + 3 integration tests and payload-test pass; stage/audit removes
exactly 43 hooks and 29 support modules; host check passes (verified by the
HUD worker on this exact tree; earlier merge commits `d33f53f`, the movement
merge and `3973987` were each host-checked on main). Ledger after the round:
64 validated, 32 integrated, 66 implemented-core, 6 blocked, 287 not-started.
Pending: render scenarios have never run; HUD scenarios ran on pre-merge
`ca264f4` and need a rerun on the merged tree.

## README screenshots (2026-10-31)

The README now shows docs/images/gui-all-modules.png (click GUI, all six
category frames open; World dragged off the floating search bar) and
docs/images/gui-hud-editor.png (HUD editor, all 11 HUD modules). Both were
captured from a fresh fast build of `545ca54` in a fresh isolated-home
session (`target/scenarios/readme-gui-vvbo88if`, 1920x1080 offscreen, GUI
scale 2, creative). They show layout only; no module is enabled and no
parity claim follows from them.

## 2026-10-31: upstream drift check, capability audit, compatibility matrix

Phase 8 release tooling, done on main while the round-2 workers run.

- `xtask drift <horizon> [revision] [--compile]` is a reviewable upstream-update check. It exports the candidate into target/drift (the pinned export and compatibility.json are untouched) and lists the hashed files that changed. It compares game version and protocol, then plans, applies and audits a scratch copy of the bundle that names the candidate. `--compile` fetches the candidate's locked dependencies and type-checks the client. It writes target/drift/report.json and fails whenever anything differs. `stage`, `export` and `audit` now share this code.
- `.github/workflows/drift.yml` runs the check with `--compile` on Horizon main every day and uploads the report. It has read-only permissions and never publishes or moves a pin.
- `pack` audits the shipped Rust (the runtime payload and every adapter and support module) at the token level, so macro bodies are covered too. It rejects `unsafe`, sockets (`std::net`, TCP/UDP/Unix sockets), `process::Command`, `extern "ABI"` blocks, `#[link]`, `std::ffi`, `include!`/`include_bytes!`/`include_str!`, `asm!`, `no_mangle`, `export_name` and `link_section`. The current tree passes. A unit test covers each rejection and the allowed look-alikes (an enum named `Command`, `include` and `link` used as names, `std::process::id`).
- compatibility-matrix.json lists every published mod version with its Horizon, mixin, game and protocol pins and its platforms. `bundle.py` refuses to build a stable version whose pins differ from its matrix entry, so a new pin pair needs a new version. It also writes `<artifact>.compatibility.json` (artifact SHA-256, pins, toolchains, platforms), which the release workflow uploads. The development entry lists no validated platforms. Linux x86-64 is the only platform exercised; Windows and macOS are listed as unvalidated.
- docs/development.md documents the update, rollback and settings-preservation process.

Drift result for Horizon main `5062f225` (362 commits after the pin; evidence docs/evidence/drift-5062f225.json):
- Minecraft 26.3 and protocol 777 are unchanged, and serde_json 1.0.151 is still provided.
- Six hashed files changed: `game.rs`, `game/control.rs`, `game/lan_particles.rs`, `game/remote.rs`, `game/sculk.rs` and `motion.rs`.
- All 43 hooks and 29 support modules plan, apply and audit cleanly, and `cargo check` of the client passes with 0 errors.
- A re-pin still needs a source review of the changed files and the scenarios. Upstream also turned its anticheat on by default, with a combat check that acts, so the blatant-module scenarios need checking against it.
- None of the client features our `blocked` rows wait for appear in the new commits: chat send, camera rotation, bone poses, mesher and entity-render hooks.

Gates on this tree: fmt; Clippy `-D warnings` (all targets); 194 lib + 4 xtask tests; payload-test; `xtask check` on the pin (stage/audit removed exactly 43 hooks and 29 support modules; 68 warnings, 0 errors); `bundle.py` (74 source files).

The drift report now also lists `changed_targets`: hooks whose function or call-site fingerprint differs from the pinned plan. For `5062f225` that is seven HEAD hooks: client-tick, gui-events, inbound-packet, session-connect and session-disconnect, plus no-slowdown and inv-walk-keys on `controlled_simulation_tick_with_sprint_window`. I reviewed each upstream diff.
- The client-tick, gui-events and session/packet hooks only gained body changes after their heads: the native-mod net channel, the chat tree, riding resets and candle-cake snuffing.
- The controlled tick is now a wrapper around a shared `local_tick`, which the server's new movement replay also uses. Our HEAD hooks stay on the client-only wrapper, so their semantics are unchanged.
- The re-pin is therefore a mechanical hash update plus scenario reruns.
- Upstream added an anticheat that drops attacks from a client tick with more attacks than swings, or hits on a second entity. It is on by default only on dedicated servers (`game/dedicated.rs` is the only caller of `Hub::set_anticheat`). A LAN world's hub holds none of it (`lan/anticheat.rs`), so our two-process LAN scenarios keep vanilla server behavior. A future dedicated-server scenario has to set `[anticheat]` in its scratch `server.toml`.

## 2026-10-31: online-removal audit (Phase 7)

The pack-time capability audit (tools/xtask/src/main.rs `capabilities`) now also rejects:
- the host's HTTP client crate `ureq`;
- `server_packs::download`;
- the `horizon_telemetry` and `horizon_friends` crates;
- string literals that contain `://`. Doc comments may still cite a URL.

The pinned client depends on `ureq` and uses it for server-pack downloads, so the old rule against sockets in the payload alone left a gap.

Removal audit on this tree:
- `git ls-files` lists no Java, Kotlin, C or C++ source, no JAR or class files, no Gradle build and no native libraries or executables. Tracked directories: src, mixins, tools, docs, .github and root metadata.
- `src/` and `mixins/` contain no URL, account, login, licence or HWID code. A hit like `server_packs` only reads `prompt` to keep modules idle while the host's pack prompt is open.
- The ledger carries all nine online-product rows (accounts, licensing, cloud and public profiles, reviews, parties, shared activity, shared inventories, remote sync) and the four AI rows as `excluded-approved`.
- Local profiles and the friend/enemy records stay local files.

Gates: fmt; Clippy `-D warnings` (xtask); 4 xtask tests, including the new denied cases (`ureq::get`, an `https://` constant, a telemetry push) and the allowed ones (a doc comment with a URL, `game.server_packs.prompt`); `xtask pack` on the real payload passes the stricter audit.

## 2026-10-31: per-module frame cost (tools/perf_scenario.py)

New `tools/perf_scenario.py` sets up the delays-perf scene: 24 cows, 8 chests, an item and a held snowball. It takes a 10 s host bench with nothing on, each of the twelve render/HUD modules alone, all of them, and nothing again. Checks: each module alone adds under 1 ms of average CPU per frame and all of them under 3 ms; every bench runs at the same frame cap; nothing costs anything once off.

The earlier perf record blamed the 118 → 30 fps drop on "compositor pacing". That was wrong. The host keeps vanilla's AFK limiter (`FramerateLimitTracker`: 30 fps a minute after the last player input), and ctl key presses don't reset it.
- Run 1 (`perf-q07fj7d4`, limiter on, 61/66): the frame rate fell during the hud.armor and hud.potions benches, then stayed at 30 fps for every later bench, including all modules off.
- At that cap, all twelve modules cost 1.92 ms avg / 3.47 ms p99 CPU against a baseline of 0.98–1.52 ms. The large per-module averages and p99s (hud.potions 6.6 / 30 ms, ESP 5.0 / 25 ms) came from the benches where the cap kicked in, not from the modules.

Both perf scenarios now seed the scratch `options.txt` with `inactivityFpsLimit:"minimized"`, as the host's own benchmark mode does.
- Run 2 (`perf-7q1ii6a8`, 63/67): 94–117 fps in every bench.
- The machine was at load 25 on 12 cores while the seven workers compiled. The two baseline benches differed by 1.2 ms, and all modules together (4.66 ms) cost less than ItemESP alone (5.47 ms), so the per-module failures (hud.coordinates, NameTags, ItemESP, Trajectories) are not attributable.
- The game also took over 15 s to quit under that load (harness timeout after the results were written).

Open: rerun `perf_scenario.py` on an idle machine after the round-2 merges. Performance stays unvalidated until then.

## 2026-10-31: settings-parity audit (tools/settings_parity.py)

`tests/settings_dump.rs` writes every setting definition (id, label, kind, default) to `$VAPE_RS_SETTINGS_DUMP`; it does nothing without that variable. `tools/settings_parity.py` parses the `*Value.create(...)` / `new *Value(...)` declarations from the ledger's `settings_and_defaults` text. It matches rows to our modules by display name through `src/core/registry.rs`, then compares labels, defaults and number ranges. 645 definitions were checked. Field-reference defaults (`this.analogMode`) and labels built at runtime are not compared.

The audit found reference settings missing from seven modules that were marked `validated`. Those rows are now `integrated` (validated 64 → 57), each with a decision note listing what is missing:
- KillAura: Show target, Attack Color.
- SilentAura: Show target, Attack color, Render type, Break blocks, Break blocks whitelist, Block breaking items.
- RightClicker: Hold to Click.
- Text GUI: Click disable, Rescale, and the Scale range (0.1–2.0 step 0.1; ours 0.5–4.0 step 0.05).
- ChestSteal: Check in menu, which defaults to false; ours defaults to true. Also best-only queueing of non-gear items with the player-inventory scan order, the grid-distance shuffle, and the slot travel delay.
- Blink: Spawn fake.
- Scoreboard: Replace scoreboard text.

Integrated rows with gaps:
- ESP: Enemy Only, Enemies List Only.
- AutoHeal: Inventory Only.
- AutoTotem: Silent open.
- SpawnerFinder: "Spawners". Ours is labelled "Spanner names", probably the same list under another name; to check.

Reach's Misplace and Disadvantage stay with the blocked Reach row. SilentAura's AI settings stay excluded.

Routed to the running round-2 workers:
- combat-a: KillAura and SilentAura.
- render: ESP.
- inventory: ChestSteal, AutoHeal, AutoTotem.
- hud-client: Text GUI and Scoreboard.
- movement-b: Blink's fake player (already in its brief).

Unassigned, for round 3: RightClicker Hold to Click, and the SpawnerFinder label.

Tests: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean; the dump test passes (1/1).

## 2026-10-31: settings-parity audit reads the reference sources

`tools/settings_parity.py` now parses declarations straight from each row's reference sources, read as text and never run; the ledger's `settings_and_defaults` text is the fallback. It counts a value as shown only when the reference passes its field to `addValue(...)` or `U(...)`. Values that are created but never added are hidden and run at their default; these are reported as "hidden in reference" rather than as gaps. It also:
- resolves ModeOption field defaults (`this.threeDimensionalMode`) to their labels ("3D");
- reads the default from the right argument when `ModeValue.create` has a description;
- skips `((Object)this)` owners;
- compares RandomValue ranges as well as NumberValue ranges;
- maps ClientSettings ("GUI") to our `client.*` settings.

Corrections to the previous entry:
- RightClicker "Hold to Click", ESP "Enemy Only" / "Enemies List Only" and AutoHeal "Inventory Only" are hidden in the reference, so they are not gaps. Our RightClicker always holds, which matches the hidden default (src/modules/combat/clicker.rs). module.rightclicker is back to `validated` with its original evidence.
- ESP's mode default matches ("3D"); the earlier "default differs" was a parse artefact.

New gaps found:
- ClientSettings: "Blur background" (default true) and "Rainbow speed" (0.1–10, default 1). Every reference ColorValue has a rainbow toggle; our color kind is a single ARGB value. module.clientsettings is lowered to `integrated`.
- SilentAura: the non-AI "Kiss" rotation mode ("Kiss speed" 5–90 default 30, "Kiss jitter" 0–1 default 0.15) and "Break blocks delay" (0–2000 ms, default 0–10). Also "Target color", next to the earlier Show target / Attack color.
- KillAura: "Target Color".
- AutoTotem: "Silent move delay", next to "Silent open".
- AutoArmor: Delay. The reference allows 1–200 ms with default 100–120; ours allows 100–200 with default 120.
- SpawnerFinder: the label is "Spawners". "Spawner names-whitelist" is only the storage id.

Routed:
- combat-a: Kiss mode, Break blocks delay and the target colors.
- inventory: AutoTotem.
- render: the SpawnerFinder label.
- hud-client: Blur background and Rainbow speed.
- Round 3 (target/worker-briefs/round3-plan.md): AutoArmor Delay.

Every other number and random range the audit can parse matches the reference.

Current report: 26 missing settings on integrated rows, all routed (3 are SilentAura's excluded AI settings). Plus 2 missing on the blocked Reach row, 2 range differences (AutoArmor Delay, Text GUI Scale), 1 default difference (AutoArmor Delay) and 9 values hidden in the reference. The validated count is 57 and integrated is 39.

Tests: `settings_dump` passes (1/1, 645 definitions).

## 2026-10-31: main's baseline scenario failures fixed

Seven host scenarios failed on main at 4ff7488, before any round-2 merge. Four were scenario bugs, one was a real Refill deviation, and two were environment problems:
- **delays_perf (NoJumpDelay):** the take-off windows were wall-clock, so a slow sample under load shrank them. The scenario now counts host ticks (`state.ticks`). A bonk under the ceiling lands in about six ticks, so the module turns the vanilla ten-tick spacing into a six-tick one: on needs 1.5× the take-offs and a median gap of 7 ticks or less, and off and after need a gap of at least 9. **NoClickDelay:** the miss-then-hit check released the button between the miss and the hit, which let the next tick clear the vanilla cooldown, so it held with the module off too. It now keeps the button held through the look.
- **inventory (Refill):** after the player closed the inventory before the next delayed click, Refill reopened it. The reference's `onTick` observes the screen every pre-tick and only delays the clicks, so a run whose inventory was shown and then closed finishes and disables. `Refill::observe` (src/modules/utility/refill.rs) now runs every tick from the inventory runtime, and the unit test `closing_before_the_next_step_still_finishes` covers it.
- **gui, auto_tool, no_hurt_camera:** fixed click positions went stale when modules were added or moved (NoHurtCam is in Render since 1336a94). The new `tools/gui_layout.py` computes category and module rows from the registry and `CATEGORIES`, and skips modules hidden by default once `src/core/visibility.rs` exists. The gui scenario's multi-bind click moved to y=95, below the newer "GUI bind indicator".
- **auto_tool_guards:** the nether landing used random terrain, so the block under the crosshair varied. The scenario now force-loads and clears the area and lays an obsidian floor first.
- **text_editor:** it now runs under `xvfb-run` with a private display, like the other clipboard checks.

Tests: fmt, Clippy and the workspace tests are clean (395 passed, 0 failed), and payload-test, stage, host check and host build pass. Host scenarios, each in a fresh isolated home: delays_perf 39/39, inventory, gui, auto_tool, auto_tool_guards, no_hurt_camera and text_editor pass (target/scenario-runs/20261031-181944, -182256 and -182518).

## 2026-10-31: HUD and client foundation (worker round 2)

Branch `t3/363c8469`, built from `9fd0493` against the Horizon pin `8f91f89`.

Added:
- Per-module visibility (`Mod.visible`, new `src/core/visibility.rs`):
  - Speed, Fly, Timer, InvCleaner, ThrowDebuff, AntiDebuff, InvWalk and AutoHotbar are hidden by default. Panic stays visible because of its F10 bind (decisions.md).
  - A frame header's edit button lists every module of the category behind a checkbox strip. `modules.<id>.visible` is saved only when it differs from the default.
  - A hidden module refuses its bind with a "Hidden Module" warning toast. Hidden enabled modules are switched off after a profile load.
  - Bind-only modules (the `UtilityMod` subclasses) refuse GUI clicks, and the row shows "MUST BE BOUND" or "USE VIA BIND".
- ClientSettings "Blur background" (default on): new cancellable HEAD hook `gui-blur` on `Game::menu_blur` (`mixins/vape_rs/adapters/gui_blur.rs`). It reuses the host menu blur, the same path as Inventory Blur, while the click GUI or the HUD editor is open.
- ClientSettings "Rainbow speed" (0.1..10, default 1, step 0.1) and the per-colour rainbow (new `src/core/rainbow.rs`):
  - Every colour setting has a hidden `<id>.rainbow` toggle, shown as a fifth Rainbow row in the colour popup.
  - While the toggle is on, the hue advances by Rainbow speed every 50 ms, using Java's HSB conversion. The cycled colour is written back without dirtying the profile.
- TextGuiSettings: Scale is now 0.1..2.0 in tenths, Rescale (default on) is stored, and the "None" suffix mode has a capture.
- A cleared GUI bind falls back to Right Shift (`ClientSettingsGuiBindBendable.setBoundInputs`).
- Scenario updates for the new defaults: movement, world_movement, legit_render and throw seed `visible: true` for the default-hidden modules they drive. gui_scenario.py has the new Fullbright row (AntiDebuff hidden) and the shifted multi-bind row (Blur background added).

Audits (no code):
- client.timing: `src/core/rng.rs` (xorshift), the Normal and Extra modes in `src/modules/combat/click_timing.rs`, and ExtraPlus in the clicker. The host measured 11 CPS at a 10–12 setting. A per-mode host distribution check is still open.
- client.localization: the reference ships English, Chinese, French, Portuguese and Spanish `.properties` tables, `FontOption.s()` translation, `NotoFontOption` and an `exportFramesConfig` template. None is ported. It stays not-started.
- client.performance: the reference has debug classes only, so it needs a scope decision and stays not-started.
- client.target-info: see the Target Info gaps below. It stays integrated.

Tests:
- fmt --check and Clippy -D warnings are clean. Workspace tests pass 204 + 3, and payload-test passes 204. New tests cover visibility (4), rainbow (3), the popup Rainbow switch, and the GUI bind fallback.
- Stage/audit: 44 hooks and 29 support modules, with the original AST restored. The fast host build passed with 68 warnings and 0 errors.
- Host scenarios, each in a fresh isolated home:
  - gui_blur_rainbow 6/6. The rainbow Text GUI colour cycles and is not saved by itself, and the popup switch stores and clears `<id>.rainbow`. With Blur on, the GUI capture fits a radius-4 blurred play capture 4× better than the sharp one. With Blur off, it fits the sharp one 11× better. Both comparisons first apply a linear fit, which absorbs the GUI's dim.
  - module_visibility 7/7
  - text_gui 11/11
  - client_settings 11/11
  - gui 11/11
  - hud_modes 5/5
  - target_info 8/8
  - movement 52/52
  - world_movement 28/28
  - legit_render 40/40
  - throw 4/4
- An earlier gui_blur_rainbow check compared absolute edge energy across two launches. That was unsound, because each launch shows a different scene and the GUI dims the world, so the check now compares within a session.
- main's `tools/settings_parity.py` (from `4ff7488`, reading the reference as text) was run on this tree:
  - ClientSettings has no missing, default or range difference.
  - TextGuiSettings misses only Click disable.
  - Scoreboard misses only "Replace scoreboard text".
- Evidence: docs/evidence/hud-client-r2-{blur-rainbow,visibility,text-gui,client-settings,gui,modes,target-info,settings-parity}/.

Ledger update: target/ledger-updates/hud-client.json (41 rows).

Open:
- Text GUI: Click disable (needs the HUD under the open GUI), rounded corners, the logo watermark (no redistributable asset), the per-module states, and right-edge anchoring while the list shrinks. "Match GUI color" uses the fixed accent.
- The colour popup edits ARGB channels instead of the reference's HSB picker.
- Not done yet:
  - the HUD and toasts under the click GUI;
  - hover tooltips;
  - the legit-mode button;
  - friend notifications;
  - Windows date conventions for Clock;
  - Scoreboard "Replace scoreboard text".
- Target Info: head preview, pot count, enchant-aware damage comparator.
- Freelook modes stay blocked (no camera-rotation hook).
- module.blockhitmode belongs to combat-a and was not touched.

## 2026-10-31: hud-client (round 2) merged

I merged t3/363c8469 (f26e51d) into main on top of the baseline fixes. Conflicts:
- `tools/gui_scenario.py`: Fullbright's row stays computed by `gui_layout.py`, which now leaves out default-hidden modules, and the multi-bind click is at y=113, below Blur background.
- docs: both sides kept.

I applied target/ledger-updates/hud-client.json (41 rows: 24 validated, 4 integrated, 6 blocked on the Freelook camera-rotation hook, 5 not-applicable-reviewed, 2 not-started). The evidence is in docs/evidence/hud-client-r2-*.

Tests on the merged tree: fmt, Clippy and the workspace tests are clean (415 passed, 0 failed), and payload-test, stage, host check and host build pass. Host scenarios, each in a fresh isolated home, all pass (target/scenario-runs/20261031-184300):

| Scenario | Result |
|---|---|
| gui_blur_rainbow | pass |
| module_visibility | pass |
| text_gui | pass |
| client_settings | pass |
| gui | 11/11 |
| hud_modes | 5/5 |
| target_info | 8/8 |
| throw | pass |
| legit_render | 40/40 |
| auto_tool | pass |
| no_hurt_camera | pass |
| movement | 52/52 |
| world_movement | 28/28 |

## 2026-10-31: clicker and movement debt (worker round 3)

Worker clicker-movement-debt, branch t3/63456628 from main 4ff7488. This round closes the scenario debt on LeftClicker modes, TriggerBot, Sprint, Velocity and SafeWalk, with LAN runs on two owned local processes. It also ports Sprint's reference latch.

Changed files:
- src/modules/combat/sprint.rs (new): the reference `Sprint.onPreEntityUpdate` latch, with 4 unit tests. The press is made only while the key is up, the player is not sprinting and not collided horizontally. It stays down until disable, a screen, or the user's own key release. Cancel Invis is gated on `allowFlying` (may fly). Cancel Invis and the movement-input claim only skip new presses.
- src/core/mod.rs: the `sprint` state, its reset on disable, and `Runtime::sprint_press` (append-only). src/modules/combat/mod.rs: `pub mod sprint;`.
- mixins/vape_rs/input_delays.rs: `resolve_movement` builds the Sprint tick from host state (sprinting, horizontal collision, invisibility, may fly). Before, it pressed every active tick.
- mixins/vape_rs/combat.rs: the LAN host's snapshot of each guest takes `blocking` from the server's model of the guest, so Shield check works against guests. It used to be always false.
- src/modules/combat/click_timing.rs: Normal stores its 1000/CPS delay as the last delay (reference).
- New scenarios:
  - tools/clicker_modes_scenario.py
  - tools/trigger_bot_options_scenario.py
  - tools/trigger_bot_lan_scenario.py
  - tools/velocity_lan_scenario.py
  - tools/sprint_safe_walk_lan_scenario.py

Scenarios (fresh isolated homes through native_session.py, HORIZON_SERVER_THREAD=1). Every run used one build: bundle 792ed691e319, built after the last source edit from 4ff7488 plus these changes, Horizon 8f91f89, mixins 0e9229d, fast profile.

- **clicker_modes: 18/18.** Integrated server, 10 CPS on a NoAI, Invulnerable cow for 30 s each, server TPS 20.
  - Normal: 9.79 CPS, gaps {1:2, 2:284, 3:15} ticks.
  - Extra: 9.45 CPS, 31 long gaps against Normal's 15.
  - Extra+: 10.73 CPS, with 112 under-interval gaps.
- **trigger_bot_options: 19/19.**
  - Defaults hit at full strength with no air attack.
  - Miss chance 100 gives one air attack per click. Early chance 100 hits at scale 0.92.
  - Limit to items (swords): no hit with dirt.
  - Select first hit: 0 hits while waiting, 4 after being hurt, 0 after a second looking away.
- **trigger_bot_lan: 34/34.** Host world opened to LAN plus a guest client; both players have shields.
  - Host TriggerBot: 12 hits on the open guest. While the server sees the guest's shield in use: 0 hits and 0 swings, and a physical click is fully blocked. 12 hits once the shield is lowered.
  - Guest TriggerBot, Shield check off: 12 hits on the raised shield, each blocked.
  - Guest TriggerBot, Shield check on: 0 hits and 0 swings behind the shield, 12 once lowered.
  - Select first hit: no hit until the host's click, then 8 hits back, none after looking away.
- **velocity_lan: 26/26.** Guest Velocity against the remote server's SetEntityMotion and the Explode knockback.
  - Off: pushes of 0.99 and 2.38 blocks. On: both cancelled.
  - Only when targeting: follows the reference, including the `applyBridgeVelocity` explosion quirk.
  - Kite 200%: 1.99 and 4.77 blocks. Always Kite: doubled while facing.
- **sprint_safe_walk_lan: 42/42.**
  - Sprint on host and guest: 5.51 b/s against a 4.32 b/s walk. A pause menu releases the key, and it is pressed again after resuming. Disable releases it. Cancel Invis blocks sprinting in invisible survival but allows it in invisible creative.
  - Guest SafeWalk: held at both edges without sneaking, Direction Check lets a forward walk off, and after a rejoin with it off a forward walk is held.

Feature ids (ledger update target/ledger-updates/clicker-movement-debt.json; evidence docs/evidence/clicker-movement-debt-r3-*):
- module.leftclicker.mode.normal and .extra: implemented-core → validated.
- module.triggerbot, module.sprint, module.velocity, module.safewalk: integrated → validated.
- module.backtrackpacketstate, module.backtrackpacketreplaystate, module.backtrackpacketqueueentry: not-started → validated. These helpers follow module.backtrack (docs/evidence/validation-hold.json); see decisions.md.
- module.autoclickerentitypositionstate: stays not-started. Only Reach's Misplace uses it, and Misplace is unported (Reach is blocked and in combat-b's scope).

Gates:
- `cargo fmt --all --check`: clean.
- Clippy `-D warnings` (workspace, all targets): clean.
- `cargo test --workspace`: 198 lib, 1 settings_dump, 4 xtask and 0 doc tests, all passing.
- `xtask payload-test`: 198/198.
- `xtask stage`: the audit restored the original AST after removing exactly 43 hooks and 29 support modules.
- `xtask check` on the pin, under the shared lock: the same 43 hooks and 29 support modules, 68 warnings, 0 errors.
- `xtask build` (fast): 68 warnings, 0 errors, bundle 792ed691e319. That is the bundle every scenario above ran on.
- `settings_parity.py`: no entries for these rows.
- No new hooks.

Failures on the way, all fixed in the scenarios:
- Velocity needs `mob_attack` damage, because `generic` gives no knockback. The players must stand off-axis because of the reference's yaw-to quirk.
- The SUN_LEN socket path limit needs short session prefixes.
- `looking_at` lists mobs only.
- The host's hurt-log entry carries its profile name, not "host".

Limits and next steps:
- TriggerBot's ShieldBreaker, HitSwap and AutoMace bypasses need those combat-b modules.
- Sprint's movement-input lock needs Scaffold Blatant/Telly.
- AutoClickerEntityPositionState follows Reach Misplace.

## 2026-10-31: clicker-movement-debt (round 3) merged

Merged t3/63456628 (head c28cff8) into main on top of hud-client's round 2 (608c800). The progress.md and decisions.md conflicts were append-only; both sides are kept.

Gates on the merged tree (`target/agent-tools/gates.sh --host`):
- `cargo fmt --check`: clean.
- Clippy `-D warnings`: clean.
- 423 tests passed, 0 failed.
- `xtask payload-test`: passed.
- `xtask stage`: passed.
- `xtask build` on the pin: passed.

Scenarios on the merged build, each in a fresh isolated home:
- velocity_lan: 26/26.
- combat: 39/39.
- gui: passed.
- clicker_modes: 18/18 (run 20261031-190725).
- trigger_bot_options: 19/19 (run 20261031-190725).
- trigger_bot_lan: 34/34 (run 20261031-190725).
- sprint_safe_walk_lan: 42/42 (run 20261031-190725).

The first merged run (20261031-185834) was made at a load average of about 15, with other workers' builds running. It failed four scenarios:
- **clicker_modes:** the control socket timed out at launch. It passed in the quiet rerun.
- **trigger_bot_options:** the launch timed out. It passed in the quiet rerun.
- **sprint_safe_walk_lan:** the host died before its first walk.
  - Cause: the scenario teleported the survival host to y=89 before the catch floor at y=88 was built. A slow world load let the host fall onto terrain without Resistance.
  - Fix: it now builds the floor, then teleports.
- **trigger_bot_lan:** 33/34. "A physical click is blocked by the guest's shield" saw no hurt.
  - Cause: the click was made before `hurts()` cleared the server's hurt log, so a quick server logged the blocked hit and the reset wiped it.
  - Fix: the click now runs inside the window, as the later Select-first-hit check already did.

Both fixes change only scenario timing; the checks themselves are unchanged.

Ledger: target/ledger-updates/clicker-movement-debt.json is applied. Every check in the five evidence results passed (18, 42, 34, 19 and 26). The ledger now has:
- validated: 90
- implemented-core: 64
- integrated: 37
- not-started: 246
- excluded-approved: 13
- blocked: 12
- not-applicable-reviewed: 10

## 2026-10-31: Panic validated (tools/panic_scenario.py)

New scenario tools/panic_scenario.py: a fresh isolated home on main 8987b8d (bundle c8e2ef58a77d, the merged build). It passed 12/12; evidence is in docs/evidence/coordinator-panic.

Fullbright, Sprint and NoHurtCam start enabled, each with its own bind.
- **Re-enable off (default):** the default F10 bind disables all three, and a second F10 restores nothing. Panic itself never stays enabled.
- **After a relaunch with Re-enable on:** F10 disables the set, and a second F10 restores exactly that set.
- **The reference `U(mod)` reset:** after a Panic, enabling Fullbright through its bind forgets the saved set. The next F10 disables Fullbright, and the one after it restores only Fullbright.

module.panic: integrated → validated (target/ledger-updates/coordinator-panic.json). The visible-by-default, F10-bound deviation stays as recorded in decisions.md.

## 2026-10-31: Workers resumed after an API 403; Freelook unblocked; re-pin anticheat note

All ten round-3/4 workers stopped at about 19:55 on a transient "API Error: 403 Not authorized". Their worktrees kept their commits and uncommitted edits, and each was resumed in its own thread with that state. The merged clicker-movement-debt and hud-client worktrees were removed: 0 commits ahead of main, clean.

Freelook (module.freelookhudmodule and six modes) was `blocked` as "needs a Horizon camera-rotation hook". That was wrong. movement-b's Freecam adds cancellable HEAD hooks on `perspective::Game::player_camera_entity` (a replacement camera entity) and `turn_player` (mouse turns), which is that capability. Freelook moves to movement-b and shares those hooks through one dispatcher each. The reference never passes Freelook's `perspectiveMode` to `addValue`, so Perspective is not a user setting and stays at 3rd Person.

The scope-coverage check (target/agent-tools/coverage.py over target/worker-briefs/round2-scope.txt, with the round-3/4 scopes added) leaves no open row unowned. The one exception is the helper `abstractblockinmovementcontroller`, whose status follows its owners.

Re-pin to `5062f225`: upstream's acting combat check (fdfa4fbfa: more attacks than swings in a client tick, or two targets in one tick) runs only on a dedicated server's hub. `dedicated.rs:873` is the only `set_anticheat` call outside tests, and `lan/anticheat.rs` says the hub holds none of it for a LAN world. The integrated-server and LAN scenarios therefore run without it. A dedicated-server run would see blatant modules flagged as designed, which is not a regression.

## 2026-10-31: HUD modules (worker round 3)

Worker hud-modules, branch t3/fdf14b2d from main 4ff7488, Horizon pin 8f91f896a (mixins 0e9229d). Armor Status, Potion Status, Coords, FPS and Compass now draw the reference HUD frames. NoHurtCam and both Weather modes are proven from host frames.

Changed files:
- `src/ui/hud.rs`: the reference layouts.
  - ArmorStatusHudFrame / ArmorStatusItemComponent: 20-tall detailed rows, and 22-tall compact rows 2 apart. The `getDurabilityPercent` edges are none / 1 / 100. Durability is coloured red → yellow → theme green. Low and no-durability rows get a warning fill; a broken piece shows the shield and broken bar for 4 s.
  - PotionEffectsHudFrame: 30-tall rows. A countdown ring empties anticlockwise from the top, going green, then orange (half left), then red (a quarter). Names and MM:SS durations sit at the reference positions.
  - CoordinatesHudFrame: Math.round positions and truncated text x. Has the `drawDirectionArrow` X/Z arrows, and the frame ends 12 past the Z arrow.
  - CompassStripComponent: 1400 tenth-degree steps from 70° left of the heading (wrapped yaw + 180), with a tick every fifth degree. Big and small points get an unbackgrounded shadow copy. `compassarrow` is drawn at half scale, tinted by the foreground.
  - Uses the reference theme colours. The foreground colour only tints what the reference draws in the editor foreground.
  - New tests: `armor_percent_follows_the_reference_edges`, `armor_rows_draw_detailed_and_compact_reference_layouts`, `potion_rows_count_down_with_reference_colours`, `compass_ticks_follow_the_tenth_degree_strip`.
- `src/ui/hud_state.rs`: a piece with no durability counts as low, as the reference's -1 does, so removing it also shows it broken.
- `src/core/registry.rs`: display name "Potion Status". `src/core/mod.rs`: the armor frame height uses ArmorStatusHudFrame's margin (4, or 2 when compact).
- `tools/hud_detail_scenario.py`: new `--part layouts` (the default `all` still runs the old details part first).
  - Live armor and effects on the player, captured at GUI scale 2 and 1 in two seeded setting sets: the defaults, then compact armor, background off, vertical coordinates, negative effects only and a cyan foreground.
  - Then the effects counting down, legs removed (broken, then gone), and every module off and back on through its bind.
- `tools/no_hurt_camera_scenario.py`: a real `damage` hit while facing a brick wall, frames over the hurt tilt compared with the still frame before the hit, for on / off / on again.
  - Command feedback is off, because the feedback lines scrolled the chat and polluted the diff.
  - The GUI toggle finds the Render frame and the NoHurtCam row through main's `tools/gui_layout.py` (resolved in the merge). The old fixed clicks toggled Reach Display after NoHurtCam moved frames in 1336a94.
- `tools/weather_modes_scenario.py` (new): Raining under a clear server sky and Clear under a raining one (seeded through a restart). Each captures off / on / off frames, plus a frame of the server weather the mode should look like.
- `tools/settings_parity.py`: `VAPE_RS_REFERENCE` names the reference from a worktree.
- `docs/decisions.md`: infinite effects, geometry icons, the Vape GUI scale factor, and foreground tinting.

Feature ids (ledger update target/ledger-updates/hud-modules.json, all `validated`):
- module.armorstatushudmodule
- module.potioneffectshudmodule
- module.coordinateshudmodule, plus .mode.horizontal and .mode.vertical
- module.fpsdisplayhudmodule
- module.compasshudmodule
- module.nohurtcamerahudmodule
- module.weatherchangerhudmodule.mode.clear and .mode.raining

The validated parent module.weatherchangerhudmodule gains the mode evidence and hook `client-frame`. module.hudmodule stays with hud-client (not-applicable-reviewed).

Scenarios, each in a fresh isolated home. Evidence is in docs/evidence/hud-modules-*. The final runs are on head 74a9aa4 (main 7e48db7 merged); the pre-merge runs are on base 4ff7488. The same three scenarios also passed after the first merge (608c800): `hud-layouts-8rz4urv1` 8/8, `no-hurt-camera-gxtq2c3t` 7/7, `weather-modes-6ww1o5th` 13/13.
- `hud_detail_scenario.py --part layouts`: 8/8 final (`hud-layouts-hxgrbp9r`, hud-modules-final-layouts) and 8/8 pre-merge (`hud-layouts-pokp7tue`, hud-modules-layouts).
  - 12 captures each, inspected. Every element sits where the reference draws it at both scales, the settings change it, and with every module off the host view is unchanged.
- `no_hurt_camera_scenario.py`: 7/7 final (`no-hurt-camera-jhph_tam`) and 7/7 pre-merge (`no-hurt-camera-hyms7sjv`).
  - Largest frame diff over the hurt tilt: 0.62 on, 20.88 off, 0.15 on again (pre-merge 0.51 / 21.27 / 0.10). Frames are level when on and tilted when off.
  - The bind, the GUI toggle, restart persistence and Panic all pass.
- `weather_modes_scenario.py`: 13/13 final (`weather-modes-ywj9gvqr`) and 13/13 pre-merge (`weather-modes-sm833i4s`).
  - Raining: sky luma off 191.2, on 93.9 (server rain 92.5), after 191.2. The server stays clear.
  - Clear: off 93.2, on 190.1 (server clear 192.5), after 93.5. The server keeps raining.
- Pre-merge regressions: `hud_detail_scenario.py --part details` 7/7 (`hud-details-1h6yuls5`), `hud_editor_scenario.py` 9/9 (`hud-editor-jg3sp6nx`), `hud_modes_scenario.py` 5/5 (`hud-modes-cpxfkdi3`), `hud_readouts_scenario.py` 7/7 (`hud-readouts-b2j7ahsx`).
- Settings parity: 645 definitions, no entries for these rows. Armor 1/1, Coordinates 1/1, Potions 2/2 and Weather 1/1 match; Compass, FPS and NoHurtCam declare no settings of their own.

Failures fixed along the way:
- Chat and the tutorial toast covered the panels; the layouts part hides them.
- Compass clamping and expired effects.
- The no-hurt-camera on-again pass measured 4.45 until command feedback was turned off.

Gates, final on 74a9aa4:
- `cargo fmt --all --check`: ok.
- clippy `-D warnings`: ok.
- `cargo test --workspace`: 213 + 1 + 4 + 0 passed, 0 failed (198 + 1 + 4 + 0 before the merges).
- payload-test: 213 passed.
- stage + audit: 44 hooks and 29 support modules, original AST restored. Main's `gui-blur` is the 44th; this branch adds none.
- host check: exit 0, 68 warnings, the same count as main.
- host build: exit 0.

Limits and open items:
- HUD text still uses the host bitmap game font and its shadow, not the reference TTF; Geist serves the GUI only. A HUD font switch is global styling across hud-client panels.
- At GUI scale 1 the 0.7× bitmap glyphs sample unevenly.
- Not ported: localization, the HUD editor alpha, and the armor bar glow and rounding.
- Not ported: the reference resets a hidden effect's ring maximum.
- The textures (armor, bar-1, compass*) are drawn as geometry and not shipped.

Next: a reference-font decision for the HUD and editor alpha, coordinated with hud-client.

## 2026-10-31: hud-modules (round 3) merged into main

Merged `t3/fdf14b2d` (head dc943ce) as 10bd7ad. The worker ported the reference HUD frames and validated ArmorStatus, PotionEffects, Coordinates (both modes), FPS, Compass, NoHurtCam and both Weather modes; 11 ledger entries, 10 of them implemented-core → validated (validated 91 → 101).

Gates on merged main (`gates.sh --host`): fmt, Clippy `-D warnings`, tests 431 passed / 0 failed, payload-test, stage/audit, host check and build.

Scenarios on merged main, each in a fresh isolated home: hud_detail 8/8, weather_modes 13/13, hud_editor 9/9, hud_modes 5/5, hud_readouts 7/7 and no_hurt_camera 7/7. The first no_hurt_camera run failed 5/7 at load average 10–12: with the module off, the first capture after the hit already fell past the ten-tick tilt (frame differences 1.49, 0.18, 0.22, 0.29, 0.33, against 21.15, 20.89, 15.09, 6.13, 1.67 on an immediate rerun). The scenario now measures the module-off pass up to three times when it misses the window. Every attempt stays in measurements.json, and the module-on passes are still checked once against the module-off peak. It passed 7/7 on the next run. Post-merge evidence: docs/evidence/main-hud-modules-{layouts,weather-modes,no-hurt-camera}.

Open, from the worker: HUD text still uses the host bitmap font (a cross-HUD decision shared with hud-client); localization, the HUD editor's transparency and the armor bar's glow are not ported.

## 2026-10-31: status and README refreshed; workers told to wrap up

- All nine round-3 workers were told to finish only their current item and to update progress.md, hooks.md and decisions.md (append-only). Each writes its ledger file, merges main `97dbaa7`, runs the gates and sends a final report naming its unfinished scope. Their branches are merged one at a time, with gates and scenarios rerun on main.
- docs/status.md was rewritten for main `97dbaa7`. It covers ledger counts (472 rows: 101 validated, 36 integrated, 54 implemented-core, 246 not-started, 12 blocked, 13 excluded-approved, 10 not-applicable-reviewed), the validated, integrated and implemented-core module lists, the work in flight, host blockers, gate and scenario evidence (431 tests, 44 hooks, 29 support modules), Phase 8 status and the re-pin candidate `5062f225`. Performance is still unvalidated until an idle-machine run.
- README "What works today" now lists only scenario-validated modules as tested. Integrated and partly connected modules are named separately. LongJump, Step and AntiFall are no longer advertised.
- New finding: 37 category-level reference classes have no ledger rows. Most are modules ModManager never registers (LongJump, AntiFall, Step, Strafe, Phase, Regen, OmniSprint, PotionSaver, AntiFML, DiscardedBlink, KnockbackTest, SelfDestruct, debug modules). The port ships LongJump, AntiFall and Step (compile-only, 2026-10-30) although the reference GUI never shows them. Open: decide whether to track them as extras or drop them for fidelity.
- Tests: docs only; no code changed. Gates for main `97dbaa7` are in the hud-modules entry above.

## 2026-10-31: combat part A (worker round 2)

Worker combat-a, branch `t3/1e32141e`. Main `97dbaa7` and the docs-only `8203df1` are merged in.

Changed files:
- Pure modules:
  - `src/modules/combat/hit_select.rs` (new)
  - `src/modules/combat/block_hit.rs` (new)
  - `src/modules/combat/hit_flick.rs` (new)
  - `src/modules/utility/target_filter.rs` (new)
  - small edits: `rotation.rs` (`Managed::tick_by`), `silent_aura.rs` (controller hand-off), `clicker.rs` (AutoClicker holds entity clicks that HitSelect would cancel), `blatant/outbound.rs`, `render/esp.rs` (TargetFilter recolour) and `targeting/filter.rs`
- Runtime glue: `src/core/combat_extra.rs`, `combat_runtime.rs`, `mod.rs`, `registry.rs` and `hud_extras.rs`.
- Host side:
  - five new hooks and three support modules: `mixins/vape_rs/hit_select.rs`, `block_hit.rs`, `teams.rs` and the `adapters/` entries
  - edits to `aura.rs`, `combat.rs`, `packets.rs` and `horizon-mixin.toml`
- Scenario tool: `tools/combat_a_scenario.py`.

Feature results (ledger updates in `target/ledger-updates/combat-a.json`):

| Feature | Rows | Status |
|---|---|---|
| HitSelect | `module.hitselect`, both modes (Normal, Right-click use cancel), helpers `module.wtapsprintresetmode` (with its KB reduction and Critical hits modes) and `module.wtaprightclickusecancelmode` | validated |
| BlockHit | `module.blockhit`, modes Manual/Predict/Auto/Lag, helpers `module.manualblockhitmode`, `predictblockhitmode`, `autoblockhitmode`, `lagblockhitmode` and `blockhitmode` | validated |
| TargetFilter | `module.antibot` (TargetFilter), helper `module.antibotentitycache` | validated |
| HitFlick | `module.hitflick`, helper `module.hitflickadaptiverotationcontroller` | implemented-core |

How each landed:
- **HitSelect** uses the reference wtap-package classes for its modes. It cancels through:
  - `hit-select-attack` (cancellable HEAD on `remote_start_attack`, priority 110)
  - `hit-select-use`
  - `hit-select-continue-attack`
- **BlockHit**:
  - On 26.3 it blocks with the off-hand shield (see decisions).
  - `block-hit-mouse` covers Manual and Auto.
  - `block-hit-send` covers Lag's held release-use queue.
  - Predict's damage notice comes from the inbound damage and entity events.
- **TargetFilter**:
  - Modes: Teams by server and Teams by color. Colours are detected from the player list, which is the reference's 26.3 path.
  - It is wired into the shared target filter, so KillAura, SilentAura, AimAssist and TriggerBot all honour it.
  - It recolours ESP.
- **HitFlick (pure port only)**:
  - Implemented: the flick phases, the adaptive controller speeds read on every update, and the managed rotation shared with SilentAura.
  - It shares the primary action claim with BlockHit Lag, and FakeLag Repel yields to either.
  - Not hooked in the host, and the aura passes an empty view, so it never leaves Idle in the host.

Scenarios. Each ran in fresh isolated homes through `tools/native_session.py`, on this branch's host builds of the work in progress. Each `build.json` records `source_dirty: true`: the HitSelect and TargetFilter runs on `574e57d`, the BlockHit runs on `bd28e42`. Those changes were committed as `bd28e42` and `e2efab5`; none of the runs postdate HitFlick `fa4aa29` or the merges. Evidence is in `docs/evidence/`:

| Evidence dir | Checks | What it shows |
|---|---|---|
| `combat-a-hitselect-normal-sp` | 9/9 | Normal cancels most clicks inside the invulnerability window; a cancelled click still swings |
| `combat-a-hitselect-rcuc-sp` | 9/9 | Right-click use cancel drops clicks on the invulnerable cow, without a swing |
| `combat-a-hitselect-kb-sp` | 9/9 | KB reduction: every click after the received knockback goes through |
| `combat-a-hitselect-crit-sp` | 9/9 | Critical hits: clicks while rising after the knockback are cancelled |
| `combat-a-blockhit-manual-sp` | 10/10 | Manual |
| `combat-a-blockhit-auto-sp` | 12/12 | Auto |
| `combat-a-blockhit-lag-lan-guest` | 12/12 | Lag on a LAN guest: the held release-use stalls the guest on the host |
| `combat-a-blockhit-predict-lan-guest` | 11/11 | Predict on a LAN guest |
| `combat-a-targetfilter-lan-guest` (plus `-lan-host`) | 20/20 | KillAura spares a same-team host and attacks one in another team; Teams by color detects red `#FF5555`, spares a red host and attacks a blue one; ESP captures |

Gates on head `5ed4f97`:

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | ok |
| Clippy `-D warnings` | clean |
| `cargo test --workspace --locked --offline` | 238 + 1 + 4 + 0 passed, 0 failed |
| payload-test | 238 passed |
| stage + audit | ok: 49 hooks (47 HEAD + 2 MODIFY_ARG) and 32 support modules, original AST restored; this branch adds 5 hooks and 3 modules to main's 44/29 |
| host check | not run on this branch: the queued locked job was stopped at the coordinator's request; the coordinator runs `gates.sh --host` (host check and build) and these scenarios on main after the merge |
| host build | not run on this branch (same reason) |

Limits and open items in this scope:
- HitFlick host side:
  - the physical (`play_mouse`) and synthetic (`attack_once`) attack intercepts, which are the reference attack-cancellation adapters
  - Blink's packet hold
  - the `set_sprinting` cancel
  - the forward and sprint key owner
  - a scenario
- `module.physicalattackcancellationadapter` and `module.syntheticattackcancellationadapter` stay not-started. In the reference they serve HitSwap and AutoMace (combat-b) and HitFlick's intercepts.
- Not started:
  - SilentAura: the Ring and Box render modes, Show target, Target color and Attack color, Break blocks (with its whitelist, items and delay), Kiss rotation and `onSyntheticAttack`, plus `module.silentauraaimjitter` and `module.silentauraentityidcomparator`
  - KillAura's Show target, Target color and Attack color
  - AimAssist's Adaptive mode, with `module.aimassisttargetingsubmodule` and `module.aimassistworkerthread`
  - the riding-packet and third-person rotation in the combat rotation claim
- TargetFilter:
  - The Invalid Player Spawn notification is not ported.
  - The scenario exercised KillAura only. The other three consumers share the filter and have unit tests.
  - The 16 "Your team color" rows (`module.antibot.mode.*`), Auto-Detect and `module.antibotstatetracker` are legacy-only (< 1.21.11). They are left at not-started for a not-applicable review.
- BlockHit:
  - ItemMacroAction's BlockHit interaction is not ported.
  - The 0.25 s shield warm-up limits Predict.
- The primary action claim is two OR'd flags, not a shared claim object.
- The header on line 3 of docs/hooks.md still gives the old 38/25 count; the current count is in the note at its end.

Next: the HitFlick host intercepts, which would also give the attack-cancellation adapters a host side for combat-b, then the SilentAura render modes.

## 2026-10-31: inventory (worker round 2)

Fixed or ported:
- Refill: when the player closed the inventory inside the first click delay, Refill reopened it. Now `Refill::observe` runs every update, so finishing (close and disable) isn't paced by the delay. Test: `a_close_inside_the_first_delay_finishes_without_reopening`.
- AutoTotem "Silent open" and "Silent move delay":
  - The swap happens with no screen shown.
  - Movement, use, attack and break are held for the session plus one delay, through three new HEAD hooks (`auto-totem-use`, `auto-totem-attack`, `auto-totem-break`; see hooks.md).
- ChestSteal "Check in menu" now defaults to off. AutoHeal's hidden "Inventory Only" is not ported (decisions.md).
- InventoryManager / InvCleaner: the earlier commits are listed in decisions.md:
  - `d831f4e`: best armor
  - `4c1e905`: idles without a profile
  - `38949b6`: AutoHotbar any material

Validation:
- Gates:
  - fmt clean
  - all-target Clippy `-D warnings` clean
  - 216 lib + 3 integration tests pass
  - payload-test passes (216)
  - the fast host build passes, and stage/audit removes exactly 46 hooks and 29 support modules
- Host scenarios: three, all in survival on fresh isolated homes. Captures were inspected.
- `tools/inventory_planners_scenario.py`: 10/10 cases pass (`inv-plan-8y1g__lh`). Every case checks that item counts are conserved, nothing stays on the cursor, the selected slot is unchanged, the screen ends closed and the module turns off.
  - InvCleaner: drops 4 rotten flesh, 1 harmful splash potion, 1 stone sword and 5 sticks.
  - InvCleaner, interrupted with Escape: 3 thrown, 5 left, with no reopen.
  - InvCleaner, user cursor stack: it waits, and the 2 held flint never drop.
  - InvCleaner, item picked up mid-run: the picked-up items are cleaned in the same run.
  - InventoryManager: it equips armor and drops junk. With a full inventory, the stone sword displaced from slot 19 is kept, not lost.
  - AutoHotbar: puts the rules' items in their hotbar slots; with a user cursor stack it waits.
  - ArmorSwitch: switches there and back. When interrupted, only the head is swapped, and the rerun changes nothing.
- `tools/inventory_scenario.py` (`inv-rec-opt5z12g`):
  - Refill interrupted: 0 hotbar soups.
  - Refill complete: 3 soups on the hotbar, 2 left in main.
  - ChestSteal interrupt and reopen: 1 item taken, then 6.
  - AutoTotem equip: totem in the offhand, 1 left in main.
- `tools/inventory_parity_scenario.py` (`inv-parity-ophwsw3r`):
  - ChestSteal Best only: takes the diamond helmet and 32 cobblestone, leaves the stone sword (worse than the held diamond sword) and closes the chest.
  - AutoTotem Silent open:
    - The screen stays `playing` throughout, with W and the use key held.
    - The hold lasts 0.486 s (30 samples), and no snowballs are thrown during it.
    - The totem is equipped at 0.327 s, inside the 0.26–0.746 s window.
    - Walking (0.118) and throwing resume afterwards.
- Evidence is in docs/evidence/inventory-r2-{planners,recovery,parity}/.

Open:
- InventoryFill has no host scenario. The control socket can't hold a mouse button across frames in a container screen: `mouse` requires the playing screen and never sets `physical_buttons`, and `drag-at`/`click-at` send the press and release in one event batch. It stays integrated.
- AutoHotbar "Only best" scores items with our own categories, not the reference's per-class comparators (food nutrition×saturation, the potion per-effect amplifier compare, attack-speed and fire-aspect terms). The comparator helper rows stay below validated.
- AutoTotem's non-silent screen does not yet cancel the player's own clicks while AutoTotem has the inventory open (the reference's `onWindowClick`; decisions.md).
- AutoArmor's Delay range is out of scope for this round.

### Later in the round (final head)

Landed after the runs above:
- `d75d562`: AutoHotbar "Only best" uses the reference's per-class comparators, menu-order candidates and run-long touched slots (decisions.md). This resolves the comparator item under "Open" above.
- `3d1ea7f`: InventoryManager profile selection uses `findByName`, case-insensitive. No match selects nothing.
- `4dd6f8f` and `f4fd2cd`: AutoHeal Silent is ported, so it is no longer blocked.
  - Custom items are used at onTick with a server-only held-item change, and the client's selected slot never moves.
  - "Potions" swaps the potion into "Slot" and sends 88.99 pitch through `auto-heal-pre-motion` (HEAD of `remote_send_state`).
  - `auto-heal-post-motion` (HEAD of the empty `native_tick`, right after the motion packet) throws it. The camera never moves.
- `f4fd2cd`: Throwpot's tie order follows `ItemDataComparator` (decisions.md).
- Merged main at `5d44e13` (10bd7ad) and `109d27c` (97dbaa7).

Gates on `109d27c`:
- fmt clean
- all-target Clippy `-D warnings` clean
- tests: 246 lib + 1 integration + 4 xtask pass
- payload-test passes (246)
- host build passes, and stage/audit removes exactly 49 hooks and 29 support modules

Scenarios rerun on the clean `109d27c` build, each in survival on a fresh isolated home. Captures were inspected.
- `tools/inventory_planners_scenario.py` `inv-plan-2tmlf9o9`: 11/11, the 10 cases above plus `hotbar_comparators`.
  - The latter takes an iron pickaxe over the faster golden one, the Power II bow, Swiftness II, and golden carrots over pumpkin pie.
  - Case 7 takes the iron sword over the stone and wooden ones.
- `tools/inventory_scenario.py` `inv-rec-a3h0tumc`: 4/4.
  - The first run, `inv-rec-i0ftuvdr`, passed both Refill cases. It then failed before ChestSteal: `interact` reported the player 42.9 blocks from the chest at load average 17. The rerun passed.
- `tools/inventory_parity_scenario.py` `inv-parity-skftk8v_`: 2/2.
  - ChestSteal Best only passes.
  - AutoTotem Silent open: the screen stays `playing`. The hold lasts 0.591 s over 35 samples, the totem is equipped at 0.417 s inside the 0.266–0.857 s window, and walking resumes at 0.118.
- `tools/auto_heal_silent_scenario.py` `inv-heal-sqi9ovc6`: 2/2.
  - Custom item: an Instant Health splash potion in slot 4.
    - Nothing is used while the inventory screen is open.
    - After it closes, health goes from 10 to 14, the client's slot stays 1 and the snowballs stay 16.
    - The server's `SelectedItemSlot` is 0, and a right click throws a snowball (16 → 15).
  - Potions with Replace: the potion in inventory.13 is swapped into Slot 6 and thrown, and health goes from 10 to 14.
    - The camera stays at yaw 0, pitch -10 throughout.
    - The client's slot stays 1, the stick stays in slot 1, and nothing is left on the cursor.
  - The first run, `inv-heal-whkoefuz`, looked level, so its splash missed the player. Case 1 now looks down, because custom items keep the camera's look, as in the reference.
- Evidence is in docs/evidence/inventory-r2-final-{planners,recovery,parity}/ and docs/evidence/inventory-r2-autoheal-silent/.

Still open in this scope:
- The InventoryManager/InvCleaner rule editor UI (brief part B) is not built. The reference has about 4,200 lines of cleaner UI and 1,410 of HotbarSlotRule UI. Its rows stay not-started.
- InventoryFill: no host scenario, because the harness can't hold a mouse button in a container screen (above).
- AutoTotem's non-silent `onWindowClick` cancel.
- AutoHeal deviations:
  - no same-slot swap
  - the crafting grid isn't searched
  - vanilla stew and food are not eaten by a single use
  - Silent "Bowl mode" runs through the inventory session
  - the bowl modes (Throw, Stack, None) have no scenario
- AutoHotbar deviations: `findOverflowSlots` kinds, and moves are number-key swaps.
- Modes without a scenario:
  - the Toggle activations
  - ArmorSwitch gold, leather and chain
- ChestSteal's distance comparator: the take order isn't asserted in a host scenario.
- ItemDataComparator: the Throwpot order isn't asserted in a host scenario.
- InventoryActionGuard: no combat scenario.
- ThrowDebuff orders nearest-first; the reference doesn't sort. Left to its owner.
- Host gates: the host build above ran on `109d27c`. `5195a4f` and later change only docs and the AutoHeal scenario tool. On the coordinator's instruction, the post-merge host check and build are not run here; the coordinator runs `gates.sh --host` and these scenarios on main after the merge.

## 2026-10-31: modern-item combat (worker round 2)

Worker combat-b, branch t3/3acb15a0. Main 97dbaa7 is merged.

**Landed**

- **HitSwap (module.hitswap): validated.** src/modules/combat/hit_swap.rs, with the shared dispatch in src/modules/combat/weapon_swap.rs and src/core/modern_combat_runtime.rs.
- **AutoMace (module.automace): integrated.** src/modules/combat/auto_mace.rs.
  - Manual, Auto, Density and Breach are validated.
  - Aim, Silent aim and the Elytra swaps are blocked: they need a fall simulation the host can't run without side effects.
  - module.automacerotationcontroller is blocked.
- **ShieldBreaker (module.shieldbreaker): validated.** src/modules/combat/shield_breaker.rs.
- **TriggerBot overrides.** TriggerBot's cooldown and Shield check bypasses for ShieldBreaker, HitSwap and AutoMace are wired through `vape_modern_combat::trigger_assist`. TriggerBot's synthetic attack runs through HitSwap's swap; tools/modern_combat_scenario.py covers this.
- **Host bridge.** mixins/vape_rs/modern_combat.rs is the support module `vape_modern_combat`. It needs no new hooks; it is called from mouse-bind, client-tick, auto-tool-attack and remote-attack.
- **AntiFireball (module.bowaimbot, display AntiFireball): implemented-core.**
  - Code: src/modules/combat/anti_fireball.rs and src/core/anti_fireball_runtime.rs, plus registry, settings, and the setEnabled/disable/session hooks in src/core/mod.rs.
  - Also added: `Claim::pending` in rotation.rs and `Owner::AntiFireball` in movement_input.rs.
  - The reference has no separate bow aimbot.
  - There is no host mixin yet, so the module does nothing in game.
- **Reach (module.reach): still blocked.** The exact missing capability is now named in the ledger and decisions.md. The server re-aims and re-picks a guest's attack at 3 blocks; it has no vanilla `canInteractWithEntity(box, 3.0)` id check.
  - Misplace is client-side in mechanism, but it is blocked by the same capability, so it is not ported.
  - module.autoclickerentitypositionstate follows it as blocked.

**Scenarios** (fresh isolated homes through tools/native_session.py, HORIZON_SERVER_THREAD=1; screenshots inspected)

- tools/modern_combat_scenario.py, single player: 24/24 (target/scenarios/modern-combat-hufocm5c). Density V smash 52.2, Breach IV 34.0, sword 10.5.
- tools/shield_breaker_scenario.py, two owned processes over LAN: 23/23 (target/scenarios/shield-guest-1u499pyc).
- Evidence is copied to docs/evidence/combat-b-modern/. The SP run's 2 MB commands.json is not copied.
- Earlier failed or partial attempts are kept under target/scenarios only:
  - modern-combat-3rsiwg6v, 4wsdwtah, hr6jwuoa, pskd2ujd, vslh5mxc
  - shield-guest-56sh7_gg, bv7hk71h, gumvj60z, mq5zvtwb, oxm28bs2
  - These runs were harness fixes; one is the persistent control socket that a one-tick slot needed.

**Gates** (merged tree)

- `cargo fmt --all --check`: ok.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: ok.
- `cargo test --workspace --locked --offline`: 251 passed (246 + 1 + 4 + 0), 0 failed.
- `cargo run -p xtask --locked --offline -- payload-test`: 246 passed, 0 failed.
- Stage and audit: ok. "original AST restored after removing exactly 44 hooks and 30 support modules; other inputs unchanged".
- Host check under the lock: CHECK_RC=0 (21:39:48 to 21:50:51).
- Host build: skipped at the coordinator's request, to shorten the lock queue. The coordinator runs gates.sh --host (host check and build) and these scenarios on main after the merge. The scenarios above ran on host builds of this branch before the merge with main.

**Ledger.** /home/bob/Documents/vape-rs/target/ledger-updates/combat-b.json has 11 rows:

| Status | Rows |
| --- | --- |
| validated | hitswap, shieldbreaker, automace.mode.manual/auto/density/breach |
| integrated | automace |
| implemented-core | bowaimbot |
| blocked | automacerotationcontroller, reach, autoclickerentitypositionstate |

**Unfinished in scope**

- AntiFireball's host mixin and its scenario.
  - The mixin needs: a projectile snapshot, the crosshair at the silent rotation via `redirectable_hit`/`mob_hit`/`before_block`, `S::Attack` on a server, and the movement-writer requests plus Sprint's `movement_locked`.
- CrystalAura and its helper rows are not started. The host supports them: end_crystal.rs, game/end.rs.
- AutoAnchor and its helper rows are not started. The host supports them: respawn_anchor.rs.
- AutoMace's Aim, Silent aim and Elytra are blocked, as above.
- HitSwap's Swords option and Limit to items, and ShieldBreaker's Double click and Limit to items, are unit-tested only.

## 2026-10-31: render (worker round 2)

Branch `t3/4e786919`, with main 97dbaa7 merged (6afbbd9).

Landed:
- Validation of the round-1 render modules, on and off, at GUI scale 2 and 1 and two camera distances: Tracers, NameTags, Search, ESP (3D, 2D, Outline), SpawnerFinder, StorageESP, Trajectories, Arrows, Health, Explosions, PropHunt and MurdererFinder (with its Callout through the host's chat send).
- Ports: Projectiles, Indicators (Always, Threat, Hit Only), BedPlates, Block Overlay, and ItemESP Group Items. Fullbright's two modes are validated through `tools/legit_render_scenario.py`.
- Fidelity fixes: Tracers registers only the reference's own "Enemy Only" ("Enemies List Only" is removed), and ESP has none. SpawnerFinder's whitelist is labelled "Spawners".
- Frame-cost bounds: the host builds snapshots and surveys only for the modules that are on (see decisions.md).

Scenarios, each in a fresh isolated home:
- `tools/render_scenario.py --part sp`: 21/21 (`render-sp-tt731e63`).
- `--part all`: LAN 14/14 (`render-guest-ogt7j7py`, host `render-host-t2et199g`); its SP part failed 2 checks, superseded by the SP run above:
  - `trajectories-bow-far-mob`: a bow lob at pitch -82 had to land within about 0.1° of pitch to hit the zombie's box. The check is now `trajectories-snowball-far-mob`: a snowball thrown 10° up, where any pitch from -7° to -13° hits. Red path pixels: 98 on, 0 off, in all four views.
  - Indicators Hit Only: the hit capture missed the arrow while the legit scenario ran alongside. Run alone: red 622 on the hit, 0 / 0 on the miss.
- `tools/legit_render_scenario.py`: 40/40 (`legit-render-nftqe3z2`). Fullbright's dark-room luma, off / on / after: Night Vision 8.5 / 70.2 / 8.3, Gamma 7.9 / 87.0 / 8.2.
- Captures were inspected through `tools/contact_sheet.py` and individually.
- Evidence: docs/evidence/render-r2-{sp,lan-host,lan-guest,legit-render}.

Gates on 6afbbd9 plus this commit's docs and scenario edits (Python only):
- `cargo fmt --all --check`: ok.
- Clippy `-D warnings`: ok.
- `cargo test --workspace`: 250 + 1 + 4 + 0 passed, 0 failed.
- payload-test: 250 passed.
- Host stage, check and build on 6afbbd9, under the lock: exit 0. Audit: 44 hooks and 29 support modules, original AST restored.
- The coordinator runs the host check and build again after merging.

Re-checked at pin 8f91f89:
- Chams and XRay stay blocked, each on the exact missing host capability in decisions.md.
- MotionBlur has real hook targets, so it is no longer host-blocked. It is not-started, for worker/hud.

Open:
- MotionBlur is not implemented. The plan is in decisions.md.
- Perf after the frame-cost bounds is not re-measured. Before, in ms of CPU a frame: plain 1.042, all modules 1.725, esp 1.599, name-tags 1.207.
- ESP Skeleton is blocked: no player-model bone poses.
- `delays_perf`'s NoClickDelay failure is outside the render scope.

Main cdc0228 (combat part A) merged afterwards. The two code conflicts were unions of four new module ids each, in `src/core/registry.rs` and in `src/core/mod.rs`'s non-HUD list. On the merged tree: fmt ok, Clippy `-D warnings` ok, `cargo test --workspace` 275 + 1 + 4 + 0 passed, payload-test 275 passed. The coordinator runs the host check and build after merging this branch.

## 2026-10-31: inventory utility debt (worker round 3)

Worker inventory-utility-debt, branch t3/a66f4a9c. Merged main 7e48db7 (7ceb21f) and 10bd7ad (a2eb4a1); main's Refill::observe is kept. This round brings Refill, Throwpot, ThrowDebuff, AutoArmor and AutoTool to the reference. All five pass the settings-parity audit, and every mode was run in fresh homes.

Changed files:
- src/modules/utility/auto_armor.rs: the reference AutoArmor flow.
  - Open timer 100 + Delay and inventory-key timer 200 + Delay, both reset on screen change, in combat and before closing.
  - Queued clicks run one per Delay sample. This fixes the Delay gap.
  - Drop equipped clicks outside the menu (slot −999).
  - Check durability, Inventory only, Open inventory and Combat check follow the reference.
  - mixins/vape_rs/inventory.rs scores armor values from the host's ItemInfo.
- src/modules/utility/refill.rs: the reference onEnable check. With no empty or junk hotbar slot, or no healing item for the Type, the module disables without opening the inventory.
- src/modules/utility/throw_items.rs and src/core/throw_runtime.rs (Throwpot and ThrowDebuff only; AutoHeal untouched):
  - Throwpot's Type × Mode choice: Dynamic's budget counts the stew's 8 HP, ties are broken by distance from the saved slot, and scrolling starts from the current slot.
  - ThrowDebuff's All, First and One of each modes; its Delay and Scroll timers start elapsed.
  - mixins/vape_rs/transactions.rs drives the sequences.
- src/modules/utility/auto_tool.rs:
  - The reference getWeaponDamageScore: a slot must beat the empty hand's 1.0.
  - The guards hold a swap without cancelling it.
  - Pending swaps keep their timers. The sneak state comes from the host.
- src/core/inventory_runtime.rs and src/core/hud_extras.rs: small hooks for the above. The Text GUI suffix "[In Combat]" shows for AutoArmor. src/inventory/types.rs: armor parts.
- New scenarios: tools/utility_debt_scenario.py (18 cases) and tools/auto_tool_lan_guard_scenario.py (LAN host, guest and friend). The home prefix in tools/auto_tool_guards_scenario.py is shortened for SUN_LEN.

Scenarios: fresh isolated homes through native_session.py, HORIZON_SERVER_THREAD=1. Every run used one build: bundle 4f0131d5c301 from d8a4783 (clean tree, main 10bd7ad merged), Horizon 8f91f89, mixins 0e9229d, fast profile. Evidence is in docs/evidence/inventory-utility-debt-r3/ (31 homes, index.json, build-identity.json).

- **utility_debt: 18/18.**
  - Throwpot: Dynamic 10→18 HP, keeping the Instant Health II and the last pot. Single 10→14. Pots threw slots 4, 3, 2 and left the stew (6→18). Both threw the pot in slot 2, pressed the stew in slot 1, and kept two pots (6→10, trace [2,1,6]).
  - Throwpot Soup selects, presses and restores (trace [[1,false],[1,true],[1,false],[6,false]]). The stew is not eaten (blocked, see below).
  - ThrowDebuff: All threw both Poisons and the Weakness and kept Healing. First threw only the Weakness.
  - Refill Both moved 2 stews and 1 splash into hotbar slots 7-9 (inventory, then playing). Pots moved only the splash. The precheck never opened the inventory.
  - AutoArmor:
    - Full set: 0.923 s at Delay 200 against 0.185 s at Delay 1.
    - Inventory only waits for the inventory. Open inventory opens and closes it. Drop equipped drops the old piece.
    - Check durability: off keeps a damage-100 helmet, on replaces it.
    - Combat check blocks after damage and equips 1.52 s later. The Text GUI shows "AutoArmor [In Combat]".
  - AutoTool weapon: a wooden sword (0.61) never wins; a stone sword is chosen.
- **auto_tool_lan_guard: pass.** Host world opened to LAN, guest and friend clients as two owned local processes. Host moves use the server's tp, because a client-only ctl tp is rejected as "moved wrongly". Each hit waits for the guest to see it.
  - Stationary with mutual looking: held, then released after 105 ticks.
  - Moving with the host 3 blocks away: held 12/12 ticks, released once the host is 16 blocks off.
  - A friends-list host is not a threat.
- **auto_tool_guards, auto_tool and throw_scenario: pass.**
  - auto_tool_guards (7 homes): pending deadlines survive disable and the menu; only while sneaking; item use; the damage guard and its expiry; require-mouse off; weapon instant, disabled, delayed and enchanted.
  - throw_scenario: the legacy Throwpot, One of each and AutoHeal case.

Feature ids (ledger update target/ledger-updates/inventory-utility-debt.json):
- module.refill.mode.both and .pots: implemented-core → validated.
- module.throwpot.mode.single, .dynamic and .pots: implemented-core → validated.
- module.throwdebuff.mode.all and .first: implemented-core → validated.
- module.autotool: implemented-core → validated.
- module.throwpot.mode.soup and .both: implemented-core → blocked. Both's choice logic is validated in-world. The missing host capability is a per-stack consumable component, synced to the client and honoured by the item-use path.
- module.autoarmor: integrated → blocked, only for Open inventory off with Inventory only off. The missing host capability is a screenless window-0 ContainerClick. Every other setting is validated above.

Gates on d8a4783 (main 10bd7ad merged); the rerun after merging main 97dbaa7 is at the end of this section:
- `cargo fmt --all --check`: clean.
- Clippy `-D warnings` (workspace, all targets): clean.
- `cargo test --workspace`: 223 lib, 1 settings_dump, 4 xtask and 0 doc tests, all passing.
- `xtask payload-test`: 223/223.
- `xtask stage`: the audit restored the original AST after removing exactly 44 hooks and 29 support modules.
- `xtask check` under the shared lock: 44 injections, 29 modules, 69 warnings, 0 errors.
- `xtask build` (fast) under the shared lock: 69 warnings, 0 errors, bundle 4f0131d5c301.
- settings_parity.py (VAPE_RS_REFERENCE): 73 report rows, none for these five modules.
- No new hooks or support modules.

Open items in this scope:
- Throwpot soup consumption and the "Throw bowls" drop are blocked on the host consumable capability above.
- AutoArmor's screenless clicking is blocked on the window-0 ContainerClick above.
- Two UI items remain. The reference's "ms" unit on number settings (AutoTool's Swap to delay and Swap back delay, Throwpot and ThrowDebuff Scroll delay, and the Refill Delay range) is missing because the settings Definition has no unit field. The reference setting descriptions are not shown as tooltips. Both are settings-model and GUI work, not host work.

Rerun after merging main 97dbaa7 (merge 829a58a). Since d8a4783 the merge changed only docs/progress.md and tools/no_hurt_camera_scenario.py:
- `cargo fmt --all --check`: clean. Clippy `-D warnings` (workspace, all targets): clean.
- `cargo test --workspace`: 228 passed (223 lib, 1 settings_dump, 4 xtask), 0 failed.
- `xtask payload-test`: 223/223.
- `xtask stage`: the audit restored the original AST after removing exactly 44 hooks and 29 support modules.
- `xtask identity` on the merged head matches the fast build the scenarios ran on: bundle 4f0131d5c301, Horizon and mixins revisions, patches, profile and features are all equal. The scenario evidence above therefore applies to this head.
- The post-merge host check and build were skipped at the coordinator's request, to shorten the lock queue. The coordinator runs `gates.sh --host` and these scenarios on main after the merge.

## 2026-10-31: Movement B (worker round 2)

Branch `t3/5cf7669a` (worker movement-b), merged with main 97dbaa7. Scope was AutoPearl, PearlCatch, Freecam, Freelook, FakeLag Latency/Dynamic, Blink, InvWalk, FastPlace, Strafe and the movement validation debt. The wrap-up order stopped the round after Freelook's host integration.

Changed files:
- Pearls: `src/modules/utility/{auto_pearl,pearl_catch}.rs`, `src/core/pearl_runtime.rs`, `mixins/vape_rs/pearls.rs`, `mixins/vape_rs/adapters/pearl_{use,throw}_item.rs`, `tools/pearl_scenario.py`.
- The shared rotation claim: `src/core/rotation_runtime.rs`, `src/modules/combat/rotation.rs` (it absorbs `src/modules/movement/rotation.rs`), `src/modules/combat/silent_aura.rs`, `src/modules/movement/wind_charge.rs`, `src/core/combat_runtime.rs`.
- Freecam: `src/modules/render/freecam.rs`, `src/core/freecam_runtime.rs`, `mixins/vape_rs/freecam.rs`, `mixins/vape_rs/adapters/freecam_{camera,turn,body}.rs`, `mixins/vape_rs/adapters/no_hurt_camera.rs`, `mixins/vape_rs/input_delays.rs`, `src/core/movement_input.rs`, `tools/freecam_scenario.py`.
- Freelook: `src/modules/render/freelook.rs`, `src/core/freelook_runtime.rs`, plus the Freecam camera, turn and tick hooks.
- Shared, small edits: `src/core/{mod,registry,movement_runtime}.rs`, `mixins/vape_rs/{horizon-mixin.toml,world_actions.rs,adapters/tick.rs}`, `tools/world_movement_scenario.py`, `compatibility.json`, `docs/hooks.md`, `docs/decisions.md`.

Feature IDs, in `target/ledger-updates/movement-b.json` (21 rows):
- validated: module.autopearl, its aggro and on-bind modes, and its helpers (module.autopearlaimlock, autopearlrotationcontroller, autopearlpointrotationcontroller, autopearltrackedpearl); module.pearlcatch with its upward and current-aim modes; module.freecam, module.freecamcontroller, module.freecammoderncontroller.
- integrated: module.freelookhudmodule with its hold, toggle, 3rd-person, forward and backward modes. The hooks are wired and the host check and build compile them; there is no host scenario.
- not-applicable-reviewed:
  - module.freecamlegacycontroller: the reference picks it only on 1.8.9 and 1.7.10.
  - module.freelookhudmodule.mode.1st-person: the reference builds the Perspective value but never adds it, so it cannot be chosen.

Host scenarios, each in a fresh isolated home with HORIZON_SERVER_THREAD=1. The LAN runs use two owned local processes. Evidence is in docs/evidence/movement-b-{pearls,freecam}/.
- `tools/pearl_scenario.py`:
  - AutoPearl Aggro over LAN: 11/11 (`pearl-lan-guest-result.json`). The host throws a real pearl, the guest throws after it, the server takes one pearl and the guest lands near the host's landing.
  - AutoPearl On bind over LAN: 11/11 (`ap-on-bind-guest-result.json`). With no pearl flying, the bind disables the module. After the host throws, the guest selects its pearl, aims visibly, throws once, teleports 44 blocks and the module disables itself.
  - PearlCatch Upward visible 9/9, Upward silent 10/10 and Current aim 10/10 (`pc-*-result.json`, captures `pearl-catch-*.png`).
- World-movement regression after the rotation claim moved: 28/28, visible 6/6 (`world-movement-*-regression-result.json`).
- `tools/freecam_scenario.py`:
  - Defaults 11/11 (`defaults-result.json`). The first run was 10/11: the start-frame check counted 16647 body pixels against a threshold that was too high. The check now reads the head covering the view (body > 5000 and changed > 150000), and the rerun passed 11/11 (`run-all.log`, `run-defaults-rerun.log`).
  - Spawn Fake off 6/6, Move Fake 6/6.
  - The captures were inspected:
    - on enable, the camera is inside the head of the body left behind;
    - backed off, the body stands in front of the red wall;
    - after a 180 degree turn the lime wall shows while the player's yaw stays 0;
    - after the disable the view is back at the player.
- The Freecam and pearl runs above predate Freelook: Freelook's commit then changed the Freecam camera, turn and tick hooks, so that each asks Freecam first and then Freelook. They have not been rerun on a host build of this head. The coordinator runs `tools/freecam_scenario.py` and `tools/pearl_scenario.py` on main after the merge.

Gates, on 237ee3f (main 97dbaa7 merged):
- `cargo fmt --all --check`: ok.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: ok.
- `cargo test --workspace --locked --offline`: 264 + 1 + 4 + 0 passed, 0 failed. Freelook adds `modules::render::freelook` (7) and `core::freelook_runtime` (3).
- payload-test: 264 passed.
- stage + audit: 49 hooks and 31 support modules, original AST restored. This branch adds pearl-use-item, pearl-throw-item, freecam-camera, freecam-turn and freecam-body, plus vape_pearls and vape_freecam.
- host check: exit 0, 80 warnings. All point at the staged `game.rs`; they are dead-code lints and private-interface lints of the same kind as `input_delays`.
- host build: not run by this worker. A queued build was stopped at the coordinator's request to shorten the lock queue; the coordinator runs `gates.sh --host` (host check and build) after the merge.

Limits:
- Freelook has no host scenario. The control socket's state does not report the camera type, so a scenario would have to judge the third-person view and the camera turn from captures. It stays integrated.
- Freecam's Spawn Fake draws the real player body instead of a fake entity (docs/decisions.md).
- The legacy controller and Freelook's 1st Person are not applicable.

Unfinished in this scope (statuses unchanged):
- Freelook's host scenario and validation.
- FakeLag Latency and Dynamic.
- Blink: outgoing-only and the fake player.
- InvWalk: the key byte and the text-field check.
- The FastPlace scenario.
- LAN validation of LongJump, NoFall and Parkour.
- Strafe.

Next: a Freelook capture scenario (bind held, a turn, the third-person view, the player's yaw unchanged, and the perspective back on release), then the items above.

## 2026-10-31: placement and rescue (worker round 2)

Worker movement-a, branch `t3/a1f24057`. Commits: 0d8f682 (the movement rotation merged into the shared rotation claim), 0b1eb2b (GodBridge/TellyBridge pure logic and the movement-task helpers), 1c24462 (runtime and host wiring), f9eb269 (runtime tests: locks, Sprint, use claim, mode swap), 854c5a3 (bridge placements traced along the block reach, and the bridge scenario), and 9772e96 (merge of main 97dbaa7). The `Rotations`/`Shared` API is unchanged. There are no new hooks or support modules (see docs/hooks.md).

Done:
- **Shared rotation.** `src/core/rotation_runtime.rs` ports RotationManager (FixedRotationController as `Fixed`; Scaffold's point controller) over the shared rotation claim. WindCharge, Scaffold Legit and the bridge modes use it, and `src/modules/movement/rotation.rs` is removed. Re-run of tools/world_movement_scenario.py in fresh homes: movement-flwegmyx 28/28 and movement-visible-w245jxfu 6/6. In movement-zvt8yx78 (27/28) the only miss was NoSlowdown's bow timing, which is outside this scope. In movement-visible-lat7a2ee (5/6) the runway was read before the fill landed; the scenario now waits. Evidence: docs/evidence/movement-a-rotation-merge/.
- **Scaffold GodBridge and TellyBridge** are ported near 1:1 and integrated: activation blocks, edge sneak, direction and corners, mode and point rotations, the movement-task keys, the use-item click through the host's use path, and the Sprint movement-input lock. tools/scaffold_bridge_scenario.py at 9772e96, fresh homes (evidence docs/evidence/movement-a-scaffold-bridge/):
  - GodBridge (scaffold-god-9y15_itv), 23/24. It placed 30 stone off the runway (z −4 to −33, y 99) and carried the player past z −20 without dropping below y 100. The Sprint lock held, and Sprint sprinted afterwards (5.51 vs 4.53 b/s). The one miss: after S was released the bridge kept pressing back and strafe for the 60-tick window. The reference's `shouldReleaseControl` keeps bridging while the block 0.25 ahead is air, and here the placements never led that sample, so the hand-off to Sprint was not seen. The capture shows the 1-wide bridge.
  - TellyBridge (scaffold-telly-cppjjyoc), 14/16. Activation, the idle edge-sneak and 6 placements pass. After the second in-air placement the player falls to the catch floor, so "Y increase" is never reached.
- **Gates on 9772e96:** fmt 0; Clippy `-D warnings` 0; `cargo test --workspace` 243 + 1 + 4 + 0 passed, 0 failed; payload-test 0; stage/audit 44 hooks and 29 support modules, original AST restored; host check 0 (77 warning lines); host build 0. The coordinator runs `gates.sh --host` and the scenarios again after merging.
- **Ledger:** target/ledger-updates/movement-a.json.
  - `validated`, with the merged-rotation evidence added: WindCharge, Scaffold Legit, LegitScaffoldMode, ScaffoldEdgeSneakHelper.
  - `integrated`: Scaffold, the GodBridge/TellyBridge modes, mode/4/5/6, BlatantScaffoldMode, TellyBridgeScaffoldMode, ScaffoldPointRotationController.

Unfinished in this scope:
- **TellyBridge in-air fall.** The rotation matches the reference rate. The cause is not found; candidates are the air movement keys while the yaw turns, and the jump distance.
- **GodBridge post-release hand-off.** It needs a scenario that waits for the reference's stop condition, or a port bug found in it.
- **Sensitivity time scale.** The rotation manager runs a constant 50 updates per tick; the reference runs `round(50 × getSensitivityTimeScale())`.
- **Not started:** Block-In (Lowest cost / Hardest, the planner, graph and movement-controller helpers), Clutch, MLG, AutoLadder, and BedBreaker (Normal / Hypixel, its target render rows).
- **Legacy Block-In controllers** (1.8.9/1.12.2) are not yet recorded as not-applicable-reviewed.

## 2026-10-31: client foundation (worker round 3)

Worker client-foundation, branch t3/7064aa90. Rows: client.bindings, client.macros, client.profiles; client.friends next.

Changes so far:
- **Profiles** (`src/core/profile_runtime.rs`, new): the reference profile model (`ProfilesManager`, `Profile`, built-ins).
  - A fresh install seeds "Modern PVP" and "Classic PVP" and selects Modern PVP. A pre-profile live state migrates into a "Default" profile, numbered if that name is taken.
  - The selected profile follows the live state. Switching captures the profile left behind.
  - `PublicProfileSettings` values stay global.
  - Module states are applied only with "Auto-load module states". HUD modules are always restored at startup.
  - A right click applies a profile's saved non-HUD states.
  - New profiles and local imports go first (`addProfile(profile, true)`).
  - The selected profile's trash button is inert ("You cannot delete your selected profile").
  - Per-profile keybinds work in the GUI row menu and are gated by open screens.
  - New client settings: "Auto-load module states" and "Frame positions per profile".
- **Profiles storage** (`src/core/profiles.rs`): profile file names are percent-encoded, so any name stays inside `profiles/`. Non-canonical stems are not listed.
- **Macros** (`src/core/macro_runtime.rs`, `src/input/macros.rs`): names may repeat, as in the reference's `LinkedHashSet`. An edit moves the macro last. GUI edits address macros by position.
- **Bindings**: GUI rebinding scenario (`tools/bindings_scenario.py`) covering chord capture, Escape/left-click clear, the shift-click hold toggle, mouse-button binds and restart.
- **Scenarios**:
  - new: `tools/macro_scenario.py` and `tools/profile_switch_scenario.py`;
  - updated for the new profile flow: `tools/gui_scenario.py` and `tools/text_editor_scenario.py`.

Tests:
- fmt clean; clippy `-D warnings` clean.
- `cargo test --workspace`: 215 + 1 + 4 + 0 passed.
- payload-test: 215 passed.

Host build and native scenarios are pending a rebuild after merging main (608c800). This entry will record those results.

### Wrap-up (round 3, 2026-10-31)

Landed after the entry above (commit 7e4cb2c, plus this wrap-up commit):

- **Gui Color is the accent** (`ThemeColors.z()`, default RGB(5,134,105)): toggles, tab underlines, module cards, macro icons and Text GUI "Match GUI color". `ThemeColors.O` stays fixed.
- **The click GUI over play.**
  - The new `gui-no-pause` hook keeps single-player ticking.
  - The vanilla HUD stays under the GUI, with no dim.
  - The host's "Game Paused" title is removed (`vape_hud::drop_paused_title`).
  - The Text GUI, Target Info and notifications draw over the GUI.
  - The HUD editor keeps its dim.
- **Text GUI "Click disable".** A hover blends the row (20% toward white). A click toggles the row's module. A module switched off this way stays listed with a grey "| Disabled" suffix until the GUI closes.
- **Audit fix.** The first build of this tree failed the audit ("unexpected transformed AST changes: debug_keys.rs"): the staged `gui_render` helper had its `.filter` closure body wrapped in a block. The helper now uses `for`/`if` (docs/hooks.md).

Gates on this branch, before merging main cdc0228:
- `cargo fmt --all --check`: exit 0.
- clippy `-D warnings`: exit 0.
- `cargo test --workspace`: 239 + 1 + 4 + 0 passed.
- payload-test: 239 passed.
- Host build (`xtask build` under the shared lock): exit 0. The audit restored the original AST after removing exactly 45 hooks and 29 support modules. Bundle `d07bec67dcd5…`.

Host scenarios, each in a fresh isolated home on that build:
- `tools/text_gui_click_scenario.py`: PASS 18/18. Evidence: `docs/evidence/client-foundation-r3-text-gui-click/`. With the GUI open:
  - `state.paused` is false and the world clock advances (day time 45 → 84 over 40 ticks);
  - the hotbar is unchanged (RMS 0.46), there are no "Game Paused" shadow pixels, and the Text GUI draws over the GUI;
  - with Click disable off, a hover and a click change nothing;
  - with it on, a hover raises the red row's green channel 14 → 58.5, a click disables AutoClicker and adds the suffix, a second click re-enables it, a third disables it, and closing the GUI drops the held row;
  - Match GUI color: hue 0.598, Gui Color 0.598.
- Regression reruns after removing the GUI dim:
  - `tools/gui_blur_rainbow_scenario.py`: PASS 6/6. Blur on fits the blurred play capture 2.88 vs sharp 14.48; blur off, sharp 0.78 vs blurred 16.10. Evidence: `docs/evidence/client-foundation-r3-blur-rainbow/`.
  - `tools/text_gui_scenario.py`: PASS 11/11. Evidence: `docs/evidence/client-foundation-r3-text-gui/`.

Not run on a current build:
- `tools/bindings_scenario.py`, `tools/macro_scenario.py` and `tools/profile_switch_scenario.py`: their last runs stopped with StaleBuild.
- `tools/friends_lan_scenario.py`: written, never run. Its docstring says so.
- `tools/gui_scenario.py`, `tools/text_editor_scenario.py` and `tools/hud_editor_scenario.py`: not rerun after the GUI changes.

The coordinator runs the host check and build after merging this branch.

Gates after merging main cdc0228 (merge a44cfab), with no host build:
- `cargo fmt --all --check`: exit 0.
- clippy `-D warnings`: exit 0.
- `cargo test --workspace`: 297 + 1 + 4 + 0 passed.
- payload-test: 297 passed.

The scenario evidence above comes from bundle `d07bec67…`, built before that merge.

## 2026-10-31: HUD/client debt (worker round 4, hud-client-debt)

Branch `t3/4dc0aab3`. Commits:
- 645e870: Target Info extras; Clock zone resolution.
- 3c48b16: Replace scoreboard text.
- 90b072b: Clock drops the Windows `reg` subprocess.
- ee9151f: docs and the scenario.

Merges: c1bfc7f (main 8203df1) and b3ab94b (main 578cbe0). The second merge's conflicts were parallel appends to compatibility.json, horizon-mixin.toml, hooks.md and decisions.md. Both sides were kept, main's first.

Landed:
- **Scoreboard "Replace scoreboard text"** (`module.scoreboardhudmodule`).
  - A new `Kind::StringMap` setting. It holds ordered `[find, replace]` pairs, at most 64 entries of 256 characters. A repeated key keeps its place.
  - `replaceScoreText` is ported bug for bug in `src/ui/scoreboard.rs`.
  - The reference's two-field editor is in `src/ui/gui/{mod,input,render}.rs`. Enter in "Find text" moves to "Replace with". ADD has no empty check. The entry list scrolls, and each entry has a remove cross.
  - The reference's >= 1.16.5 branch draws rows and title unreplaced and centres the title by the replaced width. `hud_painter.rs` does the same by shifting the host's sidebar title draw.
- **Target Info extras** (`client.target-info`). These close the three items the row left open.
  - The head preview uses the tab-list face, 12×12.
  - The pots strip counts from four new hooks, `target-info-pot-{use,remote-use,launch,remote-data}`.
  - The damage comparator is enchantment-aware, bug for bug.
- **Clock date order** (`module.clockhudmodule`). "MM / dd" follows the JVM's default-zone resolution: on Linux, `TZ`, then `/etc/timezone`, then the `/etc/localtime` link or file, plus the short America ids. On Windows the zone is unknown, so the date stays "dd / MM". The JVM reads the registry's `TimeZoneKeyName`, but the payload has no registry API, and the capability audit denies the `reg` subprocess the first draft spawned.

Unit tests added:
- settings: `string_maps_keep_insertion_order_and_replace_in_place`.
- scoreboard: `replacement_follows_the_reference_quirks`, plus the definitions test.
- GUI: `string_maps_add_with_enter_between_fields_and_remove_entries`.
- Target Info: `heal_pots_count_for_the_target_and_against_our_own`, `damage_comparison_follows_rotation_util` and `the_face_sits_at_the_header_start_for_players`.
- Clock: `dates_follow_the_zone_order` and `linux_zone_follows_the_jdk_precedence`.

Gates on b3ab94b, after merging main 578cbe0:
- `cargo fmt --all --check`: ok.
- clippy `-D warnings`: ok.
- `cargo test --workspace --locked --offline`: 312 + 1 + 4 + 0 passed, 0 failed (221 + 1 + 4 + 0 before the second merge).
- payload-test: 312 passed.
- stage + audit: 58 hooks and 33 support modules, original AST restored. This branch adds 4 hooks (`target-info-pot-*`) and no support modules (48/29 before the second merge).
- host check: exit 0 on the code at ee9151f, before the second merge.
- host build: skipped at the coordinator's request. The coordinator runs `gates.sh --host` (host check and build) and the scenarios on main after the merge.

Scenarios not run (no host build on this branch), so nothing new is validated:
- `tools/scoreboard_replace_scenario.py`: 3 relaunches (none, "board"→"B", "alpha"→"Zulu"). Only the title line may move, and rows must stay identical.
- `tools/target_info_extras_scenario.py`: the damage strip follows Sharpness V; another player's heal pot counts +1 and our own counts -1; the GUI preview shows the face. Its `PANEL` crop is an estimate from the GUI-scale-2 layout, so check it on the first run.
- Reruns for the changed code: `tools/scoreboard_scenario.py`, `tools/target_info_scenario.py` and `tools/hud_modes_scenario.py` (Clock).

Open in this scope:
- `client.localization`: not started.
- `client.timing`: no per-mode host distribution check.
- Windows Clock zone: blocked on a host time-zone or registry query.
- The StringMap editor's clicks and keys are unit-tested only.
- Dropped at the wrap-up and not started: the HUD font switch, HUD editor transparency, and the armor bar glow and rounding.

Ledger: `target/ledger-updates/hud-client-debt.json` in the main checkout.

## 2026-10-31: round 2–4 workers merged; ledger applied; status refreshed

All nine workers finished their current items at the wrap-up order and were merged into main one at a time:

| Worker | Branch | Merge |
|---|---|---|
| combat-a | t3/1e32141e | cdc0228 |
| inventory | t3/e781b9a4 | 2da410b |
| combat-b | t3/3acb15a0 | 578cbe0 |
| render | t3/4e786919 | 5bba6ad |
| inventory-utility-debt | t3/a66f4a9c | a410444 |
| movement-b | t3/5cf7669a | 54350ef |
| movement-a | t3/a1f24057 | 0828f06 |
| client-foundation | t3/7064aa90 | 60332f7 |
| hud-client-debt | t3/4dc0aab3 | d90e860 |

Their worktrees and branches are removed (about 46 GB freed).

Gates on merged main `d90e860` (`gates.sh --host`): fmt, Clippy `-D warnings` (all targets), workspace and host tests **895 passed / 0 failed**, payload-test, stage/audit with **64 hooks and 35 support modules** (horizon-mixins `0e9229d`), host check and host build.

Ledger: the worker files render, movement-b, inventory-utility-debt, movement-a, client-foundation and hud-client-debt (target/ledger-updates/) were dry-run, their evidence paths checked in docs/evidence, then written. Counts are now 206 validated, 42 integrated, 36 implemented-core, 138 not-started, 9 blocked, 28 not-applicable-reviewed and 13 excluded-approved (472 rows). Status changes that lower or reclassify a row:
- ESP Skeleton (mode and helper) → blocked: no player-model bone poses.
- MotionBlur blocked → not-started: it has hook targets (decisions.md).
- Throwpot Soup/Both → blocked: no per-stack consumable component.
- Freelook's six rows blocked → integrated on the Freecam camera hooks; its 1st-person mode and the legacy Freecam controller → not-applicable-reviewed.

Settings parity (`tools/settings_parity.py`, 99ca72a and 3ad3e2a):
- It skips settings the reference registers only on other versions (`U(value, ForgeVersion.MC_x.<cmp>())`, target 26.3).
- It reads a mode's default past its description and resolves submode fields to their labels. The AutoMace "default differs" was this artifact.
- Result: 55 entries, no default or range differences. The remaining "missing setting" entries are all on integrated or blocked rows: Blink "Spawn fake", KillAura "Show target" and its colours, Reach "Misplace"/"Disadvantage", SilentAura's Break blocks, render and colour settings, and its AI settings (excluded).
- A sweep of every open mode row found no other option whose owning setting is version-gated off.

AntiBot: the 16 `module.antibot.mode.*` colour rows are not-applicable-reviewed (target/ledger-updates/coordinator-antibot-colors.json). They are options of "Your team color", registered only below 1.21.11 (AntiBot.java:611); on 26.3 the check uses the entity cache's player-list colour (AntiBot.java:484, 604–612), which the port detects. Evidence: the reference-text review, the parity tool and module.antibot's evidence in docs/evidence/combat-a-targetfilter-lan-guest/.

Scenario rerun on merged main: the first batch died on `wgpu error: Out of Memory`. Other sessions' clients hold up to 6.4 GB of the 8 GB card. Before it died, render_sp passed 20/21; trajectories-bow-block failed because chat covered the arc. tools/render_scenario.py now hides chat (`chatVisibility 2`) while the bow is drawn. The batch was restarted with a runner that waits for 3 GB of free VRAM before each scenario; results follow in the next entry.

Not done: the idle-machine performance run (load stays near 25), the re-pin (candidate 5062f225 is stale; Horizon main is about 1,450 commits ahead), and the LongJump/AntiFall/Step decision (the user's).

Docs: docs/status.md rewritten for main `3ad3e2a`; README "What works today" lists the newly validated modules and names the integrated, blocked and unported ones separately.

## 2026-10-31: per-module frame cost on main (near-idle machine)

After a reboot cleared the other sessions' clients, `tools/perf_scenario.py` ran on main's build (`d90e860` sources, identical to `4c8d6e6`; bundle `134e21cb`) under `target/scenario.lock`, in a fresh isolated home (`perf-sfehneei`). Load average 5.95 at the start and 5.72 at the end on 12 cores (the round-5 workers resumed and began compiling during the run); 6.9 GB VRAM and 26 GB RAM free. Evidence: docs/evidence/perf-idle-main/.

Result **67/67**, every bench at the same frame cap (119 fps; vanilla's AFK limiter off):
- Plain CPU per frame 0.953 ms at the start and 0.861 ms at the end (noise 0.092 ms); no cost is left once everything is off.
- Each module alone adds under 1 ms: Coordinates 0.075, FPS −0.061, Keystrokes −0.015, Armor −0.132, Potions −0.027, ESP 0.025, Tracers 0.032, StorageESP 0.05, NameTags 0.06, ItemESP 0.35, Trajectories −0.046, Fullbright 0.49 (ms; negatives are within the noise).
- All twelve together add **0.296 ms** (CPU p99 2.17 ms). ItemESP's and Fullbright's single benches also had a higher frame p99 (9.46 ms against 8.44) that the all-on bench does not show, so those two figures likely include the workers' compile load.

Covered of plan §10 item 7: runtime enabled with all features off, representative overlays, many enabled modules, a 24-cow, 8-chest scene. Not yet covered: a host build without the mod (mod disabled), a dense entity scene and the worst-case queue/planner loads (InventoryManager sort of a full inventory, the Blink/FakeLag/BackTrack queues at their limits). Performance stays partially validated until those run.

## 2026-11-01: worst-case loads, BackTrack release-time fix, TargetInfo preview fix, GUI scenario triage

**Worst-case loads (plan §10 item 7).** `tools/perf_load_scenario.py` is new on main. It covers the items the 2026-10-31 run left open. A pinned host built without vape-rs (`tools/plain_build.sh`, `target/plain-cargo/fast`, used through `NativeSession(plain=True)`) is the baseline. Every part runs in fresh isolated homes under `target/scenario.lock`, at a 119 fps frame cap, and compares `horizon-ctl stats` over paced benches. Other sessions were compiling throughout (load 2–15 on 12 cores), so each check bounds a difference and does not try to measure it precisely. Evidence: docs/evidence/perf-load-main/.
- **Mod disabled, 16/16** (`perf-load-u1mekekq`, host-only runs `perf-plain-a-ux667e5e`/`perf-plain-b-n1t9qdkf`, load 2.1–7.3):
  - With every module off, vape-rs adds **+0.032 ms** of CPU per frame in the 24-cow scene and **−0.262 ms** in the 300-cow scene (between-run noise 0.441 and 0.986 ms).
  - ESP, Tracers and NameTags on 300 cows add **2.349 ms** (CPU p99 13.0 ms).
- **Planners, 9/9** (`perf-planners-3h51vl4l`, load 9.9–11.5):
  - InventoryManager, InvCleaner and AutoHotbar on a full 36-slot inventory add **0.026 ms** to the frame tick while working and 0.018 ms once arranged.
  - The CPU figure (2.451 ms against 1.669 ms) includes the open inventory screen.
  - The planners did their work: the best sword in slot 1, the rotten flesh dropped and the best armor worn.
- **Blink, 21/21** (`perf-blink-guest-31ulng3t` + `perf-blink-host-dwvvo9r4`, LAN, load 11.8 → 9.7):
  - Blink holds 10 s and 45 s of walking. The host saw the guest stand still through each hold and 0.254 blocks from its client position after the release.
  - The guest stays connected through the 45 s hold: keep-alives are answered on the network reader (net.rs), as the reference answers them on netty, so the queue is unbounded as in the reference without a timeout.
  - CPU added while holding: −0.088 ms (10 s) and −0.206 ms (45 s).
  - Sending the queue: a slow-frame tick of 1.296 ms (10 s) and 3.066 ms (45 s). The slow frames' phase sums were 9.41 and 22.04 ms, against 17.34 ms for a toggle that holds nothing. The max frame was 22.7 and 49.9 ms, against 24.4 ms for the control.
- **BackTrack, 14/14** (`perf-backtrack-guest-0widiye6`, LAN, 300 pushing cows beside the target, load 9.1–9.7, bundle `692a0f79`):
  - The inbound queue holds up to its 1024-packet limit (mixins/vape_rs/packets.rs). The reference's queue has no limit. Past the limit and on every turn back, the queue replays at once.
  - Holding the pen's traffic adds **−0.773 ms** of CPU per frame.
  - The slow frames' tick is **0.234 ms** while full-queue replays happen (0.141 plain, 0.398 sparse; max frame 11.2 ms), well inside one 60 Hz frame.
  - With the pen emptied, the host shows **500 ms** behind: a 2.74-block max lag against a 0.43 plain median.
  - The guest stays connected.

**BackTrack release-time drift (product bug, fixed).** The first runs measured a 5.6-block sparse lag (about 1.3 s, not 500 ms).
- **Cause:** `due = max(now + wait, last_due + 1)` added 1 ms per held packet. With hundreds of packets per second, the release times ran ahead of the clock.
- **Fix:** the reference rule (`queuePacket`, Backtrack.java:291-306) moves only a release time before the last one, to just after it. Packets of the same millisecond now share one release time.
- New test: `a_burst_in_one_millisecond_shares_its_release_time`. The hold order test now asserts non-decreasing due times.
- Re-validated on main: `tools/inbound_hold_scenario.py` **27/27** (`hold-host-m96ngxvf`/`hold-guest-uq7_k3kh`, docs/evidence/hold-main/).

**TargetInfo GUI preview (product bug, fixed).** In the reference, `TargetInfoPreviewComponent.isPreviewMode` is `!ClientSettings.inputEnabled`, which is false while the click GUI is open, so the live panel shows the local player there. The port showed nothing until a target was hit.
- `target_info_content` now treats an open GUI as preview.
- New test: `target_info_shows_the_local_player_while_the_gui_is_open`.
- Host scenarios on bundle `692a0f79`: `tools/target_info_extras_scenario.py` **10/10** (`hud-target-info-extras-ujy5n9b1`; was 9/10, failing only the GUI preview face) and `tools/target_info_scenario.py` **9/9** (`hud-target-info-ewln0teq`).
- client.target-info is now **validated** (docs/evidence/target-info-main/).

**Scenario triage on merged main.** After the round 2–4 merges, several GUI scenarios failed because the layout and screens had moved, not because of product bugs. A triage worker fixed the scenarios:
- `tools/gui_layout.py`: `hud_row`/`hud_dots` helpers for the HUD category rows.
- gui and hud_editor: use those helpers; gui's multi-bind click moves to (170,131).
- bindings: no mouse press behind screens; the right-click capture goes through `click-at … right`.
- macro: polls `status`.
- profile_switch: E opens the creative inventory.
- target_info_extras: a dispenser with a healing pot as "someone else's" pot, plus measured crop boxes.
- pearl: the slot check accepts a drop in the pearl count (5/5).

Rerun on bundle `692a0f79` (both fixes), fresh homes, all exit 0: bindings (`bindings-lnehy7xn`, `bindings-empty-gui-uhit2_z_`), macros (`macros-d38yy4eo`), profile switch (`profile-switch-0sz7vwpl`, `profile-autoload-off-ncgh3kaq`), GUI (`gui-coshsf4k`), text editor (`text-editor-2pgncr7u`) and HUD editor (`hud-editor-fnslin5_`, `binding-capture-nswdctar`); logs in docs/evidence/gui-triage-main/. Pearl passed 5/5 on the previous main bundle `134e21cb` (`pearl-on-bind-lan-*`); only its check changed.

ScaffoldBridge's TellyBridge stays at 14/16 on main ("Y increase" left the bridge at the runway level, and the player missed the catch floor). The trace (`scaffold-telly-trace-ny6fh0rq`) was handed to worker placement-r5, which owns Scaffold.

**Gates.** `gates.sh --host` with both fixes: fmt, Clippy `-D warnings`, **899 tests passed / 0 failed**, payload-test, stage/audit and host build.

Plan §10 item 7 is now covered on main: mod disabled, runtime with every feature off, overlays, a dense entity scene, many modules, and the worst-case queue/planner loads. The bounds are the 1024-packet inbound limit with replay, a full replay inside one 60 Hz frame, and the per-frame CPU limits the checks enforce. The figures were taken under load from other sessions, so a quiet-machine rerun would make them tighter, not different in kind.

## 2026-11-01: scope decision on unregistered reference modules; wrap-up

- **User decision.** Whether the reference's ModManager registers a module is not a scope criterion, and there is no reference GUI image to clone (the interface is a design rebuilt from the source). This closes the open question from 2026-10-31.
- **Ledger.** The 17 module classes the reference never registers now have rows (489 in total):
  - LongJump, AntiFall and Step: implemented-core (they exist; no scenario yet).
  - Strafe, Regen, PotionSaver, Knockback Test, Phase (with HypixelPhase), DiscardedBlink, Block-In's "Simulation" renderer, Benchmark, OutgoingPackets and the Render Test Module: not-started.
  - OmniSprint, CPSMod and SelfDestruct: not-applicable-reviewed, because their reference bodies are empty. SelfDestruct's unload is also removed injection infrastructure.
  - Anti-FML: not-applicable-reviewed, because Horizon sends no Forge handshake to cancel.
  - The other 20 classes of the earlier "37" are control-claim and macro support classes, tracked under their owners.
- **Wrap-up (user request).** The four round-6 workers were stopped minutes after they started, with nothing committed. Their briefs stay in target/worker-briefs/ (inventory-editor-r6, network-r6, invutil-r6, hud-gui-r6) for a later round. The round-5 workers (crystal-anchor, placement-r5, combat-targeting) were told to finish only their current item, run the gates, commit, write their ledger files and report. Their branches are merged one at a time as they report.
- Tests: docs and the local ledger only; no code changed since `ea3bc95` (gates 899/0, see the entry above).

## 2026-10-31: placement (worker round 5)

Worker placement-r5, branch `t3/dd5bd8a1` from main 4c8d6e6 (one commit, this entry). No new hooks or support modules.

Done:
- **Scaffold GodBridge and TellyBridge validated.** The round-2 failures (GodBridge 23/24 on the post-release hand-off, TellyBridge 14/16 falling after two in-air placements) came from three differences with the reference, all fixed in reference terms (docs/decisions.md, "placement (worker round 5)"), not by test tuning:
  - `mixins/vape_rs/world_actions.rs`: the bridge tick runs **after** the shared rotation tick. The reference bus dispatches LOWEST (`RotationManager.onTick`) before NORMAL, so the bridge reads the crosshair of the turned view. The old order used the previous tick's hit.
  - `src/modules/combat/rotation.rs`, `src/core/rotation_runtime.rs`: `updates_per_tick(sensitivity)` = `round(50 / ((s×0.6+0.2)³×8))` replaces the constant 50 (unit test added).
  - `mixins/vape_rs/adapters/input.rs`, `mixins/vape_rs/input_delays.rs`: a control-socket key release is taken from the key's Release event. The old `physical_keys` inference could leave S held after the socket released it.
  - Scenarios (tools/scaffold_bridge_scenario.py, now with `--only god|telly`), all in fresh isolated homes:
    - final build (exe 8ac08cad0c0a): GodBridge `scaffold-god-nnz8c_i0` **24/24**, TellyBridge `scaffold-telly-0gqn5fbq` **16/16**;
    - the build just before the FastPlace gate change (exe ec8b1e2de92a, same bridge code): `scaffold-god-n2gi4uww` 24/24, `scaffold-telly-dmw768co` 16/16, `scaffold-telly-nbb98qbg` 16/16.
  - Evidence: docs/evidence/placement-r5-scaffold-bridge/ (results, build identities, screenshots, logs).
- **FastPlace Held Item validated** (All / Blocks / Projectiles, setting `world.fast-place.held-item`).
  - `src/modules/world/fast_place.rs`: the Projectiles class is the reference's `ItemStackScoreUtil.Z` (snowball, egg, blue/brown egg, ender pearl, eye of ender, fire charge), with a unit test.
  - `mixins/vape_rs/fast_place.rs` drops its focus and open-screen gates; `FastPlace.onTick` checks only the player and the right-click use claim.
  - New tools/fast_place_scenario.py: off, All, then relaunched with Blocks and Projectiles. Each probe is a 20-tick held use (snowball, experience bottle, stone in the main hand with bottles in the off hand) plus a tick-exact wall placement burst.
  - `fast-place-bsgu6qt8` **26/26** on the final build. Off: 5 uses and a wall span of 8 ticks. A matching item: 16–20 uses and a span of 2 ticks. A non-matching item keeps 5 uses and 8 ticks.
  - The earlier run `fast-place-tdn0viq2` (25/26) failed only because a poll skipped ticks. The probe now repeats such a poll instead of timing it.
  - Evidence: docs/evidence/placement-r5-fast-place/.

Gates on this tree (target/r5-gates.sh; the coordinator re-runs `gates.sh --host` after the merge):
- `cargo fmt --all --check`: ok.
- Clippy `--workspace --all-targets -D warnings`: ok.
- `cargo test --workspace --locked --offline`: 447 + 1 + 4 + 0 passed, 0 failed.
- payload-test: 447 + 0 passed.
- stage and audit: 64 hooks and 35 support modules, original AST restored.
- host check: ok.
- host build (`fast`): ok, 149 warning lines.
- The only later change is tools/fast_place_scenario.py: the rewrite had dropped its `probes` helper, which is now restored.

Ledger: target/ledger-updates/placement-r5.json.
- **validated:** module.scaffold, its GodBridge/TellyBridge/mode/4/5/6 rows, module.blatantscaffoldmode, module.tellybridgescaffoldmode and module.scaffoldpointrotationcontroller (this scenario exercises all of them), module.fastplace.mode.all/blocks/projectiles, and module.fastplace (re-evidenced).
- **blocked:** module.clutch, module.mlg, module.mlgplacementcontroller and module.autoladder. They need a side-effect-free physics step on a copy of the local player (`BlockPathPlanner.simulateTick`). Horizon's `PlayerMotion` is not `Clone`, and `MotionWorld` mutates the live `World` (docs/decisions.md).

Unfinished (wound down at the coordinator's request):
- **Block-In** (module.blockin, Lowest cost / Hardest and its helpers): not started. It does not use the planner simulation, so it is not blocked on it; it needs the placement-path search, the movement task and the rotation claim.
- **BedBreaker** (Normal / Hypixel, module.bedtargetrenderstate): not started in code. A design was drafted from the reference, covering the bed scan, reticle selection, the indicator geometry, the mouse-over claim through a `Game::pick` HEAD hook and the entity-pick suppression. Hypixel also needs the cover selector, the server rotation and the movement fix.
- Clutch, MLG and AutoLadder helper rows are left as they were; only the module rows above are marked blocked.
- **Open check:** docs/hooks.md's BlockHit Lag note treats LOWEST as "after NORMAL", which conflicts with the reference bus order recorded here.

## 2026-11-01: wind-down merge of the round 5/6 worker branches

The round 5 workers (combat-targeting, placement, crystal-anchor) stopped on an
API authentication error (403); the round 6 workers were cancelled at the
wind-down. Each worktree's uncommitted state was committed as a WIP commit on
its branch and merged into main:

- `t3/f390c2b1` combat-targeting r5: AimAssist Adaptive mode, the Auras Show
  target / SilentAura Kiss / Break-blocks host feed, plus uncommitted
  targeting and scenario-tool edits. Merged.
- `t3/dd5bd8a1` placement r5: FastPlace, rotation and input-delay edits and a
  new fast_place scenario tool. Merged; the conflicts were append-only in
  decisions.md and progress.md, and both sides were kept.
- `t3/c60a48d4` invutil r6: AutoArmor/AutoHeal inventory transaction edits.
  Merged.
- `t3/9b567e4d` hud-gui r6: Motion Blur. Merged and then reverted: its
  `motion-blur-present` injection (`Renderer::draw_frame`,
  `self.hud.draw_range`) fails `horizon-mixins plan` against the pin, so stage
  failed. The work stays on that branch.
- crystal-anchor r5 left no edits.

Gates (`target/agent-tools/gates.sh --host`, after `rm -rf target/bundle` to
drop a stale Motion Blur adapter): pass. That covers fmt, clippy -D warnings,
469 unit tests, settings_dump, xtask tests, payload-test, stage and the host
build.

No host scenarios were run for the merged worker edits, so none of their
ledger rows changed. The new scenario tools (aura_lan, targeting_modes,
fast_place, invutil_r6) are unrun. Their claims need a scenario pass in a later
round before any row moves to validated.

## 2026-11-25: runtime initialization on the current nightly SDK

Refactored the per-thread client handle into `src/core/thread_client.rs` and
exposed it as `core::client()`. The pinned-era `client_owner` mixin keeps its
`Game` accessor but now delegates to that shared handle. This also works with
the current SDK, whose patch mirror refuses inherent impls on Horizon's
external `Game` type.

Using the user-provided official `f1bb66f353cf67f2aa4665293fc75c8d91186fc7`
source and signed SDK, `cargo xtask pack` generated the complete runtime
payload. Horizon launcher `0.2.108` built and installed that payload plus a
client-tick hook as `native-f1bb66f-401234c31414` in the isolated launcher
home at `target/scenarios/sdk-validation-current/launcher`. The real client
smoke then ran from a fresh home with a local generated world: **1,585 frames,
117 chunks, 2,221 meshed sections, a player, no error**. Its log confirms
`[vape-rs] client runtime ready` and both profile/world session transitions.
Smoke evidence is under ignored `target/scenarios/sdk-nightly-vape-final/`;
Minecraft resources were read-only from the installed nightly and no account,
world or credentials were used.

This proves the full Rust runtime payload can be compiled into a current-nightly
native mod and its first client-tick integration executes in a rendered game.
The current-SDK client-tick adapter is now tracked at
`mixins/vape_rs/adapters/current_tick.rs`. `tools/native_sdk_project.py`
generates the disposable launcher project from the signed SDK's `sdk.json`
after `cargo run --offline -p xtask -- pack`; no hand-edited probe manifest is
needed. The generator also includes current-nightly adapters for the launcher
control socket, F8/F9/F10 activation and HUD drawing. Rebuilt from the
generated project as `native-f1bb66f-90227b67433c`.

An interactive run in the separate fresh home
`target/scenarios/sdk-nightly-hud-control/` loaded a generated single-player
world, then used `horizon-ctl` to press F8, F9 and F10. Inspected captures show
coordinates at F8, live FPS at F9, and both hidden after F10 panic. The log
confirms the runtime initialized and entered the profile/world sessions, then
recorded `panic`, `Coords disabled` and `FPS disabled`. The world loaded 117
chunks; game and screenshots stayed under ignored `target/`. The earlier
1,582-frame smoke remains under
`target/scenarios/sdk-nightly-vape-repro/`.

This does not port the existing gameplay hooks, HUD/UI or feature set to this
SDK. This HUD uses fixed positions and Horizon's bitmap font, without the full
layout, styling, configuration or other module panels. Keep all feature rows
and overall completion status unchanged.

## 2026-11-25: use the public text batch API on the current SDK

The nightly SDK keeps `ui_theme::Ui::{measure,text_line}` crate-private, so the
old support module could not add methods to `Ui` or call those internals from
the mod crate. Replaced those calls with a mod-owned adapter that measures and
draws scaled glyph cells through the public `HudAtlas::glyph_cell` and
`HudBatch::rect_uv` APIs. GUI editor and HUD text now compile through the
current SDK's public surface without an inherent implementation on an
external type.

Validation: rebuilt the full current-nightly candidate using the signed
`f1bb66f353cf67f2aa4665293fc75c8d91186fc7` SDK and launcher `0.2.108` in the
isolated home `target/scenarios/sdk-full-candidate/`. Rust compilation moved
past all former text adapter errors; the remaining unrelated API drift is
still **117 compiler errors**, so this is not a successful mod/game build.
No feature-ledger rows changed and no game scenario was possible from this
candidate.

## 2026-11-25: complete native bundle builds against the signed current SDK

Adapted the full gameplay mixin set to the user's signed Horizon SDK at
`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`. The current SDK splits movement
and clock types into a library crate, so the mod cannot add inherent methods
to them. `mixins/vape_rs/current_support.rs` carries those per-thread marks
through local extension traits in the game crate. Updated current equipment,
attribute, LAN guest, projectile, fog and UI call sites to the SDK's current
interfaces. The current native planner cannot patch the library-crate
`FixedStep::advance` method or find that call inside the frame closure. The
full manifest instead modifies the `steps` parameter at the game's
`client_tick_steps` entry and carries fractional ticks between frames, keeping
its movement on the current game crate.

Added `--full` to `tools/native_sdk_project.py` and checked in
`tools/current_native_full_manifest.toml` so the candidate uses the complete
hook list and current support module, rather than a hand-edited ignored
project. Regenerated it from the signed SDK metadata and built through the
user's Horizon launcher `0.2.108`. The launcher reported
`Your mods are built` and produced/selected
`native-f1bb66f-f1ab7d97848c`; the patched-functions compiler finished with
zero errors. After adding the current-SDK Timer hook, build
`native-f1bb66f-a7a314f09990` compiled with zero errors. The follow-up build
`native-f1bb66f-8ab35b5b501f` compiled the fractional-carry reset when Timer
returns to `1.0`.

After that build, launched its installed `horizon-client` with its adjacent
`horizon-ctl` in a new isolated scenario at
`target/scenarios/sdk-final-game-pgwdt7jg/`, using the already-prepared 26.3
resources read-only from the earlier Timer scenario. Horizon loaded one native
mod, generated `native-mods/vape-rs/current.json` and local profiles, opened
`VapeFinalBuildSmoke`, reached the playing screen with 30 client ticks and 44
chunks loaded, answered `status` and `state`, captured an 800x600 screenshot,
and exited cleanly through `horizon-ctl quit`. This confirms the final cleanup
build itself can run a local game.

Ran that built version with `horizon-ctl` in a fresh isolated scenario at
`target/scenarios/sdk-full-horizon-ctl-final-tq_7jz2j/` (fresh game, launcher,
XDG-data and XDG-config homes, and a new local world; no account, player data,
or Mojang files). Horizon opened the control socket, loaded a local world,
reached 38 client ticks with 49 chunks loaded, returned live `status` and
`state`, captured an 800x600 screenshot, and shut down cleanly. The installed
version metadata identifies the loaded `vape_rs` native mod, and the run
created its local runtime configuration and profile files. This validates the
full candidate's build and startup integration. Then ran Timer host scenarios
on build `native-f1bb66f-a7a314f09990` in separate fresh isolated homes:
with Timer disabled, `horizon-ctl wait 40` took **2.001 s**; with Timer enabled
at speed `2.0`, the same 40 game ticks took **0.991 s**. The enabled run used
`target/scenarios/sdk-timer-horizon-ctl-lt3qtumb/`; the disabled control used
`target/scenarios/sdk-timer-control-1popvnko/`. Both sessions loaded a world
and quit cleanly. Repeated the same comparison on final build
`native-f1bb66f-8ab35b5b501f`: Timer disabled took **1.998 s** and enabled at
speed `2.0` took **0.999 s**, in fresh isolated scenarios
`target/scenarios/sdk-timer-final-off-l5e3oqvb/` and
`target/scenarios/sdk-timer-final-on-ir2ajoid/`. Each run advanced exactly 40
client ticks, loaded the mod, and quit cleanly. The measured rate doubled as
configured. This validates Timer's current-SDK tick scaling, including the
final fractional-carry reset build; other gameplay features still need their
own host scenarios. No feature-ledger row changed.

## 2026-11-25: NoFall packet claim on the current SDK

The full candidate had no NoFall motion hook, so the module could not change
the on-ground flag of the player's position packet. Added two current-SDK
mixins to `tools/current_native_full_manifest.toml`: a `HEAD` on
`horizon_client::game::remote::Game<'_>::remote_send_state` that computes the
claim through `vape_movement::pre_motion`, and a `MODIFY_ARG` on the
`self.send_body` call inside `Game<'_>::send` (argument 0) that rewrites only
this packet's on-ground bit from the shared thread-local. The position sender
lives in the library crate on this SDK, so the claim is applied at the game
crate's send boundary; the earlier attempt to modify the
`PositionSender::update` parameter was refused by the tool (non-scalar `LOAD`),
and `remote_send_state_body` is not copyable because its body uses an
ambiguous `matches!` macro.

Built through the signed Nov 22 SDK and launcher `0.2.108`; the launcher
reported `Your mods are built` and selected
`native-f1bb66f-de8e93a51eb8`. Validated NoFall Normal in a fresh isolated
LAN host/guest scenario at
`target/scenarios/sdk-nofall-lan-vzg8196e/`: the host opened a survival world
to LAN, the guest fell 13 blocks onto a stone platform, and with NoFall off
its health went **20.0 -> 12.5**; with NoFall on at the same height its health
stayed **20.0**. Both guests landed at `y=101` with `on_ground=true` and quit
cleanly. The earlier integrated-world NoFall run could not exercise this
path: `Game::send` only forwards packets when `remote` is set, so a
single-player server never sees a spoofed position packet. Repeated the same
LAN fall with AntiCheat mode in `target/scenarios/sdk-nofall-ac-z02y28lq/`:
the control again lost **7.5** health (20.0 -> 12.5), while AntiCheat at the
same height kept **20.0**; both landed at `y=101` and quit cleanly. This
validates both NoFall modes on the remote path; the other gameplay features
still need their own host scenarios.

Rebuilt after tightening the send helper: the ground claim is now taken only
inside the `MovePlayerPos`, `MovePlayerPosRot` and `MovePlayerRot` arms, so a
`PlayerInput` or `PlayerCommand` packet sent earlier in the same tick cannot
consume it. The same helper now rewrites the yaw/pitch of the two rotation
packets from `vape_combat_remote::rotation`, restoring the old
`send-state-rotation` claim at the send boundary. Build
`native-f1bb66f-dfa18fbf482a` reported `Your mods are built`. Re-ran the LAN
fall with the guest holding W so a `PlayerInput` packet precedes the position
packet, on a 41x41 stone platform at
`target/scenarios/sdk-nofall-input-wzm8tn4f/`: without NoFall the guest lost
**7.0** health (20.0 -> 13.0); with NoFall Normal it stayed **20.0**. Both
landed at `y=101` with `on_ground=true`, `z` about 16.6, and quit cleanly.
The managed-rotation rewrite compiles in the same helper but still needs a
combat scenario to prove the server sees the aimed rotation.

## 2026-11-25: NoSlowdown restored on the current SDK

`NoSlowdown` lost its `HEAD` on the library-crate motion tick when the SDK
split `MotionWorld` out of the game crate. The host still sets the item-use
slowdown on the local player in `Game::sync_player_body`, and the local tick
calls that before the motion tick, so the hook moved to an `AFTER_CALL` on
`self.sync_player_body` inside
`horizon_client::game::remote::tick::Game::tick_local_player_body`. The
helper clears `player.item_use_speed` (and `item_use_slows_sprint` when
Sprint is on) only for the client game, not the integrated server's.

Built through the signed Nov 22 SDK and launcher `0.2.108`; the launcher
reported `Your mods are built` and selected `native-f1bb66f-7ce3df945d13`.
Validated in a fresh integrated world at
`target/scenarios/sdk-noslow-h1adwx62/`: with the bow drawn, 20 forward ticks
covered **0.81 blocks** with NoSlowdown off and **4.06 blocks** with it on.
Both sessions were in survival on the same stone platform and quit cleanly.
NoSlowdown's client-side slowdown is exercised on the integrated server; the
module's `Sprint` interaction still needs a LAN scenario.

## 2026-11-25: AutoHeal motion hooks on the current SDK

The full manifest kept only `auto-heal-post-motion`, and as a `HEAD` on
`remote_send_state`; that ran before the packet and took the pre-motion look
too early. Restored `auto-heal-pre-motion` as a `HEAD` on the same function
and moved the post-motion work to an `AFTER_CALL` on
`self.remote_send_state_body` (a `RETURN` hook on `remote_send_state` fails
with a double mutable borrow of `self`). Built through the signed Nov 22 SDK
and launcher `0.2.108`: `native-f1bb66f-c3791074135e`. Validated AutoHeal's
Replace potion path in a fresh LAN host/guest scenario at
`target/scenarios/sdk-autoheal-lan-5nttlasn/`: the guest was damaged from
20.0 to 10.0, a healing splash potion in the main inventory was swapped and
thrown with the motion packet looking down, and the guest's health came back
to **14.0** while its camera pitch stayed **90.0** and the potion count went
to zero. Natural regeneration was off, so the 4.0 HP is the potion. The
integrated single-player path is not covered: both hooks sit on
`remote_send_state`, which only runs when `remote` is set.

## 2026-11-25: Parkour scenario blocked by the control-socket input path

Tried the `smoke_scenario.py` Parkour walk on build
`native-f1bb66f-c3791074135e` with `horizon-ctl key w down` over a stone
runway at `target/scenarios/sdk-parkour-r5bgd2o3/`. The player walked off the
runway and fell in both the Parkour-off and Parkour-on runs (peak `y=100.0`,
end `y=99.0`), so the module never tapped jump. Instrumented the decision in
build `native-f1bb66f-d7fc926df308`: the `vape-rs parkour` log never ran,
because `playing(game)` requires `game.focused` and the control-socket /
offscreen launch never focuses the window. Parkour and the other
input-delay modules gated by `playing` therefore cannot be exercised through
this harness. Flipping `edge_ahead`'s near check to `!near && far` also did
not change the result and was reverted. Tried focusing a visible launch with
`xdotool windowactivate` on `DISPLAY=:0`; no visible window was found
(`xdotool search --onlyvisible` returned nothing), so the focus gate cannot be
satisfied from this session. The visible focused-window `NativeSession` path
is required for these modules; no module code changed.

## 2026-11-26: locally thrown heal potions and debug cleanup

`launch_thrown` no longer exists on the signed Nov 22 SDK, so the local
thrown-potion count moved into the existing `use_potion_item` hook:
`target_info_pot_use` now calls `target_heal_joined` for a splash or
lingering potion and `target_heal_used` for a drink. This restores the
`target-info-pot-launch` behavior without a separate target. Built with the
signed SDK and launcher `0.2.108` (`native-f1bb66f-0b8365d4fc48`); the
scenario is deferred with the rest of the module tests, per the user.
Also removed the temporary `vape-rs parkour gate` logging from
`vape_input_delays` (commit `ed73b3d`); no debug logging remains.

## 2026-11-26: AntiFireball host path

The module logic and its unit tests existed, but the native combat worker never
called it. Added the host adapter in `vape_combat`: it builds the module's
`Me`, `Body` and `Fireball` values from the local player, the entity snapshot
and `game.creatures.projectiles` (large fireballs), finds the redirectable
projectile under the view ray, and calls `Runtime::anti_fireball_tick` with a
block clip. The returned view and managed rotation are applied to the game and
the send boundary, and its click presses/releases `game.left`. The movement
input writer now applies `anti_fireball_held_up` for Stop movement, and
`movement_input_locked` includes `anti_fireball_locked`.

The crosshair ray now also stops at a nearer living body (`mob_hit_within`),
so a fireball behind a mob is not reported under the crosshair. A player
fireball owner is valid only when `Runtime::target_people` says the owner is
neither a friend nor a teammate, matching `isValidArrowOwner`. The crosshair
ray uses Reach's extended pick range (`Runtime::pick_range`), falling back to
the host entity reach. Built through
the signed Nov 22 SDK and launcher `0.2.108`: `native-f1bb66f-cad62a9c97a8`,
then `native-f1bb66f-c79ee8b7a9cd` with the occlusion fix. This is
compile/integration evidence; the host scenario is deferred with the rest of
the module tests, as requested.

## 2026-11-26: BedBreaker core types and cover selector

Ported the reference's head-half `BedTargetPosition`, `BedTargetRenderState`
(visibility animation, break phase, cover target, obstruction point),
`BedBreakPhase`, `BedCoverTarget` and `BedCoverTargetSelector` into
`src/modules/world/bed_breaker.rs`. The selector takes the reference's
`WorldView` queries (bed block and facing, replaceable cover positions, the
player-relative destroy progress per hotbar slot, the hotbar stacks) and
returns the cover with the best progress, or `None` when the bed is exposed.
The module's Normal/Hypixel mode definition is included. The runtime state
lives in `src/core/bed_breaker_runtime.rs`: it keeps the target list across
ticks, animates visibility, selects the last target inside the reticle,
resolves/finishes the Hypixel cover and exposes the block, tool slot and
server-rotation target. Losing the reticle target clears `last_progress` and
`server_rotation`, and Normal mode resets every cover phase so a mode switch
cannot keep spoofing the old cover. `cargo check --offline` passes. The host scan, the
reticle projection, the `Game::pick` mouse-over claim, the break
rotation/movement fix and the indicator renderer are the next batch; the
module is not registered yet.

## 2026-11-26: scenario harness for the signed current SDK

`tools/native_session.py` now accepts `VAPE_RS_SDK_VERSION=<version>`. It
runs the launcher-installed `horizon-client`/`horizon-ctl` from
`target/scenarios/sdk-validation-current/launcher/versions/<version>`, uses
the version's `native-mods.json` as the build identity and takes the prepared
26.3 resource directory the scenario already accepts. The old xtask and
`VAPE_RS_BUILD=launcher` paths are unchanged. This is the fast path to re-run
the existing scenario tools against the signed SDK instead of rebuilding or
re-deriving the old-pin evidence; no module code changed.

## 2026-11-26: the current SDK candidate now dispatches its modules

The full manifest still bound `client-tick` to `adapters/current_tick.rs`, a
HUD-smoke helper that only observes the runtime; none of the gameplay
dispatchers (`vape_input_delays::movement`, `vape_world_actions::tick`,
`vape_combat::movement_tick`, the inventory/aura/pearl/freecam ticks) ran.
Switched the row to the full `adapters/tick.rs`; it compiles against the
signed SDK and selects build `native-f1bb66f-eb38e767897e`. This is why the
first smoke run failed Sprint/Parkour: they were never ticked.

Smoke on that build (`VAPE_RS_SDK_VERSION`, visible window, 26/27 checks):
**24/27**. Sprint (including the controller-held case), Parkour, the
inventory/AutoArmor/AutoTotem paths, death/respawn and the log checks pass.
The three failures are all after the pause menu: Sprint does not re-press on
resume, F10 Panic does not disable, and the synthetic sprint stays held.
These need a focused-window/menu-path check, not the old offscreen harness.
`tools/native_session.py` now has `VAPE_RS_VISIBLE=1` (real window plus a Sway
focus) for the input-gated scenarios; the offscreen path is unchanged.

## 2026-11-26: scenario batch 1 (smoke and movement)

Smoke on `native-f1bb66f-eb38e767897e` with the full dispatcher and a visible
window: **24/27**. Sprint (including the controller-held case), Parkour
(`peak 101.25` from a `100.0` start), AutoArmor, AutoTotem, death/respawn and
the log checks pass. The three failures are after the pause menu: Sprint does
not re-press on resume, F10 Panic does not disable, and the synthetic sprint
stays held. That is the focused-window/menu path, not the old offscreen one.

Movement scenario on the same build (`target/scenarios/movement-40r6krla/`):
- **Timer:** all three checks pass (off 61 ticks, 2.0 -> 122, restored).
- **Fly:** rise, hover and gravity pass; forward input moves 2.73 blocks
  instead of the expected 7-12 (the missing `fly-move` replacement).
- **NoFall Normal:** the 13-block drop hurts 10.0 without it and deals no
  damage with it.
- **Speed Bhop:** 40 forward ticks cover 7.05 blocks versus 8.29 walking
  (the move replacement is missing).
- **LongJump:** the first jump covers 2.21 blocks versus a 3.63 sprint jump
  (same missing replacement); Toggle still turns off on landing.
- **Step:** the bind toggles pass, then the first `wait` after enabling Step
  reports `game ticks are not advancing (paused?)`; the run stops before the
  Step checks. This needs the focused-window path (or a real Step bug).

## 2026-11-26: real window focus for the scenario harness

`VAPE_RS_XVFB=:N` runs the game on a headless Xvfb display with
`WAYLAND_DISPLAY` removed; after `wait-ready`, `xdotool search --name Horizon
windowfocus` gives the window the X input focus, which winit reports as
`game.focused`. This is the real-focus fix, not a test override, and it
covers every helper that reads `game.focused` (`input`, `mouse_bind`,
`frame`, `input_delays`, `inventory`, `combat`).

Smoke on `native-f1bb66f-eb38e767897e` under Xvfb: **24/27**, with Sprint
(including controller-held), Parkour, AutoArmor, AutoTotem, death/respawn and
the log checks passing. The three remaining failures are all after the pause
menu: Sprint does not re-press on resume, F10 Panic does not disable, and the
synthetic sprint stays held. Those are menu-path bugs, not focus; the next
step is the Sprint latch/`release_input` path and the panic key after a
resume.

## 2026-11-26: Sprint resume and Panic on the current SDK

The pause menu drops `game.focused`; the input gate and the Sprint latch both
read it, so Sprint never re-pressed on resume and F10 was rejected. The
scenario harness now re-focuses after `pause`/`resume` (`xdotool windowfocus`
under `VAPE_RS_XVFB`, the real `pad focus true` winit event otherwise).

F10 then toggled twice: the full manifest had `client-input` (debug_key) plus
`game-key-capture`/`agent-key-capture` (the current-SDK `mapped_key` and
`control_key_down` hooks). A control-socket tap ran two of them, so the first
panic disabled the modules and the second immediately restored them; the
smoke saw them enabled. Removed the two current-SDK key captures from the
full manifest; `client-input` is the one F8/F9/F10 handler. The HUD project
keeps them.

`Runtime::toggle` toggles a module the current-SDK adapter already resolved
from its key; `key`/`key_named` need the key to match the module's binds.
`current_keys.rs` uses it for the HUD project's F8/F9/F10.

Smoke on `native-f1bb66f-76d3241d8036` under Xvfb: **27/27** (terrain, Sprint
bind/held/controller/release/pause/resume, Parkour, AutoArmor, AutoTotem,
Panic disable/restore, death/respawn, log). Scenario roots are ignored under
`target/scenarios/smoke-*`.

## 2026-11-26: movement batch on the rebuilt SDK

`movement_scenario.py` on `native-f1bb66f-76d3241d8036` under Xvfb:
**46/52**. Timer (all), NoFall Normal and AntiCheat (10.0 off, 1.0 on),
Step, Anti-AFK, the world/session checks and the input paths pass. Fly
rise/hover/gravity pass; Fly forward, Speed Bhop, Speed AntiCheat B and
LongJump fail because the `fly-move` replacement is not available.
AntiFall's bind check and lagback fail. The harness's `reset` now respawns
before releasing and teleporting after a fall test; the first run stopped on
the death screen at `mouse right up`.

## 2026-11-26: scenario batch 2 (combat, inventory, render, HUD)

Combat on `native-f1bb66f-76d3241d8036` under Xvfb: **39/39**. AutoClicker,
RightClicker/FastPlace, Reach, HitBoxes, NoItemRelease, Regen and
PotionSaver pass their host checks (CPS and the server attack log, pick
range, eaten food, health/effect clock).

Inventory on the same build: the record (`tools/inventory_scenario.py`,
`inv-rec-*`) passes (refill interrupted at 1 soup and complete at 6 stone +
3 soups and 2 main soups; chest steal 1 after interrupt, 6 after reopen;
AutoTotem offhand totem with 1 main). The planner cases (`inv-plan-*`:
InvCleaner, InventoryManager, AutoHotbar, ArmorSwitch, including interrupted
and cursor-held recovery) and the ChestSteal/AutoTotem parity
(`inv-parity-*`) pass their assertions.

Render single player (`render_scenario.py --part sp`, `render-sp-*`):
**18/21**. Search's highlight, the bow trajectory against a block and the
Hit-Only indicator fail their screenshot checks; storage/spawner/name-tag/
item/block/bed/projectile/explosion/indicator/trajectory (mob/snowball/
crossbow) pass. Render LAN (`--part lan`, `render-host-*`/`render-guest-*`):
**12/14**; ESP 2D/3D, name tags, murder-finder outlines, health, arrows,
prop hunt, storage and outline pass, and so does the Enemy-Only tracer;
tracers and the MurderFinder callout fail.

HUD: `hud_modes` **5/5** (Keystrokes and Clock styles), `hud_readouts`
**7/7** (Health and Reach), `hud_detail --part layouts` **8/8** (Armor,
Potion, Coords, FPS and Compass at GUI scales 1 and 2, settings and
hide/restore). The HUD detail GUI-editor half is stale: its fixed click
coordinates no longer match the current layout, and the control socket has
no `rshift`; the scenario now seeds the GUI bind to LeftShift and uses
`shift`.

## 2026-11-26: BedBreaker registration

Registered `world.bed-breaker` in the module table, added its
`bed_breaker_runtime::BedBreaker` field with the disable reset, and its
Normal/Hypixel mode definition. `cargo check --offline` passes. The host
scan, reticle projection, `Game::pick` claim, break rotation/movement and
indicator renderer are the next batch.

## 2026-11-26: BedBreaker host scan

The host scans beds every 50 ticks (the reference's scheduled action): a
100-block x/z radius, ±20 y, one half of each adjacent pair. The runtime
keeps the target list across ticks (`BedBreaker::set_beds`), and the
module's disable reset clears it. `cargo check --offline` and the native
build (`native-f1bb66f-c173b776fbb0`) pass. The reticle selection, the
`Game::pick` claim, the break rotation/movement fix and the indicator
renderer remain.

## 2026-11-26: BedBreaker reticle selection

The overlay frame projects each scanned bed centre through the HUD
`Projection` and marks the 20x20 reticle box; the client tick runs
`BedBreaker::tick` with a host `WorldView` (block names, the bed facing from
the neighbouring half, `replaceable`, hotbar names, and the bare-hand
destroy progress for the Hypixel cover). `cargo check --offline` and the
native build (`native-f1bb66f-b511bed93f59`) pass. The `Game::pick` claim,
the break rotation/movement fix and the indicator renderer remain; the
Hypixel cover's per-slot tool speed comes with the pick/break batch.

## 2026-11-26: BedBreaker mouse-over claim

When the selected bed/cover is within 4.5 blocks of the eye, the block
crosshair returns that block (top face), and the entity pick is suppressed
for the target. `cargo check --offline` and the native build
(`native-f1bb66f-8bfb7219b4ae`) pass. The break rotation/movement fix and
the indicator renderer remain.

## 2026-11-26: BedBreaker indicator

The overlay draws a per-target box at the projected bed centre, scaled by
the block size and the visibility animation; the chosen target is yellow,
and an active Hypixel cover shows its tool icon. `cargo check --offline`
and the native build (`native-f1bb66f-cf4d9c23e0cc`) pass. The Hypixel
break rotation/movement fix remains.

## 2026-11-26: BedBreaker server rotation

`managed_view` in `pre_motion` now writes the silent rotation into the
outgoing yaw/pitch, and the host drives `Claimant::BedBreaker`'s silent
rotation at the Hypixel cover centre when the module's `server_rotation` is
set (released otherwise). `cargo check --offline` and the native build
(`native-f1bb66f-5200d043cad6`) pass. The movement-key remap remains.

## 2026-11-26: CrystalAura real selection

The selection now needs an alive mob within the configured range and only
accepts a crystal-base block whose unblocked self-damage (conservative)
passes the anti-suicide/max-self-damage checks. Settings read from the
runtime. Native build (`native-f1bb66f-26f9e211afb4`) passes; place/attack
remain gated on the rotation and the reference's delay timers.

## 2026-11-26: CrystalAura action gate

The documented place/attack path is now disabled off the placeholder
selection: firing `remote_use` every tick at the crosshair would spam
right-clicks rather than place at the selected base. It returns once the
real selector (world `is_crystal_base`, range, self-damage, the rotation and
the reference's delay timers) lands.

## 2026-11-26: CrystalAura action path

The selection tick now acts: `BreakingCrystal` attacks the tracked crystal
through the host's `vape_combat_remote::attack` (packet + swing + WTap), and
`PlacingCrystal` presses the crosshair use through `remote_use`. The
rotation and the real world/damage selection remain. Native build
(`native-f1bb66f-6d5d7ea1b7f4`) passes.

## 2026-11-26: CrystalAura selection tick

The client tick HEAD now runs `crystal_aura_tick`: it scans the two-pass
offsets, builds each candidate's crystal box, ranks by the damage
efficiency and parks the best block in the registered target ledger. The
tick is gated on the module, so disabling it leaves the ledger idle. The
selection is a placeholder: it ranks by a constant efficiency and does not
yet test the world's crystal base, so it parks the first offset until the
world/damage inputs land. The actual place/break/attack loop and the
rotation remain. Native build (`native-f1bb66f-6fcf8667284a`) passes.

## 2026-11-26: CrystalAura registration

`combat.crystal-aura` joins the registry (Combat, non-panel) with its
Mode/range/self-damage/anti-suicide settings; the runtime holds the target
ledger and resets it on disable. cargo check and 15 tests pass.

## 2026-11-26: CrystalAura search order

The two-pass scan order (toward the target first, then every offset, the
centre skipped) ports with one more test (15 total).

## 2026-11-26: CrystalAura crystal box

The 1x2x1 crystal box and its AABB intersection port with one more test
(14 total).

## 2026-11-26: CrystalAura damage efficiency

The reference's `computeDamageEfficiency` (raw over the diameter's maximum)
ports with one more test (13 total).

## 2026-11-26: CrystalAura target memory

The 1.2 s target memory ports (`remember`/`get` within the window) with one
more test (12 total).

## 2026-11-26: CrystalAura target ordering

The target-mode comparators (yaw/distance/armor/health) port as a sortable
score with one more test (11 total).

## 2026-11-26: CrystalAura target predicates

`isAlive`/`isInRange`/`statusPriority` port (10 tests). The bed remap's
parked rotation is cleared on release, so a finished cover phase stops the
movement remap instead of replaying stale axes. `cargo check --offline`, the
10 crystal_aura tests and the native build (`native-f1bb66f-1fed41aae8e0`)
pass.

## 2026-11-26: BedBreaker remap base and CrystalAura target

The movement remap now uses the view the silent rotation started from (the
reference's `savedMovementFixYaw`) rather than `game.yaw`, which `pre_motion`
already moved; the duplicate angle helper is gone. The CrystalAura target
state ledger (state/action/candidate/prediction, the explosion bounds) ports
with two more tests (8 total). cargo check and the native build
(`native-f1bb66f-a10c59b10ad4`) pass.

## 2026-11-26: CrystalAura decision types

The action/state enums, the action candidate, the attack prediction and the
explosion-bounds search helpers port with two more unit tests (6 total).
The placement/target submodules remain.

## 2026-11-26: CrystalAura core

The explosion model ports (armor/blast reduction, block density, raw and
full damage, self-damage safety) plus the end-crystal/obsidian/base-block
classification and the interaction point, with four unit tests. The
placement/target submodules remain.

## 2026-11-26: BedBreaker movement remap

While the Hypixel server rotation is active, `resolve_movement` presses the
rotated axes (forward/back/left/right by the relative yaw, the reference's
0.4 threshold) with its own movement owner, so the same view that goes into
the packet drives the movement. `cargo check --offline` and the native
build (`native-f1bb66f-78e09a0ae5d1`) pass. BedBreaker's host is complete;
its host scenario remains.

## 2026-11-26: CrystalAura place/break/attack loop

The auto submodule now runs the reference's loop on the real selector: the
host resolves the target mob and safe crystal base with the real block
density and the player's armor, the shared silent rotation
(`Claimant::CrystalAura`, priority 6) aims at the interaction point or the
tracked crystal, and the module's `Delay`/`Action delay` timers gate the
placement and the next break/place cycle. A placement selects the crystal
slot, presses use at the managed rotation and waits (a 500 ms timeout) for
the crystal; an existing crystal switches to breaking, and the crystal under
the managed crosshair is attacked (`remote_attack_entity` on a server,
`EndCrystal.hurtServer`'s `command_damage_crystal` in a local world). The
Manual submodule and auto-obsidian placement remain.

`cargo test --offline --lib` passes 491 tests (22 crystal_aura); the native
SDK build (`native-f1bb66f-8e8e51f1eb70`) compiles; the new
`tools/crystal_aura_scenario.py` passes **7/7** in a fresh isolated world
(floor, wall, obsidian, netherite armor, a cow target): the module starts
disabled, enables through its bind, places, attacks, kills the cow and the
player survives the blast.

## 2026-11-26: AutoAnchor

`utility.auto-anchor` ports the reference's On bind/On place macro: find the
anchor and glowstone slots, place the anchor on the crosshair block, charge
it with glowstone, swap to the whitelisted explosion item (or back to the
anchor) and detonate it. The optional safe anchor places a glowstone cover
on the line to the anchor (`visibility_ratio`/`anchor_fully_visible`), the
double anchor right-clicks twice and recharges, the aim assist drives the
shared rotation (silent managed or visible fixed under
`Claimant::AutoAnchor`, priority 8) at the base/anchor face points, and the
reference's retries and random Delay timer gate each step. The On place mode
starts from a fresh right-click and waits for the anchor.

`cargo test --offline --lib` passes 499 tests (8 auto_anchor); the native
SDK build (`native-f1bb66f-692e58ab05e8`) compiles; the new
`tools/auto_anchor_scenario.py` passes **8/8** in a fresh isolated world:
the module starts disabled, enables through its bind, places the anchor,
charges it, detonates it and disables, and the player survives.

## 2026-11-26: Block-In

`world.block-in` ports the reference's enclosure placement: the host picks
the best hotbar block (the reference priority list or hardness, with the
block blacklist), finds the four cardinal cells around the player's feet
block and the four above, keeps the cells whose support face is visible
through a raycast, orders them toward a nearby bed, and the module aims at
the support face with the shared rotation (silent managed or visible fixed
under `Claimant::BlockIn`, priority 9), holds the sneak key and clicks on
the reference's random Place delay. A completed enclosure (no missing
cells) releases the rotation, restores the previous hotbar slot and
disables.

`cargo test --offline --lib` passes 503 tests (5 block_in); the native SDK
build (`native-f1bb66f-6fc49a990480`) compiles; the new
`tools/block_in_scenario.py` passes **7/7** in a fresh isolated world: the
eight walls around the player are stone and the module disables.

The reference's full placement-path search and the enclosure movement task
remain.

## 2026-11-26: Indicators hit-only simulation check

The render scenario's Hit-Only arrow (spawn at (0.5, 101.2, -12), motion
(0, 0.3, 1.5), the player at (0.5, 100, 0.5)) is a direct hit in
`indicators::closest`: the new regression test pins the hit. The scenario's
Hit-Only screenshot check still fails, so the remaining cause is the host
marker/projection or the scenario's capture, not the projectile simulation.
`cargo test --offline --lib` passes 504 tests.
## 2026-11-26: InventoryManager filter-rule editor
The InventoryManager's "Inventory" setting has an EDIT button that opens the
filter-rule editor popup: the profile tabs, the selected profile's item rules
(each row's filter label, click to cycle the action, the cross removes it), the
new-rule action cycle and an ADD row (a matcher id/name or a concrete item id).
The field's down arrow opens the matcher picker: the 17 registered matchers
listed by group (Hidden/Weapons/Tools/Food/Blocks/Armor); clicking one fills
the field with its id. A SLOTS tab lists the nine hotbar slots with their
filters; selecting one and SET applies the field's filter to that slot.
The edits write the `inventory.inventory-manager.profiles` JSON through the
runtime's own `Profile`/`Rule` model, so the parser, presets and slot rules stay
the single source of truth. The reference's shared-preset condition builder
(`customRule` conditions) and the remaining picker classes are not ported.
`cargo test --offline --lib` passes 509 tests, including the editor's model
(add/remove/cycle/slot/JSON round-trip) and a click-GUI test (open, type, ADD,
cycle, remove, SLOTS/SET, close). `xtask pack` and the `.hnmod` bundle pass. The GUI
scenario is focus-blocked offscreen (see decisions), and the host build is
blocked in this environment: `horizon-rust/horizon-mixins` returns 404 and the
local `../horizon` source marker no longer matches the pin, so the editor is
integrated/unit-tested, not host-validated.
## 2026-11-26: InventoryManager preset conditions
The editor's PRESETS tab creates a preset (a unique uuid, "Rule #n"), lists its
first AND group's conditions and adds one from a kind (durability, attack
damage, enchantment, potion effect, quantity, display/item name, material,
lore) with one value; clicking a condition row cycles its comparison (the six
numeric operators, the eight text modes, or the material include flag). A text
value splits on commas into the condition's entries; right-clicking a text
condition opens its entries as individual rows (ENTRY adds, the cross removes,
SAVE replaces them; the preset tab's status line says so). The preset has AND groups
(OR across them): the G1/G2 tabs select one and "+G" adds an empty group, and
the condition add/remove/operator edits target the selected group. The cross
removes a condition. The item
tab's preset hint cycles the custom rule (None and each preset); a new rule
references the selected preset by uuid, resolved from the presets setting. The
reference's item-specific picker classes (the port's picker lists the
registered matchers; concrete items are typed) remain. Opening
the editor with the default empty profiles setting creates the reference's
"Inventory #1" profile, so the editor is usable from a fresh config. Only a
truly empty profiles/presets text is replaced; a text the model cannot parse
sets an "Invalid inventory profiles/presets" status and no mutation writes the
setting (the open guard and every add/remove/cycle path parse fallibly), so a
hand-edited or imported filter is never silently overwritten.
`cargo test --offline --lib` passes 513 tests (the preset model, the operator
cycle, the rule's custom-rule uuid round-trip, the click-GUI
NEW/KIND/ADD/operator/preset paths and the invalid-text preservation). The
host build remains blocked (the horizon-rust 404 and the older xtask source
pin), so this is implemented-core/unit-tested, not host-validated.
## 2026-11-26: current-SDK host build via the launcher and mirror
`HORIZON_SDK_BASE=https://horizon-mirror.nikitagrimm.de` with the isolated
launcher home (`target/scenarios/sdk-validation-current/launcher`,
`native-build target/current-native-mod --version nightly-2026-11-22-f1bb66f
--profile optimized --trust-native-code`) built the full candidate project
(`tools/native_sdk_project.py target/upstream-update/2026-11-22-f1bb66f/sdk.json
--full`) as `native-f1bb66f-67339950f43e`. The first build exposed
host-incompatible `crate::inventory` paths in the GUI editor (the lib compiles
nested as `game::vape_rs` in the host); they now use module-relative
`super::...` paths. `cargo test --offline --lib` passes 514. The smoke on the
new build runs 25/27 (the two sprint/pause checks are focus-related), the GUI
opens, and the HUD editor lists its modules. The prepared 26.3 resources were
built with `horizon-prepare` from `~/.minecraft` plus the Prism assets index
(`--assets-dir ~/.local/share/PrismLauncher/assets`). The HUD detail
scenario's `client.gui.binds` seed is now `ShiftLeft` (the current key name);
its click coordinates are still the old pin's (the Compass click hits the
Clock), so the scenario's assertions do not pass yet.

## 2026-11-26: Fly/Speed/LongJump move replacement
`fly-move-head` (HEAD on `Game::tick_local_player_body`) records the local
player's position, fall distance and motion-event count; `fly-move-body`
(AFTER_CALL of `self.seat_own_stands`, after the local tick and before the
motion packet) puts the vanilla travel's position, fall and events back, then
runs the module's move through the SDK's `MotionWorld::move_self` and
re-seats riders. The seat/avatar reads from the vanilla path stay a tick or
frame behind (the avatar catches up next tick). The movement scenario on
`native-f1bb66f-492bff3b2224` (fresh home, `movement-rbdat5y2`) passes 50/52:
the Fly rise/hover/0.5-per-tick checks, Speed Bhop and LongJump pass; the two
fails are the pre-existing AntiFall bind and lagback checks (a separate
module, unchanged here).

## 2026-11-26: CrystalAura host loop
The full auto loop runs on the host: the rotation is claimed and aimed at
the interaction point above the selector's base, the carried slot switches to
an end crystal, the placement click fires once the crosshair reaches the
block, and the break action lands on the tracked crystal, all behind the
reference's activation/action delays and the placement timeout. The crystal
aura scenario on `native-f1bb66f-492bff3b2224` (fresh home,
`crystal-aura-hk7ycrxa`) passes 7/7: the crystal is placed, explodes on the
target (10.0 -> 0.0) and the player survives the blast.

## 2026-11-26: AutoAnchor host loop
The module resolves the anchor base under the crosshair, switches to a
respawn anchor, places it and detonates it, then disables itself. The auto
anchor scenario on `native-f1bb66f-492bff3b2224` (fresh home,
`auto-anchor-i4fmhib6`) passes 8/8: the anchor is placed (the base reads
air), detonates with the module finishing disabled, and the player survives
the blast.

## 2026-11-26: Block-In host loop
The module places the eight enclosure walls around the player (two levels,
four directions) and disables itself when the enclosure is complete. The
block-in scenario on `native-f1bb66f-492bff3b2224` (fresh home,
`block-in-65yehjn1`) passes 7/7: all eight walls are placed, the module
disables, and the player still stands in the enclosure.

## 2026-11-26: render failure triage
With `--part all` on `native-f1bb66f-492bff3b2224` (`render-sp-orkuhesa`,
`render-host-djp8ag5z`, `render-guest-epv5dfnd`) 4 of the render checks
still fail, and their captures say why:
- search: the query parses (`entry` strips `+tracer` before `=`, search.rs)
  and the module draws its 0xFFFF00FF box and tracer, but the ores sit
  fully inside the stone cube: only 34 pixels of the diagonal tracer show,
  all exactly (225,76,250) — a ~0.6-coverage MSAA blend of magenta over
  sky — so `near(255,0,255)` finds nothing while the off frame has zero.
  The scene needs an exposed ore and the check a hue/blend-tolerant match.
- trajectories-bow-block: no arc is drawn for a block target at all (the
  mob and crossbow arcs pass); the 2841 changed pixels are the held bow
  bobbing and drifting clouds.
- tracers: the guest frame shows the host player with no line; no cyan
  pixel at all, even at a blend-tolerant window (b>200, 90<g<220, r<150),
  in any of the four views on or off — the module draws nothing.
- indicators Hit Only: the capture is 1 tick after the summon, the arrow
  still 11 blocks behind the player, so the marker would be off-screen; the
  ring box holds 0 red pixels on hit and miss (the 796 red-ish pixels in
  the frame are the red chat text, outside the ring). Needs a
  front-approaching arrow before calling the module broken.

## 2026-11-26: HUD detail scenario on the layout model
The fixed clicks in `tools/hud_detail_scenario.py` were a pin behind: the
HUD editor's centred frame lists modules from y=42 and expanded settings
iterate in id order. The scenario now takes the Compass row and Coords
dots from `gui_layout`, the display choice from the settings order
(activation, background, binds, color, then display at +91), and runs its
window 160 px taller so the choice popup stays on screen; `NativeSession`
takes an optional size. Details 7/7 (`hud-details-ywfva5n0` assertions)
and layouts 8/8 (`hud-layouts-7pp01slc`) on `native-f1bb66f-492bff3b2224`.

## 2026-11-27: through-wall lines, the HUD overlay and the render checks
The prebuilt game route (the launcher's `native-build`, the player route) only
mirrors support modules into game-crate files, and a helper for a
library-crate target compiles in the library patch crate with no `crate::game`;
the old `camera_relative` hook and its `vape_on_top` state could not exist
there, so every through-wall line was drawn depth-tested with a negative width
and a NaN `VIEW_CENTRE` start was projected as NaN. Both passes now live in
the game crate: the world-lines hook keeps StorageESP, ESP, Tracers,
Trajectories, Search, PropHunt and Projectiles lines in `vape_on_top` (hosted
in `game/fishing.rs`) and resolves a NaN start to one block in front of the
frame's eye, and a RETURN hook on `Game::debug_gizmos` appends them to the
frame's always-on-top gizmo set; Explosions' rings and Block Overlay's outline
stay depth-tested. The overlay builds its frame camera from `Game::camera_view`
at the partial tick instead of the gizmos pass's recorded camera. The SDK
manifest gained the `on-top` and `overlay` modules and their hooks, and two
overlay compile errors were fixed (`ItemStack::has_foil(Some(false))`,
`CameraType::is_first_person`).

`tools/render_scenario.py --part all` on `native-f1bb66f-8cd7e22bccbe` (fresh
homes `render-sp-a6g62nth`, `render-host-eeukcdmk`, `render-guest-twlcy8l6`)
passes **36/36**. The four checks that failed in the 2026-11-26 triage now have
pixel evidence: search draws 4415 magenta pixels near gui2 (the exposed
diamond ore) and 625 green pixels of the enclosed emerald ore's box through
the wall; the LAN tracers check draws 277 cyan pixels near gui2 (282 at gui1,
98/103 far); Indicators Hit Only draws 623 red pixels on the hit and 0/0 on
the 3-aside miss; trajectories-bow-block draws 101 white pixels near gui2.
The scenario's colour criterion now counts only pixels that are the colour in
the on frame and not in the off frame (`colour-drawn`), so drifting clouds no
longer drown the bow arc, and search matches its MSAA blend at tolerance 90.
The MurderFinder callout also passes now that the overlay runs: the guest
sends "VapeHost is the murderer!" and the host sees it.

## 2026-12-02 — final snapshot and archive

Archived the repository for maintenance only; the README carries the notice.
Committed the pending current-SDK fixes: SafeWalk now rolls back the post-tick
move in `fly_move_body` (the signed SDK does not expose the library
edge-backoff trait), InvWalk merges the tick's final keys through the
`MODIFY_ARG` hook, and the inventory/safe-walk scenarios use the current
logical viewport and socket key taps. Removed leftover GUI input tracing.

Validation: `cargo check --offline --workspace`, 515 lib tests,
`cargo run -p xtask -- pack`, and `python3 -m py_compile` on the changed
scenarios passed. The current-SDK candidate rebuilt through the isolated
launcher home: 61 injections applied and `native-f1bb66f-44bf80114b3c`
built. `cargo fmt --all --check` still reports pre-existing formatting in
`src/ui/gui/rules_editor.rs` (unrelated, already on main). No new game
scenario was run.
