# Retro Fetcher adoption of controlled Sortable

Status: prepared migration plan, not an implemented or accepted Fetcher change.
Native Kit evidence is recorded separately in the qualification reports.

## Current references

- Kit candidate: `3e853367b0769b2ad06a81ed3a504b845f69d8bb`.
  Its implementation is unchanged from `10760e6`.
- Fetcher main at reconciliation:
  `7a6136909cf9a2fe1f7306b09724eb45626b9879`.
- Fetcher layout study:
  `design/169-layout-alternatives@342a9a63caa8a1059dcd64a8077a6b8ec7c0ecca`.

The frozen qualified Kit source is preserved with its evidence on
`qualification/sortable-macos-20261208`. During closeout, the original feature
branch advanced to `9be8874a83859fa2e001a3af2a09e73f0835ace6` by merging upstream
`704b5b85a1536385296a4ec264bd9444251c61ef`. That changes Base scrolling,
implementation code, and Cargo metadata. This plan's qualified-candidate
assumptions do not certify the new branch tip. Resolve an exact intended revision;
if adopting that merge or later changes, review and qualify the affected
boundaries first. Do not use the moving feature branch name as an acceptance pin.

Re-read current Fetcher authority, source, issues
[#167](https://github.com/zevarix/retro-fetcher/issues/167) and
[#169](https://github.com/zevarix/retro-fetcher/issues/169), and active work before
implementation. This document does not freeze those repositories or authorize an
upstream submission.

## Intended change

Adopt the qualified controlled component in the existing Settings arrangement.
The application retains source identity, grouping, availability, dirty state,
validation, Save, and persistence. Storage and Torrent Sharing behavior are
unchanged by the proposed reorder adoption.

Declare the bounded Fetcher work item before implementation. Expected files:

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
This candidate uses Kit/Base/Component `0.13.0` and Pre `0.3.16`.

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
and its scrollbar. Use the qualified ScrollBounce composition where the
surrounding scroll hierarchy requires it; do not create a competing viewport.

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

## Relationship to layout issue #169

The layout study is completed for owner comparison; it is no longer accurate to
describe all of #169 as deferred. Production choices and implementation remain
separate. Read its
[design notes](https://github.com/zevarix/retro-fetcher/blob/342a9a63caa8a1059dcd64a8077a6b8ec7c0ecca/docs/design/2026-12-08-layout-alternatives/DESIGN.md)
and
[native feasibility review](https://github.com/zevarix/retro-fetcher/blob/342a9a63caa8a1059dcd64a8077a6b8ec7c0ecca/docs/design/2026-12-08-layout-alternatives/contract-review.md).

Its Settings proposal uses Sources, Storage and Torrent Sharing tabs. Sortable
can be qualified in the current layout, then reused inside Sources. A later tab
implementation must preserve unsaved fields, validation, focus, per-panel scroll,
pending Storage review, shared preference Save, and the independent Storage
apply/progress/Stop flow. Dependency migration does not select Plan, Activity or
Browse alternatives on the owner's behalf.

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
