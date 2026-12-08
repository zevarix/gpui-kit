# Sortable native macOS qualification

Status: scoped macOS Story qualification completed on 2026-12-08 through both
pinned GPUI backends. An initial Pre input anomaly remains documented below;
spoken VoiceOver output was not verified.

This report records the controlled flat and grouped Sortable candidate at
`3e853367b0769b2ad06a81ed3a504b845f69d8bb`, source tree
`4390801ac76ddf81813e09102841cb3f18c1a01b`. The tested implementation is unchanged
from `10760e621107ff9350b6345969fa892114ef22d3`, implementation tree
`01bbe601b82fea255cf6fdbd1f62fc9b8777cd0f`. The later candidate commit carries
qualification documentation; no implementation change was needed during this Mac
session.

The [Windows qualification report](CONTROLLED-SORTABLE-NATIVE-QUALIFICATION.md)
remains a separate completed record. The
[sanitized Mac evidence manifest](qa/sortable/native-macos-20261208.json) binds
the native observations, artifact identities, selected screenshots, and private
receipt hashes. These are Story-consumer observations, not Retro Fetcher
integration or acceptance.

## Branch reconciliation at closeout

The remote feature branch advanced during this qualification. At 16:32:51 UTC,
[commit 9be8874a](https://github.com/zevarix/gpui-kit/commit/9be8874a83859fa2e001a3af2a09e73f0835ace6)
merged upstream `704b5b85a1536385296a4ec264bd9444251c61ef` into
`feat/sortable-auto-scroll-20261207`. Its first parent is the tested `3e853367`.
The merge changes 118 files, including Base's `ScrollBounce`, other implementation
code, and Cargo metadata.

These Mac and previous Windows observations qualify their recorded candidates,
not that newer merge. The frozen implementation and this evidence are preserved
on `qualification/sortable-macos-20261208`; the advanced feature branch was not
rewritten. Adopting `9be8874a` or a later revision requires review and qualification
of its changed boundaries before inheriting native acceptance claims.

## Tested environment and artifact identity

- macOS 15.8.3, build 24H241; x86_64 Intel Core i7-8850H at 2.60 GHz.
- 16 GiB memory and 12 logical CPUs.
- Xcode 16.3, build 16E140, selected through `DEVELOPER_DIR`.
- Rust 1.100.1 and Cargo 1.100.1; locked GPUI Pre 0.3.16 and GPUI Fast 0.1.22.
- Recorded display capture: 3360 × 2100 physical pixels at scale 2. The
  1680 × 1050 logical desktop size is inferred from those recorded values.
- Pre main qualification window: 1428 × 894 logical points. Fast main window:
  1428 × 850 logical points. Compact inspection: 1000 × 800 logical points.
- Light and dark presentation, including the Large gallery font setting at
  compact size.
- Debug Story executables with embedded SVG assets and copied repository themes.

Read-only system queries and the authenticated capture/crop metadata are recorded
in a private environment receipt, SHA-256
`5f3d7603c2d0135a4579ec2f3f41b6b729023d8fcc24925702c503f15d3cb41e`.
This records qualification with Rust 1.100.1, not a separate
minimum-Rust-version check.

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Pre executable | 229,788,928 | `412bd542e80c1b5911c4e770b3256dff9c9206c1830abc4b5e309b2987897685` |
| Fast executable | 242,117,888 | `e7049793af9403da03fec6c3c3e451260bc361ef52dcf0c1dc392d8ce0ada8a3` |
| Pre artifact receipt | — | `acad7d8dae4102bb22bcfde6ddde9398d437a28ab4c1e2d17187e68cd646a9cd` |
| Fast artifact receipt | — | `a0c1f7693bb35c161616171604b008fea14d26831ae13de9f991f3da0ef1c582` |
| Completed build/check status | — | `4c2032c95d3262d576c447aa7826b5aefa46e57b49801dfa5efff7a3bc0999b0` |
| Scoped formatting receipt | — | `8e0a8b110c88f583faab2725e088c497fddd24b53c7231cc119c2d2fe733097e` |

Both executable hashes were independently read back against their artifact
receipts. Each artifact receipt also records 21 copied theme-file hashes. The
Pre recheck used the same Pre executable and hash, without a source or binary
change.

The source checkout, Cargo target, Story application bundles, logs, and evidence
were kept in a separate qualification directory. Each native launch verified the
executable hash and recorded process identity before invoking the synthetic
`Sortable` Story route. Input was guarded by the selected process, its recorded
start identity, and its owned window.

## Automated validation

All six commands in the completed build/check receipt exited zero. The receipt
records completion at 15:57:21 UTC. Both test logs and all six log hashes were
independently read back.

| Backend | Focused integration tests | Integration-target Clippy | Native Story build |
| --- | --- | --- | --- |
| Pre 0.3.16 | 28 passed; 0 failed; 475 filtered out | Exit 0 with warnings denied | Exit 0 |
| Fast 0.1.22 | 28 passed; 0 failed; 480 filtered out | Exit 0 with warnings denied | Exit 0 |

Scoped Rustfmt passed for the four Sortable implementation modules, the Sortable
Story, and the three Sortable integration-test files. `git diff --check` also
exited zero. These totals do not describe a full integration-suite rerun.

| Log | SHA-256 |
| --- | --- |
| Pre tests | `2c3c77e4dc0e700f9bde5706cbe424e9df13bd2612de8df43a060d2c4557c825` |
| Pre Clippy | `58440bed5efe5904a306604af817d4f9c02366b3200d1a71e19f59f5aec046ca` |
| Pre build | `f1be724d13bdf8d4f1bd99acbeab9467621f6e7ec8568fca919e0fc04363a494` |
| Fast tests | `40e599674923515e0ab5e5815f6561ed6dad660d6bbb90c5b16aae2e226110db` |
| Fast Clippy | `eff2d6f25f8aa1677e96f9694f7dab43c9e968c7e73210e9bf977ddff0efb9ee` |
| Fast build | `a59bec8933b855fd0bf4963505c1531b76f0f2e54f7b80def34af13c98051643` |

### Reproduce the recorded build/check commands

Use the fixed candidate revision and lockfile. Select the Xcode developer
directory and a separate target directory:

~~~sh
export DEVELOPER_DIR="<Xcode developer directory>"
export CARGO_TARGET_DIR="<isolated Cargo target>"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=2

cargo +1.100.1 test -p gpui-kit --test integration --features test-support --locked sortable
cargo +1.100.1 clippy -p gpui-kit --test integration --features test-support --locked -- -D warnings
cargo +1.100.1 build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed --locked -j2

cargo +1.100.1 test -p gpui-kit --test integration --features gpui-fast,test-support --locked sortable
cargo +1.100.1 clippy -p gpui-kit --test integration --features gpui-fast,test-support --locked -- -D warnings
cargo +1.100.1 build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed,gpui-component-story/gpui-fast --locked -j2
~~~

The qualification script copied each built executable into its own Story
application bundle, applied an ad-hoc signature, copied repository themes to the
backend artifact directory, and wrote the artifact receipt. The launcher invoked
the executable with `Sortable` from that directory. These are local qualification
bundles; they do not establish a release, notarization, or replacement of an
installed application.

## Native interaction evidence

The evidence consists of Pre steps 001–127, Fast steps 001–117, and a targeted
Pre recheck at steps 001–023. These ranges include setup, capture attempts,
VoiceOver probing, and normal close; they are not counts of passing acceptance
cases. Prefixes below distinguish the three sessions.

The native operator personally inspected meaningful flat, grouped, drag, focus,
cancellation, and compact-layout screenshots. Independent receipt review
corroborated orders, status strings, focus, geometry, process identity, and file
hashes. Accessibility-tree inspection alone was not used to establish visual
reachability.

| Behavior | Scoped observed outcome | Pre evidence | Fast evidence |
| --- | --- | --- | --- |
| Inner wheel scrolling | Flat and grouped rows scrolled within their inner viewport. Reversing the wheel changed the inner row positions; extra input at the recorded boundaries retained geometry without moving the surrounding controls. | 003–006, 093–097 | 004–007, 087–091 |
| Flat pointer moves and edge auto-scroll | Pointer requests moved rows within the list, including a downward edge destination and an upward edge destination. Focus followed the accepted source row. The initial Pre release exception is detailed below. | 007–017, 035–043; recheck 003–022 | 019–031 |
| Leaving the edge and pointer cancellation | Held middle/outside states retained the recorded row geometry; outside status offered no destination. Escape cancelled the gesture and restored the source row's visible position. These snapshots do not establish every timer-stop boundary. | 051–060 | 008–017 |
| Keyboard commit | Space/movement/Enter committed a flat move; Fast also committed a whole-group move using Enter. | 044–046 | 037–040, 082–086 |
| Owner ignores a request | Ignored flat and whole-group requests reported the request without applying the proposed order. | 023–027, 078–081 | 041–044, 078–081 |
| Flat Tab cancellation | A distant keyboard destination cancelled on Tab, with focus reaching the source row's enabled control and active feedback cleared. | 028–034 | 032–036 |
| Disabled ordering and ordinary controls | Item/container disabling disabled reorder handles. Ordinary row controls remained enabled; a visible control was exercised while the flat container was disabled. Fast 047 is excluded from visible-control proof. | 047–050 | 045–046, 111–116 |
| Rejected child destination | The policy-rejected destination retained child order and reported “Order unchanged.” | 064–067 | 051–055 |
| Accepted child reorder | Personal: Mobile push moved before Email digest inside Personal; other group order remained unchanged. | 068–071 | 056–060 |
| Whole-group pointer reorder | Personal moved after Project, retaining its child order. Fast committed the group move over a child control. | 072–077 | 061–067 |
| Nested Tab and Shift-Tab cancellation | Cancellation cleared the active marker/styling and updated the nested status. Tab reached Enable Personal: Email digest; Shift-Tab reached Inspect Personal: Mobile push. | 082–090 | 068–075 |
| Focus leaves a container | Tab from the last Personal row control reached Reset groups while recorded group/child coordinates stayed unchanged. | 091–092 | 076–077 |
| Compact Large text and themes | Compact light and dark states were inspected. At 1000 × 800, nested Tab cancellation cleared presentation and left the focused row control visible. | 105–124 | 092–106 |
| Row control after cancellation | A focused child checkbox changed from true to false and back to true through Space after nested cancellation. | — | 107–108 |

For Fast's visible disabled-container case, steps 111–112 disabled the flat
handles and activated the visible Inspect Desktop alerts control. After scrolling
its feedback into view, screenshot 116 showed a Desktop alerts inspection count
of 1. Earlier Fast 047 activated Inspect Mobile push through an accessibility
action while that control was clipped; it is retained as an observation but
excluded as evidence of a reachable visible control.

Pre step 100 also recorded child Escape cancellation, preserving focus on the
Team Email digest handle. Native accessibility labels, actions, focus, and status
strings were inspected in these sessions; spoken announcement timing is reported
separately below.

## Native input observations and targeted recheck

### Drag-preview offset in the test gesture

The initial Fast edge-drag capture used a large first posted movement and showed
a displaced preview. The operator traced this to the backend's preview offset at
the first drag-threshold event. The subsequent test gesture began with a small
six- to eight-point movement before travelling to the destination, which corrected the
preview representation. Fast 023 and 065 show the resulting flat and whole-group
previews.

The harness also added cursor/button telemetry around posted pointer events.
This changed only the qualification tooling. The candidate source and executables
were unchanged. This preview observation does not establish the cause of the
separate Pre release anomaly.

### Initial Pre release anomaly

Original Pre step 022 posted a pointer release at logical coordinates (430, 329).
The before/after observations remained “Reordering Email digest, position 1 of
12”; no new owner request was recorded, and the prior accepted move remained the
latest owner status. The reason for this individual posted-input observation is
unexplained.

Original Pre step 042 later used the same release coordinates and successfully
moved Weekly summary before Desktop alerts. That success did not reproduce the
same preceding sequence, so it was not treated as an explanation for step 022.

The targeted Pre recheck used the same Pre binary and repeated the original
three-move sequence with the small initial threshold movement and button
telemetry:

1. Desktop alerts moved after Mobile push, request 1.
2. Email digest moved after Weekly summary, request 2.
3. Email digest moved from the last position to before Mobile push, request 3.

Recheck step 020 released at the original (430, 329) coordinates. It recorded
native pressed-button state changing from 1 to 0, both HID/session left-button
states changing to false, the accepted third request, and focus on Email digest
at y = 326. Step 021 observed the same accepted result; the operator inspected
screenshot 022 and confirmed the committed order and cleared gesture.

The original anomaly was not reproduced in this sequence. It remains in the
record, without an invented root cause. The Mac session established no confirmed
Sortable product defect and required no implementation correction.

Pixel-unit wheel events exercised the recorded native scroll paths, including
boundary input and reversal. The harness did not reproduce a physical trackpad's
complete phase/momentum stream, so these observations do not qualify every
trackpad gesture.

## VoiceOver result

VoiceOver was initially off. The operator enabled it through Command-F5 and the
Use VoiceOver control, then attempted to verify its own last spoken phrase.
The last-phrase export shortcut created no archive, and an AppleScript probe
returned error `-1728` because the last-phrase content was unavailable.

**Spoken output was not verified.** No claim is made about announcement wording,
timing, or complete VoiceOver support. Native accessibility-tree evidence remains
separate from audible screen-reader behavior.

VoiceOver was restored off, and final process inspection found no VoiceOver or
Quickstart process. Only the owned timed-out AppleScript probe was terminated.
No scripting permission or command/verbosity setting was changed by this test.
The private result receipt has SHA-256
`eeae38c09252648abbe6bbae9762482ee5aa7ebea1c6a572c413276be85093dc`;
the last-phrase probe receipt has SHA-256
`9c4485bf1ba5d3e88ceef266dd73d6908576ae1a29b17defc63ec91b9b96451e`.

## Representative screenshots

These are exact crops of the owned Story window from normal OS captures. They
contain the synthetic Story fixture. The original image/crop relationship,
geometry, scale, and hashes are retained in the evidence. The operator personally
inspected all six selected images, and their crop hashes were independently
verified against the original crop receipts.

### Pre: upward move committed after the targeted recheck

Email digest is first, focus follows its handle, and the third owner request is
accepted.

![Pre upward move committed](qa/sortable/macos-20261208-pre-top-committed.png)

### Pre: nested Tab cancellation

The Project Email digest control is focused and visible at compact size with
Large text in Default Dark. The nested reorder presentation has cleared.

![Pre nested Tab cancellation](qa/sortable/macos-20261208-pre-nested-tab.png)

### Fast: flat edge preview

The incremental-start pointer gesture reaches the final insertion position while
held at the lower edge.

![Fast flat edge preview](qa/sortable/macos-20261208-fast-flat-edge.png)

### Fast: whole-group edge preview

The Personal group is being moved as a unit to the final position.

![Fast whole-group edge preview](qa/sortable/macos-20261208-fast-group-edge.png)

### Fast: compact Large text in dark mode

Nested Tab cancellation leaves the Team Email digest control visible and focused.

![Fast compact Large dark cancellation](qa/sortable/macos-20261208-fast-compact-large-dark.png)

### Fast: ordinary control with ordering disabled

The flat handles are disabled and the visible ordinary row-control action has
produced its inspection feedback.

![Fast disabled ordering and ordinary control result](qa/sortable/macos-20261208-fast-disabled-controls.png)

| Published image | Source observation | SHA-256 |
| --- | --- | --- |
| Pre upward commit | Pre recheck 022 | `b8af0b7b4c39637f201de98b88c383de2e59f04defbf45d8ce695b234baa1c4e` |
| Pre nested Tab | Pre 124 | `0ecb5ba3a44ca68e2977d670ce87e4937f88850d56c51aabdb9584fb9a08d77b` |
| Fast flat edge | Fast 023 | `f566d5c05f09cf1a3680ba6eb412ecd066b32cb2ee6106abeee517ddbe9d0a16` |
| Fast group edge | Fast 065 | `5a4c4998f60741d281d01dfe209abf31c082e18371d0eb21829fb18b675bcf32` |
| Fast compact dark | Fast 106 | `cdd735744b7b69dd6fe5e93838be6bb30a059f24e9f78f916c1637dc40daf0bc` |
| Fast disabled controls | Fast 116 | `0e3c7294d64464fdfd013be113987f0a486374acf813ffd3a42575bb29eb016b` |

Pre captures 063, 076, and 086 contained an unrelated notification overlay and are
excluded from publication. Pre step 102 was blocked by the foreground guard and
produced no screenshot. Raw desktop images, machine/account details, and private
preservation material are excluded from the public evidence set.

## Test resource cleanup and preservation

All three Story sessions closed through the normal application quit path and
returned exit code 0. A subsequent independent read-only inspection verified each
recorded process identity was absent and found no remaining process at the owned
Story executable paths. The exact close receipts are identified below.

| Session | Exit code | Exit-receipt SHA-256 |
| --- | ---: | --- |
| Initial Pre | 0 | `6db4a9c5b352036ffcaf38691859ab44c5e797d518d22a1b3d3cd24bce9ff909` |
| Fast | 0 | `af1e6294e208478cfdbc549533b81b41a4f5303cfecfd8aaf7b73eec08663c70` |
| Pre recheck | 0 | `e70542029b1bd6c2dcf3bc984158893ad568d19277fa2ac3b3c40c9909050d6b` |

A case-insensitive search for `panic|fatal|error:|exception` found no matching
lines in the three native logs. This is a bounded log check, not an exhaustive
claim that every possible runtime diagnostic was absent.

The original preservation baseline covered 16 preference and prior-run files.
The retained draft exports and installed Preview executable were omitted from
that initial baseline. A separately dated mid-session supplement authenticated
historical delivery receipts and verified those three exports and the installed
executable against their original signatures. The original baseline was retained
unchanged; its coverage was not retroactively enlarged.

Final read-only verification found:

- All 16 baseline file byte signatures and recorded metadata still matched.
- The three retained draft exports and installed executable still matched the
  supplemental signatures and authenticated historical expectations.
- The four historical delivery receipts still matched their authenticated hashes.
- The existing Fetcher process retained its recorded start identity and
  executable, and read-only accessibility inspection found its existing Activity
  window. No input, activation, navigation, or screenshot was performed against
  Fetcher during that final verification.
- The owned Story processes, VoiceOver/Quickstart, and owned timed-out probe were
  absent.

These checks preserved the existing application state without enumerating or
operating the live in-memory draft. They do not claim a complete application
bundle/rollback inventory.

| Private preservation receipt | SHA-256 |
| --- | --- |
| Original baseline | `59c2482ae57598600a085c43a8c2cd29a9755a27481381e52fbc2c1bb32bfd36` |
| Mid-session historical comparison | `4e52ba2e178073bd0943cc4fe3785882c511dfb32eeac39e4bcbc502429e52e6` |
| Final preservation and cleanup | `f4316b90743827a42d97a0c022cff4d06f4d9f6c623303028bf2658f1026b9c8` |

The public report retains these receipt hashes and scoped results. Machine-local
artifact paths, process identifiers, account information, private directory
inventories, and collection payloads remain in private evidence.

## Review boundary, limits, and follow-up

The implementation was unchanged from the Windows-qualified candidate. The Mac
builds, selected native steps, cleanup, and preservation receipts were reviewed
against exact artifact bytes. Review of the final documentation commit must bind
to that commit's exact HEAD; this report preparation alone does not establish
that final review.

- These are Intel macOS Story observations at the recorded scale and window
  sizes. Apple Silicon, native Linux, and other DPI configurations remain
  separate qualification.
- The existing gallery header description clips horizontally at compact width
  with Large text. This was visible in the Mac captures and was not changed as
  part of the Sortable qualification.
- The initial Pre release anomaly remains unexplained and was not reproduced by
  the targeted original-sequence recheck.
- Spoken VoiceOver output, audible announcement timing, and complete
  accessibility support remain unverified.
- Fast 047's clipped accessibility activation is excluded from visible-control
  acceptance. Broader upstream clipping behavior remains separate from this
  Sortable candidate.
- The component supports bounded vertical lists and grouped composition.
  Cross-list transfers, virtualization, arbitrary tree reparenting, and general
  ancestor-scroll chaining remain outside scope. Measured row reveal does not
  promise exact descendant visibility for a row taller than its viewport.
- No Retro Fetcher dependency migration or Settings integration was performed by
  this qualification. The prepared integration plan must be reconciled with
  current Fetcher #167/#169 state before downstream work.
- No upstream issue, comment, PR, merge, release, deployment, or CI result is
  established by this report.
