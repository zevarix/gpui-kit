# Sortable native Windows qualification

Status: the scoped Windows Story checks passed through both pinned GPUI backends
on 2026-12-08. Final code revision: `10760e6`.

This report records real-window qualification of the controlled flat and grouped
Sortable candidate. It applies to the Story consumer and the exact revisions
listed below. Application integration, upstream acceptance, macOS native checks,
and audible screen-reader testing remain separate work.

## Tested environment and artifact identity

- Windows 11 Pro, x64, build 26300.
- Intel UHD Graphics 630; driver 31.0.101.2135.
- 96 DPI; wide client 1264 x 1092 and compact client 1008 x 842.
- Default light and dark themes; normal and Large gallery font settings.
- Rust 1.100.0; locked GPUI Pre 0.3.16 and GPUI Fast 0.1.22.
- Debug Story builds with embedded SVG assets and the repository theme files.

The first correction candidate was
`321265636d8eeb328d2041f4645ab72793f823ab`, tree
`4b82cec8d570f9ab837c8517d2ed84aef19ec91d`. Its Pre executable SHA-256 was
`F9E8D916789F1CC7B7194677677C659DFA2F534F9105EA7961EAC0E0932FD53F`;
Fast was
`47D1E18C4102CC57E2193230D3B7554F667BEDF40F5418CA25616C8FECBCD981`.
That revision passed the wheel and flat-focus corrections, then exposed the
nested refresh defect described below.

The final correction was tested at commit
`10760e621107ff9350b6345969fa892114ef22d3`, tree
`01bbe601b82fea255cf6fdbd1f62fc9b8777cd0f`.

| Final artifact | SHA-256 |
| --- | --- |
| Pre executable | `D946D639513C3A98BF5D19D848B3C7541C1F6946B5AC5755C52C793DBBA5BE68` |
| Fast executable | `12BB729B0E2A6F909B85FC36C406C51D987E71ACD616C0E93F39D9A8E4490CDC` |
| Transfer archive | `9153AA29E86157D5ECF89D44FC5318D681A755632B1A72E1FF996530323BFDFA` |

The [sanitized evidence manifest](qa/sortable/native-windows-20261208.json)
records build identity, validation log hashes, exact final native inputs,
focus/status observations, ordered handle names, screenshot hashes, and cleanup.
The documentation commit carrying this report does not change the tested Rust
source.

Each build was made from a clean, fixed source revision. Executables and theme
files were hashed before transfer and verified again on the native test host.
The native recorder checked the selected executable, process identity, and owned
window before input. Screenshots contain only the synthetic Story client.

## Defects found through native testing

### Inner wheel input was claimed by the outer page

The original Story combined a raw tracked inner scroll area with the gallery's
ScrollBounce-based outer viewport. Wheel input over the list did not scroll its
rows. Both flat and grouped examples reproduced this through both backends.

The examples now compose the existing public ScrollBounce with the **same**
explicit handle used by track_scroll, Sortable, and the scrollbar. The outer
fixed-size wrapper retains scrollbar placement. No Base changes or additional
scroll handle were introduced. The paired English and Chinese examples document
this composition.

The corrected native checks scrolled the flat viewport down 128 pixels and back.
The grouped viewport moved 156 pixels, bringing Team controls into view. The
surrounding page and controls stayed fixed during these inner wheel actions.

### Tab moved focus into a row that remained clipped

Keyboard reordering can reveal a destination far from its source. Cancelling with
Tab previously left the newly focused row control above the viewport.

The component now follows the actual focus destination after cancellation. It
uses retained row focus handles and routes a private reveal action to the
nearest Sortable owner. Moving focus outside the container leaves that
container's scroll position alone. The reveal remains a one-shot operation.

Native tests checked Tab into Enable Email, Shift-Tab into Inspect Desktop, and
Shift-Tab out of the list. The first two revealed the focused row; the outside
case retained the scrolled position. These behaviors passed on both backends at
the first correction revision.

### Nested cancellation left stale presentation and status

In a nested child list, Tab correctly moved focus and cancelled the model
gesture, but the old active handle, insertion line, and accessibility status
could remain visible. The issue persisted after more than two seconds on both
backends. Invoking the same handle again started a fresh gesture at its original
position and emitted no move request, distinguishing stale rendering from an
uncancelled model gesture.

Cancellation stays synchronous. The owning handle's blur listener defers a
single window refresh until after GPUI's focus-listener phase. In both locked
backends, that phase runs after painting; notifying the entity there did not
schedule the replacement frame. The deferred callback only refreshes the
surviving window: it does not retain interaction state or mutate a later gesture.

The focused regression drains earlier notifications and dispatches native Tab
events without a helper-forced repaint. Against the unchanged first correction,
actual focus moved correctly but the stale insertion-marker assertion failed.
With the correction, the regression passes and both native backends clear the
active handle, insertion line, and old status after Tab or Shift-Tab. The new
status reads "Reordering cancelled." Neither cancellation submits a move.

### Portable debug assets

The native binaries were built with `rust-embed/debug-embed` so that SVG grips and
toolbar assets were available away from the build checkout. Themes were copied
and independently verified. This packaging step changed neither product source
nor dependency manifests.

## Native interaction evidence

The operator inspected actual screenshots alongside native accessibility focus,
labels, control state, and Story request/order text. Input included physical
pointer down/move/up, wheel events, ordinary keyboard navigation, and UI
Automation Invoke/Toggle on visibly reachable controls.

| Behavior | Final Pre steps | Final Fast steps | Result |
| --- | --- | --- | --- |
| Inner flat wheel down/up; outer page stationary | 067 | 075 | Passed |
| Tab reveals actual focused row and cancels | 067 | 075 | Passed |
| Nested Shift-Tab reveals the previous row control | 065 | 073 | Passed |
| Focus outside list preserves scroll offset | 068 | 076 | Passed |
| Held downward edge drag; one applied request | 068, 070 | 076, 078 | Passed |
| Upward physical edge drag; retained source focus | 070 | 078 | Passed |
| Owner ignores move; order unchanged; source revealed | 068 | 076 | Passed |
| Escape cancels without another owner request | 068 | 076 | Passed |
| Grouped wheel scroll; outer page stationary | 063 | 071 | Passed |
| Child pointer move affects only its group | 066 | 074 | Passed |
| Fixed-first policy rejects invalid destination | 066 | 074 | Passed |
| Whole-group edge drag preserves children and requests once | 066 | 074 | Passed |
| Child keyboard commit affects only its group | 065 | 073 | Passed |
| Nested Tab clears stale marker, styling, and status | 064 | 072 | Passed |
| Nested Shift-Tab clears stale marker, styling, and status | 065 | 073 | Passed |
| Large font, compact window, dark drag feedback | 069, 070 | 077, 078 | Passed |
| Normal application close | 070 | 078 | Exit 0 on both |

Numbers identify retained native step receipts. Final steps 063-078 are summarized
in the evidence manifest with exact input, timestamps, binary hashes, focused
controls, statuses, ordered handles, and screenshot hashes. The earlier
`3212656` run found the nested presentation defect (Pre 044/045, Fast 056/062);
those observations are not counted as final passes. Flat previous-row Shift-Tab
also passed at that earlier revision (Pre 040, Fast 052); the final run repeated
the harder nested previous-row case.
A harness command with an unsupported key spelling was rejected at step 038;
step 039 contains the corrected execution. It is not recorded as a product test
failure or a pass.

## Automated validation and independent review

At the first correction revision, 27 focused Sortable integration tests passed
through each backend. Clippy passed for the affected Kit integration target with
warnings denied, and both actual Story executables built successfully. Formatting
and whitespace checks passed for the changed files. Independent review was bound
to the committed source bytes.

Final validation used Rust 1.100.0 with locked dependencies:

| Gate | Final result |
| --- | --- |
| New nested-focus regression against unchanged `3212656` Component | Expected failure, exit 101 |
| Pre focused Sortable integration tests | 28 passed, exit 0 |
| Fast focused Sortable integration tests | 28 passed, exit 0 |
| Pre and Fast Kit integration-target Clippy, `-- -D warnings` | Both exit 0 |
| Scoped `rustfmt --check` and `git diff --check` | Both exit 0 |
| Actual portable Story builds | Both exit 0 |
| Independent source review | No findings; bound to committed `10760e6` and tree above |
| Final native retest and normal close | Both passed the cases in the table |

The Pre test run preceded only a final blank-line separator in the test file;
production code was identical to the final commit. Fast tests, both Clippy runs,
formatting, and native builds used the final frozen source bytes. Known Cargo
manifest/profile warnings remained; successful Clippy is not a claim that every
Cargo invocation printed no warnings.

Earlier full Component/Kit suite totals belong to their recorded earlier
revision. They are not presented as rerun on this native correction.

### Reproduce the portable native builds

Default backend:

```sh
cargo +1.100.0 build -p gpui-component-story -p gpui-kit-assets \
  --no-default-features --features rust-embed/debug-embed --locked -j2
```

Fast backend:

```sh
cargo +1.100.0 build -p gpui-component-story -p gpui-kit-assets \
  --no-default-features \
  --features rust-embed/debug-embed,gpui-component-story/gpui-fast \
  --locked -j2
```

Keep each backend's executable separate. Place the repository's themes directory
beside each portable executable, launch the Story gallery, and open Sortable.
Use the explicit constrained viewports for wheel and edge-scroll checks.

## Representative screenshots

These are unedited client captures from the final binaries. The full manifest
records their SHA-256 values.

### Nested Tab cancellation: Pre

The Team Email control is focused and visible; the reorder marker is cleared.

![Pre nested Tab cancellation](qa/sortable/064-final-pre-nested-tab.png)

### Flat focus recovery: Pre

Tab reaches the Email row control and reveals its row after cancelling a
destination at the other end of the list.

![Pre flat focus recovery](qa/sortable/067-final-pre-flat-wheel-focus.png)

### Whole-group move: Fast

The Personal group has moved after Project; its previously reordered children
remain attached.

![Fast whole-group move](qa/sortable/074-final-fast-grouped-pointer.png)

### Held edge drag: Fast, compact dark layout

The insertion line reaches the last gap while the pointer remains held. Subsequent
frames in step 078 confirm one accepted move down and one accepted move back up.

![Fast dark edge drag](qa/sortable/078-final-fast-dark-drag-close-edge.png)

## Test resource cleanup

Both final Story processes closed through the normal window-close path with exit
code 0. The temporary on-demand native test task was removed after verifying its
exact action and limited interactive principal. No owned Story process remained;
the test artifacts and evidence were preserved.

## Limits and follow-up

- These are Windows Story observations at 96 DPI. Native macOS, Linux, other DPI
  settings, and audible screen-reader output were not qualified here.
- UI Automation label/focus/status inspection is not a claim about spoken
  announcement timing or complete accessibility support.
- The existing gallery header description clips horizontally at the compact
  width with Large text. The Sortable controls and its wrapped explanatory
  content remained usable in the inspected layouts.
- UI Automation can report clipped rows with `IsOffscreen=false`; visibility
  was assessed from the actual viewport and pixels. Offscreen invocation and
  accessibility-tree clipping remain separate upstream concerns.
- The component is for bounded vertical lists and grouped composition.
  Cross-list transfers, virtualization, and arbitrary tree reparenting are
  outside this candidate.
- Row reveal uses measured row bounds. It does not promise exact descendant
  visibility for an arbitrary row taller than its viewport or general
  ancestor-scroll chaining.
- No downstream application integration, upstream submission, merge, release,
  or CI success is established by this report.

## Related upstream reports

The native clipping observations should be reconciled with existing work before
submitting another issue:

- [Zed #66730](https://github.com/zed-industries/zed/issues/66730) is open and
  describes accessibility nodes for elements wholly clipped from a viewport.
- [GPUI Kit #3658](https://github.com/longbridge/gpui-kit/issues/3658) describes
  activation at a scrolled-out node's recorded position. It was closed for
  inactivity, with an invitation to reopen with a patch and regression tests.
- [AccessKit #848](https://github.com/AccessKit/accesskit/issues/848) is open and
  concerns hit testing that ignores `clips_children`. That is a related but
  distinct path from GPUI's activation fallback.

These links record existing reports checked on 2026-12-08. No issue, comment,
or PR was submitted as part of this qualification. AccessKit's issue-first
contribution process still applies.
