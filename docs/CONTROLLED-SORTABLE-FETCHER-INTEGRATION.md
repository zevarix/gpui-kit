# Retro Fetcher adoption of controlled Sortable

Status: prepared migration plan, not an implemented or accepted Fetcher change.
The merged Kit candidate has passed its scoped Sortable checks, but a confirmed
Base gesture-lifecycle defect blocks selecting it for Fetcher migration until
correction or an explicit reviewed disposition. Native Kit evidence is recorded
separately in the qualification reports. No Fetcher implementation is undertaken
by this preparation.

## Current references

Read-only GitHub reconciliation on 2026-12-08 at 18:04-18:05 UTC established:

- Frozen Kit candidate:
  `3e853367b0769b2ad06a81ed3a504b845f69d8bb`.
  Its implementation is unchanged from `10760e6`.
- Frozen Mac qualification and this plan's preceding version:
  `qualification/sortable-macos-20261208@1acc060ec87ebc30186a1aa8ee34a59a56db3919`.
- Kit merge assessed by the scoped qualification and Base investigation:
  `9be8874a83859fa2e001a3af2a09e73f0835ace6`.
- Fetcher main:
  `ee1786f3ac707a345b7932b436ca20f2b91989e3`.
- Approved layout package:
  [PR #203](https://github.com/zevarix/retro-fetcher/pull/203) squash-merged at
  `ee1786f3ac707a345b7932b436ca20f2b91989e3` at 17:33:04 UTC, from reviewed head
  `23e2bb2e29b248b53bafd4084826d67a10098bd8`.
  [#169](https://github.com/zevarix/retro-fetcher/issues/169) is closed after
  integration of its approved design reference.
- Approved HTML:
  `8d31f991a57dacf682606c2fe07476b0fff70d04`, SHA-256
  `35b79050f19f064b28c47a5b6762d1829690f6ab5aa9716ac08d8e71eb1c894a`.
- Native layout implementation:
  [#204](https://github.com/zevarix/retro-fetcher/issues/204), planned with no
  assigned implementation branch or active writer in its current declaration.
  The issue has no comments, and Fetcher has no open PRs at this reconciliation.
- Fetcher authority and preserved acceptance:
  `AGENTS.md` was re-read at the exact main above.
  [#167](https://github.com/zevarix/retro-fetcher/issues/167) remains open for
  broader real-provider/collection acceptance; its latest delivery and
  preservation records remain reconciled, with no production writer remaining
  in that completed delivery slice.

The frozen qualified Kit source is preserved with its evidence on
`qualification/sortable-macos-20261208`. During its closeout, the original
feature branch advanced to `9be8874a` by merging upstream
`704b5b85a1536385296a4ec264bd9444251c61ef`. That changes Base scrolling,
implementation code, and Cargo metadata. Its results and the remaining gate are
recorded below. Do not use the moving feature branch name as an acceptance pin.

Re-read current Fetcher authority, source,
[#167](https://github.com/zevarix/retro-fetcher/issues/167),
[#169](https://github.com/zevarix/retro-fetcher/issues/169), #203, #204, and active
work before implementation. Current issue/ref/runtime truth outranks this dated
readback. This document does not freeze those repositories, transfer another
writer's ownership, or authorize an upstream submission.

## Kit qualification disposition and adoption gate

Exact merge `9be8874a83859fa2e001a3af2a09e73f0835ace6` passed the scoped
Sortable integration checks and actual native Story checks on Windows and the
Intel Mac with both pinned backends, GPUI Pre `0.3.16` and GPUI Fast `0.1.22`.
The [merge qualification report](CONTROLLED-SORTABLE-MERGE-QUALIFICATION.md)
records the exact executed scopes, source/build identities, evidence and limits.
These results preserve the completed frozen-candidate qualification; they do not
replace its receipts or establish a fully green Base suite.

The additional nested-scroll investigation confirmed a Base wheel-routing and
gesture-lifecycle defect in the merge. A zero-delta start can produce different
edge ownership depending on whether a frame intervenes. A zero-delta terminal
packet over an inner viewport can also miss the outer owner, leaving the outer
page visibly stretched until a later terminal packet reaches it. The native Mac
Story reproduction and the explicitly refreshed diagnostic distinguish this
from the separate retained-frame test failures. The scoped Sortable order and
interaction results still stand; the defect belongs to the shared scrolling
composition that an application would inherit.

The [bounded Base correction proposal](CONTROLLED-SORTABLE-BASE-CORRECTION.md)
defines the private ownership/phase correction, its regression coverage and
renewed native qualification. It is separate from the controlled Sortable
implementation and from authorization for an upstream submission. Its production
editing scope requires the explicit Base-layer authorization described there.

**Do not select `9be8874a` as Fetcher's dependency revision while this finding
remains unresolved.** The remaining gate is to correct and qualify the affected
Base behavior, or record an explicit reviewed disposition that identifies the
chosen exact revision and its supported behavior. Bind that decision to exact
source/build evidence and independent review before starting Fetcher's dependency
resolution or Settings integration. This plan does not silently select an older
revision, disable bounce, or perform the migration.

## Intended change

Adopt the qualified controlled component in the existing Settings arrangement as
a bounded migration, then retain its composition inside the approved Sources
tab when the coordinated layout work is implemented. The application retains
source identity, grouping, availability, dirty state, validation, Save, and
persistence. Storage and Torrent Sharing behavior are unchanged by the proposed
reorder adoption.

Declare the bounded Fetcher work item, branch and writer before implementation,
and reconcile its overlap with #204. That issue explicitly permits qualifying
Sortable in the current arrangement before reusing it inside Sources. It does
not make Sortable a prerequisite for independent Plan, Activity or Browse layout
work. If another writer begins the shared Settings or shell surfaces, coordinate
or sequence those edits before mutation. Preserve the integrated approved design
reference while implementing this bounded migration.

Expected files:

| File | Purpose |
| --- | --- |
| `gui/Cargo.toml` | Align Kit, direct Base, and normal/test Pre dependencies |
| `Cargo.lock` | Record the reviewed dependency resolution |
| `gui/src/window/sources.rs` | Compose Sortable and adapt explicit placement to current model operations |
| `gui/src/window.rs` | Only required imports/view-state adaptations; retain the actual Settings scroll owner |
| Other GUI callers | Only API adaptations demonstrated by compilation and call-path review |

Preserve `src/sources/preferences.rs` APIs and schemas unless implementation
establishes a concrete missing capability. Do not combine unrelated dependency
maintenance with this change.

## Dependency migration

Fetcher currently pins Kit/Base `0.12.0` and normal/dev Pre `0.3.15`.
The frozen Kit candidate uses Kit/Base/Component `0.13.0` and Pre `0.3.16`.
Reconfirm those versions against the final qualified adoption revision.
Candidate selection remains subject to the Base disposition gate above; passing
the scoped Sortable checks alone does not open the dependency migration.

1. Resolve the final qualified Kit commit and bind Kit and any retained direct
   Base dependency to that same exact Git revision. An alternative is consistent
   use of `gpui_kit::base`, eliminating the direct Base dependency.
2. Align both ordinary and test-support `gpui-pre` declarations to
   `=0.3.16`. Keep Fetcher's existing Pre backend; adding Fast is separate work.
3. Regenerate the lockfile deliberately. Inspect Cargo metadata and the selected
   dependency graph for duplicate Kit/Base/Component identities and mismatched
   Pre-family versions or sources.
4. Compile and adapt demonstrated API differences. Preserve the existing
   `gpui_kit::init` and `gpui_kit::open_window` ownership.
5. Run locked checks after resolution and inspect the complete dependency diff.

Compatibility has not been established by this plan. Fetcher's root
`default-members = ["."]` means a root-only test invocation does not cover
the desktop crate. Explicit desktop tests/Clippy and the applicable
`macos_picker_menu` tests are necessary alongside core/integration checks,
formatting and native platform builds.

## Controlled composition

| Scope | Stable identity and owner operation |
| --- | --- |
| Outer sources | Standalone SourceIds plus one fixed MiNERVA group identity |
| MiNERVA children | Nested Sortable, each child keyed by SourceId; within-group moves only |
| Internet Archive items | Nested Sortable keyed by item ID; existing item-order operation |
| GitHub releases | Retain current arrow ordering in this bounded adoption |
| Reference sources | Informational content outside editable Sortables |

Resolve the MiNERVA group's current representative from current preferences
when applying a move. Use visible names for accessibility labels and domain IDs
for identity. Each nested container owns its interaction scope.

Bind to the actual `settings_scroll` ancestor shared with `track_scroll`
and its scrollbar. If coordinated #204 work introduces separate panel scroll
handles, bind the Sources composition to its actual retained ancestor and
requalify its scrolling and focus behavior. Use the qualified ScrollBounce
composition where the surrounding scroll hierarchy requires it; do not create a
competing viewport.

Busy/loading/saving state disables reordering. A source being switched off does
not itself disable ordering: current Settings permits ordering disabled sources.
Retain existing switch accessibility overrides and arrow controls through initial
qualification. Remove a workaround only after its original failing scenario
passes on the replacement.

## Preserve Before/After meaning

`SourcePreferences::move_source(id, target)` currently derives placement from
direction: a downward move lands after its target, an upward move before it.
Passing Sortable's item and target directly would discard its explicit
`Before`/`After` request.

For the current visible identity list, resolve source and target indices:

```text
gap = target_index + (placement == After ? 1 : 0)
destination = gap - (gap > source_index ? 1 : 0)
```

Reject missing identities, the wrong scope, busy state, and no-op destinations.
For standalone/group and MiNERVA-child order, use the current source
representative and the identity at `destination` as the effective target of the
existing `move_source` operation. This preserves its existing direction and
whole-group behavior. For Archive children, pass the current destination index
to `move_internet_archive_item`.

Verify the adapter against observable order, including:

| Request from A, B, C, D | Expected order |
| --- | --- |
| A before C | B, A, C, D |
| A after C | B, C, A, D |
| D before B | A, D, B, C |
| D after B | A, B, D, C |
| B before C / C after B | Unchanged |
| D before A | D, A, B, C |
| A after D | B, C, D, A |

Repeat consequential cases with MiNERVA as an intact block and with its children.
Check stable membership/enabled values, stale IDs, busy transitions, rejected
cross-scope moves, cancellation and exactly one accepted request.

## Native acceptance and preserved previews

The existing ordinary-preview acceptance remains bound to actual build
`b6844947e56127f1d65d20dead06050208d8a413` and its recorded correspondence to
Fetcher `7a6136909cf9a2fe1f7306b09724eb45626b9879`, as documented in
[#167's reconciled delivery record](https://github.com/zevarix/retro-fetcher/issues/167#issuecomment-7510522698).
The later `ee1786f3` commit adds only the six approved design-package files; it
changes no application code, manifests or lockfile. That documentation integration
does not establish a new native build or replace the installed preview identity.

Use separately identified Windows and Intel Mac candidates with isolated
preferences, theme, sharing state and output fixtures. Verify all derived state
paths before launch; do not assume one environment override isolates every file.

Preserve the ordinary Mac preview, its current process and draft, existing
preference/prior-run files, and installed/qualified/rollback bundles. Historical
process counts are recovery evidence, not instructions to recreate them. Take a
fresh bounded baseline.

Personally inspect the actual Settings interface and exercise:

- standalone, whole-group, child and Archive-item moves in both directions;
- row switches, inputs, Remove and arrows without unintended drag activation;
- stationary edge scrolling, wheel ownership, clipping and scroll limits;
- keyboard begin/move/commit/Escape/Tab, stable focus and focused-row reveal;
- loading/saving disablement, ignored/rejected requests and cancellation;
- Save, ordinary close/reopen, and persisted order in the isolated preference file;
- save failure/conflict retaining the unsaved draft and validation;
- light/dark, normal/compact layouts and long labels.

Bind each result to the actual source and executable. Accessibility-tree,
VoiceOver phrase audio, and live announcement timing are distinct evidence.
Ordinary-preview replacement follows current Fetcher authority and its qualified
state-preserving delivery procedure; this plan does not perform that replacement.

## Relationship to approved layout #169 and native implementation #204

The owner approved the refined #169 mockup on December 8, 2026. The current
[design notes](https://github.com/zevarix/retro-fetcher/blob/ee1786f3ac707a345b7932b436ca20f2b91989e3/docs/design/2026-12-08-layout-alternatives/DESIGN.md)
record the selected direction, and the
[native feasibility review](https://github.com/zevarix/retro-fetcher/blob/ee1786f3ac707a345b7932b436ca20f2b91989e3/docs/design/2026-12-08-layout-alternatives/contract-review.md)
records the existing product contracts and proposed extensions.

| Surface | Approved direction |
| --- | --- |
| Plan | Full-width ROM review and Torrent files tabs, Plan A |
| Activity | Components, Diagnostics and Sharing tabs, with component details opened on demand |
| Settings | Sources, Storage and Torrent Sharing tabs |
| Browse | Expanded picked-catalog tray with its collapse control |
| Shared controls | Consistent outer height and alignment for neighboring controls; deliberate compact actions retained |

The original alternatives remain comparison history. Study-only scenario,
viewport, alternative-selection and feedback controls are not native product
requirements. The approved HTML is preserved unchanged. Its synthetic behavior
and browser evidence do not establish native implementation or acceptance.

PR #203 integrated the approved design reference into Fetcher main, completing
and closing #169. #204 owns the separate planned native implementation and has
no assigned branch or active writer at the recorded readback. Reconcile its
current status and writer declarations before touching shared surfaces.
The earlier broad deferral language in #167 and the tentative wording in an older
#169 checkpoint are superseded by #169's explicit approval and #204's planned
implementation scope.

The Sortable migration may be qualified in the current Settings arrangement and
then reused inside Sources. For that sequencing, retain the approved tabbed
destination rather than reopening owner choice. A later tab implementation must
preserve unsaved source and Sharing fields, validation, focus, per-panel scroll,
pending Storage review, shared preference Save, and the independent Storage
apply/progress/Stop flow. Keep the appropriate operation controls reachable while
switching tabs. Native control sizing must fit the chosen components and the
approved visual hierarchy; prototype CSS dimensions alone are not native
acceptance evidence.

This bounded dependency and reorder adoption does not implement the other
approved Plan, Activity or Browse layout changes. Their work can proceed within
#204's coordinated scope. #167 continues to own broader real-provider and
collection acceptance, and #178 remains separate dependency tracking.

## Focused upstream contribution

After native and downstream evidence is available, prepare the exact proposed
diff and submission text:

- keep the public API controlled/stateless and preserve the Component boundary;
- keep Base, Shell and dependency changes outside the Sortable contribution;
- credit the earlier proposal and enumerate public API additions as required by
  upstream's current contribution rules;
- bind review and checks to the exact submitted candidate;
- include representative native evidence and disclose remaining platform,
  display-scale and spoken-accessibility limitations;
- reconcile the separate Zed rejected-drop work independently.

Upstream acceptance is not presumed. No upstream issue, comment, PR, release or
publication is authorized or performed by this preparation.
