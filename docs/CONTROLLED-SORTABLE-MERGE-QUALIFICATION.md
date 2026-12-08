# Controlled Sortable — upstream merge qualification

## Disposition

The scoped Sortable checks pass on Windows and Intel macOS with both pinned
backends at `9be8874a83859fa2e001a3af2a09e73f0835ace6`. The merged candidate still
needs a Base correction or an explicit reviewed disposition before it is selected
for Retro Fetcher's dependency migration. Native macOS testing reproduced a nested
precise-wheel gesture defect: a zero start can select the wrong bounce owner, and
an outer page can remain stretched after the terminal packet is intercepted by
the inner list.

This is a bounded requalification of the upstream merge, not an unqualified native
pass or a rerun of every earlier acceptance case. No Sortable or Base production
source was changed during this work. The existing Windows and frozen macOS reports
remain evidence for their own exact revisions and documented scope.

The [bounded Base correction proposal](CONTROLLED-SORTABLE-BASE-CORRECTION.md)
defines the concrete next implementation and regression scope. The
[Fetcher integration plan](CONTROLLED-SORTABLE-FETCHER-INTEGRATION.md) reconciles
the newer approved layout design and preserves the migration gate.

## Exact source and evidence

| Item | Identity |
| --- | --- |
| Fork | `zevarix/gpui-kit` |
| Tested merge commit | `9be8874a83859fa2e001a3af2a09e73f0835ace6` |
| Tested tree | `7492fa184b38a0aa438150029fd9a671f95ca7e5` |
| Merge parents | `3e853367b0769b2ad06a81ed3a504b845f69d8bb` and upstream `704b5b85a1536385296a4ec264bd9444251c61ef` |
| Previously qualified implementation | `10760e621107ff9350b6345969fa892114ef22d3` |
| Frozen macOS evidence commit | `1acc060ec87ebc30186a1aa8ee34a59a56db3919` on `qualification/sortable-macos-20261208` |
| This evidence branch | `qualification/sortable-merge-20261208` |
| Backend pins | GPUI Pre `0.3.16`; GPUI Fast `0.1.22` |

The upstream merge changes 118 files, including Base, Component, Shell, and Cargo
files. The controlled Sortable implementation, Story, and focused tests are
unchanged by that merge. At the tested merge, comparison with its upstream parent shows the 21 Sortable
Component, Story, test, and documentation files;
it does not add a Base, Shell, manifest, or lockfile change.

The source builds and normal checks ran before the two temporary diagnostic test
targets were added. Those targets use public APIs and are archived under
[`diagnostics`](qa/sortable/merge-20261208/diagnostics). On Mac, they were removed from the
automatic Kit test-target directory after diagnosis. Their exact tested bytes are
preserved; they are not a production fix or an addition to the normal 28-test
Sortable target.

The final evidence commit adds documentation and evidence on top of the tested
merge. It also carries forward the previously published macOS evidence unchanged.
The executable hashes below bind runtime observations to the tested production
source, rather than to later documentation-only commit identities.

### Evidence manifests

| Manifest | SHA-256 |
| --- | --- |
| [macOS](qa/sortable/merge-20261208/macos/manifest.json) | `a4081a408326c976df6cd5bf9ce3fc4bfc3e07510cd420207b50bdeef04fa9f1` |
| [Windows](qa/sortable/merge-20261208/windows/windows-merge-9be8874a-manifest.json) | `f1838865ef68f9d87d44f3922f1ee865a345e04174f147dd2f8126466b18df7e` |

The manifests record exact commands, source and binary identities, log and receipt
hashes, native actions, focus/status/geometry observations, selected screenshots,
cleanup, and limits. Full action receipts and build logs remain with the isolated
machine artifacts. Public screenshots contain the Story fixture only.

## Environments and executable identities

| Platform | Environment | Pre executable SHA-256 | Fast executable SHA-256 |
| --- | --- | --- | --- |
| Intel Mac | macOS 15.8.3, build 24H241; x86_64 Core i7-8850H; 16 GiB; Xcode 16.3; Rust 1.100.1; 2× backing scale | `4b9295c6a1c90396d81ce94af0ecde8d607e377b9b31f13966e405c981dccb0c` | `d7285fa95f860ae3580f3b2a3c9f8728b765791012891b5f14a9006d03e3a1b7` |
| Windows | Windows 11 Pro build 26300; x86_64; Rust 1.100.0; 96 DPI | `8f972c4819a60271a9ffb733429cf29d33b7b9844e7365bfde98ac513c11eea4` | `3abc5eee7dfb2c2aedaa46ac65151b0379d9f023aa8dde902d4d204621ea6503` |

These are debug Story builds with `rust-embed/debug-embed` for portable SVG assets
and 21 verified repository theme files per backend. Mac bundles use local ad-hoc
signing for their isolated native identity; no Apple distribution certificate,
notarization, installed Fetcher replacement, or release was involved.

The Mac fixture used a separate working directory and application state for each
backend. Its normal window was 1280×850 logical pixels, after an initial Pre
1428×850 capture; compact testing used 1000×800. Windows used a 1280×1131 outer
window, with 1264×1123 client content, and a 1024×850 compact outer window, with
1008×842 client content. Both platforms exercised Default Light with normal text
and Default Dark with Large text.

## Automated verification

| Check | Mac Pre | Mac Fast | Windows Pre | Windows Fast |
| --- | ---: | ---: | ---: | ---: |
| Focused Sortable integration tests | 28 passed | 28 passed | 28 passed | 28 passed |
| Integration-target Clippy with `-D warnings` | Exit 0 | Exit 0 | Exit 0 | Exit 0 |
| Actual portable Story build | Exit 0 | Exit 0 | Exit 0 | Exit 0 |
| Additional public textarea refresh diagnostic | 1 passed | 1 passed | 1 passed | 1 passed |
| Additional nested bounce v4 diagnostic | 5 passed / 6 failed | 5 passed / 6 failed | Not run | Not run |
| Broader upstream Base scroll/bounce/wheel/edge sweep | Not run | Not run | 209 passed | 199 passed / 12 failed |

The 28-test results are four executions of the same focused suite, not 112
different tests. No complete integration-suite or whole-workspace rerun is claimed.
Clippy passed with warnings denied; Cargo's existing unused-manifest/profile
warnings remain in command output. These toolchain results do not establish a
separate minimum-Rust-version qualification.

Representative Mac commands, with exact complete command arrays and logs in the
manifest, were:

```sh
cargo +1.100.1 test -p gpui-kit --test integration --features test-support --locked sortable
cargo +1.100.1 clippy -p gpui-kit --test integration --features test-support --locked -- -D warnings
cargo +1.100.1 build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed --locked -j2

cargo +1.100.1 test -p gpui-kit --test integration --features gpui-fast,test-support --locked sortable
cargo +1.100.1 clippy -p gpui-kit --test integration --features gpui-fast,test-support --locked -- -D warnings
cargo +1.100.1 build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed,gpui-component-story/gpui-fast --locked -j2
```

Mac runs used a dedicated target, two build jobs, and disabled incremental and
development/test debug information. Windows used Rust 1.100.0 and its recorded
dedicated target. Its Fast integration commands explicitly disabled defaults and
selected `gpui-fast,component,assets,test-support`. No dependency resolution change
was made for either platform.

## Native Sortable results

The primary tester personally inspected meaningful Mac flat, grouped, drag,
cancellation, focus, bounce-control, and compact screenshots. The independent
Windows tester inspected its meaningful native states; the primary tester also
inspected selected Windows flat focus, nested cancellation, group commit, and
compact held/cleared screenshots. Screenshot interpretation used actual viewport
pixels and geometry, not an assumption that every accessibility node was visible.

| Behavior | Observed result |
| --- | --- |
| Acquired inner wheel gesture | The inner list scrolls to its end while the outer page stays fixed. Mac also exercises explicit native phase and momentum packets. |
| Fresh wheel at an inner boundary | The outer page scrolls, as intended by the newly merged upstream routing policy. A fresh reversal returns movement to the inner list. |
| Flat pointer edge move | Desktop alerts moves after Weekly summary with exactly one owner request. Windows additionally rechecks the upward move. |
| Whole-group edge move | Personal moves after Project; membership and child order remain intact. Mac releases over a child Inspect control to exercise interaction composition. |
| Distant keyboard movement, then Tab | The active move cancels, insertion presentation clears, and the focused row control is revealed. No additional owner request is emitted. |
| Nested keyboard cancellation | The nearest Sortable owner clears its active state and reveals the child control. Windows also rechecks Shift-Tab and an actual child-order commit. |
| Compact Dark/Large | Drag feedback and focus reveal remain usable. Mac focuses the revealed Personal Email digest checkbox and toggles it off and on with Space. |
| Pointer cancellation | The bounded Windows rerun verifies Escape without an extra move request; the frozen Mac report retains the broader prior cancellation evidence. |
| Application close | All four Story applications close normally with exit code 0. |

On Mac, the acquired gesture leaves `Apply moves` at y=300 while the flat list
reaches its end. A fresh −110-pixel gesture moves that outer control to y=190;
a fresh +80-pixel reversal changes only the inner list. After the flat drag
commit, a keyboard move back toward the first position followed by Tab focuses
`Enable Desktop alerts` visibly at y=566. The compact nested case focuses
`Enable Personal: Email digest` at y=461.5 and remains operable.

Representative retained images:

| State | Screenshot |
| --- | --- |
| Mac flat edge preview | [Fast final insertion feedback](qa/sortable/merge-20261208/macos/fast-017-flat-edge-preview.png) |
| Mac group edge preview | [Fast whole-group insertion feedback](qa/sortable/merge-20261208/macos/fast-030-group-edge-preview.png) |
| Mac nested cancellation | [Fast committed group and revealed focus](qa/sortable/merge-20261208/macos/fast-036-nested-focus-recovered.png) |
| Mac compact appearance | [Fast Dark/Large nested focus](qa/sortable/merge-20261208/macos/fast-066-compact-focus-recovered.png) |
| Windows flat focus | [Pre Tab recovery](qa/sortable/merge-20261208/windows/004-pre-flat-up-and-tab.png) |
| Windows group commit | [Fast Personal after Project](qa/sortable/merge-20261208/windows/015-fast-group-edge-commit.png) |
| Windows compact drag and recovery | [Held](qa/sortable/merge-20261208/windows/018-fast-compact-drag-close-dark-held.png), [cleared](qa/sortable/merge-20261208/windows/018-fast-compact-drag-close-dark-tab-cleared.png) |

## Confirmed Base finding

The upstream merge includes the new fresh-edge routing behavior from
[upstream PR #4441](https://github.com/longbridge/gpui-kit/pull/4441). Its intended
contract is reasonable: a new gesture at an inner boundary can reach an ancestor;
an area that has acquired movement keeps its gesture through release. The merged
private ownership and phase bookkeeping does not preserve that contract for all
zero-delta and repaint orderings.

The exact-source review identifies three related mechanisms: a claim from a
previous event can survive into the next dispatch, the eventual outer owner can
miss the physical Started phase, and an inner viewport can intercept Ended(0)
from an outer-acquired gesture. They form one P2 lifecycle/routing finding, rather
than six independent defects or a failure of the Sortable order model.

### Deterministic public-API reproduction

The archived
[`scroll_bounce_merge_probe.rs`](qa/sortable/merge-20261208/diagnostics/scroll_bounce_merge_probe.rs)
has SHA-256
`fe2b91c56420e29e6304c89f900a0982ed0de480c2f350d61003e1cadc97467b`.
Its 11 cases use only public Kit/Base/GPUI APIs, with explicit fresh frames through
`TestWindowExt::render_frame`. Both backends return five passing controls and six
failing phase/ownership cases on exact `9be8874a`.

| Sequence at the top of both areas | Result on both Mac backends |
| --- | --- |
| Nonzero Started and Moved | Correct outer stretch; inner follows its parent. |
| Zero Started, paint, then Moved | Neither area stretches; a second Moved remains ineffective. |
| Zero Started and Moved before paint | Wrong inner stretch; a second Moved continues that ownership. |
| Zero Started, paint, then nonzero Started | Correct outer stretch. |
| Zero Started and nonzero Started before paint | Wrong inner stretch; covers consecutive Started phases such as MayBegin/Began. |
| Outer-acquired gesture, Ended(0), 120 fresh frames over 1,920 ms | Outer remains stretched. |
| Inner-acquired release under the same clock/frame treatment | Inner returns to its original geometry while keeping the logical scroll offset. |

The diagnostic's early compile-only handle-lifetime errors were corrected before
the successful v2 and v4 runs; they were fixture errors, not product failures.
The earlier v2 results and hashes remain recorded. The new outer-routing oracle
belongs to PR #4441's behavior; this target is not described as an unchanged suite
that passed on the older parent.

### Actual native reproduction

The real Story composition reproduces the finding on both Pre and Fast. Precise
native packets are converted and their phases recorded before posting. The test
does not claim that a person physically operated the trackpad.

| Native sequence | Apply moves y | Desktop alerts y | Reset example y |
| --- | ---: | ---: | ---: |
| Baseline | 300 | 336 | 767.5 |
| Started(0), then Moved(+60), without a posting delay | 300 | 340.5 | 767.5 |
| Ended(0) releases the inner stretch | 300 | 336 | 767.5 |
| Fresh Started(+60) | 304.5 | 340.5 | 772 |
| Ended(0) while the pointer remains over the inner viewport | 304.5 | 340.5 | 772 |
| Later inspection | 304.5 | 340.5 | 772 |
| Ended(0) over the surrounding page body | 300 | 336 | 767.5 |

The page remains displaced more than 61 seconds after the terminal event on Pre
and more than 17 seconds on Fast. It recovers after the same zero terminal event
is delivered over the page body. This confirms an observable stuck stretch, beyond
an assertion affected only by test-frame caching. Compare the retained Pre
[zero-start result](qa/sortable/merge-20261208/macos/pre-046-zero-start-native-held.png)
and [nonzero-start control](qa/sortable/merge-20261208/macos/pre-050-nonzero-start-control-held.png).
The manifest preserves the corresponding before/after geometry and exact events.

An independent reviewer read both complete diagnostic logs, native Pre receipts
043–055, native Fast receipts 040–051, event conversion telemetry, and binary
identities. That receipt review is separate from the primary tester's pixel
inspection.

## Separate Fast Base test failures

The Windows Base sweep returned 209 passes on Pre and 199 passes / 12 failures on
Fast. The original failures remain in the evidence; they are not replaced by the
passing diagnostic result.

All eleven failed cases that exist at parent `3e853367` fail there as well in an
isolated comparison. A serial run of the twelve merged failures plus two new
fresh-wheel controls gives twelve failures and two passes. The newly added
`a_bouncing_textarea_keeps_its_gesture_and_hands_on_the_next` also fails individually.

A separate
[`textarea_scroll_bounce_refresh_probe.rs`](qa/sortable/merge-20261208/diagnostics/textarea_scroll_bounce_refresh_probe.rs)
preserves the public gesture/release assertions while explicitly refreshing each
frame. Its exact SHA-256 is
`baacbc0eed48530f5f8346290c2fd5c090b20c63453adf163091be34776c7792`.
It passes on both backends on both platforms. The textarea reaches logical offset
−920 and held stretch −27.925201, returns to zero stretch by frame 60, then leaves
its logical offset unchanged while a fresh gesture moves the outer page to −40
and −80.

These results support a retained-frame test-harness explanation for the textarea
assertion; they do not establish a fully green Fast Base suite. They also do not
displace the separate nested-owner finding, whose failure persists with explicit
fresh frames and in the real native application. An independent reviewer checked
the public textarea oracle and all four diagnostic logs and hashes.

## Isolation, cleanup, and preservation

Mac input was guarded by exact executable, process start, PID, and intended
foreground identity. The fixture used its own Story state. The installed Fetcher
preview received no activation, navigation, input, or replacement. After both
normal Story exits, all 24 protected paths matched their baseline byte size,
inode, mode, modification time, and SHA-256. The Fetcher process retained the same
PID, start time, and executable identity. The older qualification checkout
remained clean at `1acc060e`.

The Mac preservation-after receipt has SHA-256
`12bbb408b1175a2170ef2e0f267469e33e26e06236a5f670eeafe2f9b18bd59a`.
An independent reviewer compared its baseline reference, all 24 records, process
identity, and both normal exit records. The live in-memory Fetcher draft was
preserved by leaving that process untouched; no new export or interaction was
performed to re-measure it.

Windows readback confirms both Story processes gone, their normal exit codes 0,
the exact temporary task absent, the prior task still absent, and the owned relay
process/listener and tunnel sessions closed. Only the disposable transfer archive
was removed after source and destination hash verification; native evidence and
artifacts remain. The original source checkout remains clean at `3e853367`, the
new qualification checkout at `9be8874a`, and the existing Fetcher process remains
running. The separate diagnostic checkout retains its one identified test fixture.
See the [final Windows cleanup receipt](qa/sortable/merge-20261208/windows/windows-merge-9be8874a-cleanup.json),
SHA-256 `91a834dc262f7fb4f4844d26b4c148ea208c405a1107afa5265fdb18deb5c01f`.

One Mac capture contained an unrelated notification and is excluded from public
evidence; a clean replacement was inspected. A transport interruption during an
early drag was reconciled against the absent action receipt before continuing;
the intermediate capture is not presented as final-edge evidence.

## Review and next boundary

The independent source review found no additional Sortable-specific defect and
confirmed the Base finding. A second independent reviewer checked the bounded
correction proposal, including event-local claims, persistent holds, pending
start phases, phaseless mouse behavior, cancellation, and terminal deltas. The
proposal's reviewed SHA-256 is
`625b70a75c3498514da8520736767c3ab434eb8ce84c4b70aca474c45f10caef`.

Kit's current [AGENTS.md](../AGENTS.md) explicitly requires a user request before
modifying `gpui-base`. Investigation and reproducible public-API diagnostics are
complete; the proposed production correction awaits that specific Base-layer
authority. It is limited to private wheel ownership and phase bookkeeping and
meaningful regression coverage, with no Sortable redesign, physics change, public
state object, dependency update, or upstream submission.

The evidence documentation receives its own exact-commit self-review and
independent review before the qualification branch is pushed. That documentation
review does not turn the open Base finding into a passing implementation result.

Fetcher main was rechecked at `ee1786f3ac707a345b7932b436ca20f2b91989e3`.
PR #203 has merged the approved layout package, #169 is closed, and #204 owns the
planned native layout implementation. Its declared surface permits coordination
with the Sortable Settings migration. No Fetcher implementation, dependency pin,
lockfile, preference, or owning issue was modified by this qualification.

## Remaining limits

- Audible VoiceOver and other spoken screen-reader behavior remain unverified.
  Accessibility labels, actions, focus, and statuses are not evidence of spoken
  announcement timing or complete accessibility support.
- Native Linux, other DPI configurations, physical trackpad operation, and a
  separate minimum-Rust-version qualification remain outstanding.
- The existing gallery description still clips horizontally at compact width
  with Large text. Clipped controls can still report misleading offscreen
  accessibility flags. These broader observations were not absorbed into Sortable.
- Actual Retro Fetcher dependency migration, Settings integration, and acceptance
  remain future work after the exact candidate is selected and qualified.
- No upstream issue, comment, PR, release, notarized distribution, or publication
  beyond the authorized own-fork evidence branch is part of this work.
