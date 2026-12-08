# Base wheel lifecycle correction — qualification

**Disposition: the recorded Mac and Windows automated and native qualification is complete, with inherited failures preserved below. The focused five-file branch is pushed. Contributor/person review, upstream submission and upstream acceptance remain separate.** Historical negatives, development passes, exact-commit results and native observations retain their own source identities.

## Candidate binding

| Purpose | Commit and tree | State |
|---|---|---|
| Frozen combined Story candidate | [`4c0c3269c40626be283f8c1a053d2c2325621484`](https://github.com/zevarix/gpui-kit/commit/4c0c3269c40626be283f8c1a053d2c2325621484); tree `aa130edb55c94b017fa6f3d8bf0ac284e8cf4ac9` | Pushed; parent `ae432fd77c47a1fe9013531390aa34379b997b50`. Includes the existing Sortable Story fixture. Exact-commit Mac and Windows scoped automation and native acceptance complete. |
| Frozen focused contribution | `fix/base-wheel-lifecycle-20261208` at `c35e463cc60ac8dd760e5a145c37bd23950191d9`; tree `0afda5b337bac1dbb5b5405c0ac8087e8603b239` | Pushed and independently read back by the qualification owner; clean source receipt. Parent is upstream `4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3`. Five Base files match the combined candidate byte for byte. Direct Mac regression and production-library Clippy checks completed on both backends. |
| Completed pre-commit development run | `ae432fd7` plus diff SHA256 `a062c38ca2294f2dae4e9ef0761a2e05fd8c76486fb858280af86d79bad3d284` | Shared release mechanism; 26 rendered tests passed on each Mac backend. Its five source hashes match both frozen heads. These are development executions, not final pipeline or native results. |
| Unchanged production baseline | `4d9c441198367a5b138fb046ab587cc1523a3ec7` | The preserved 21-test fixture set and existing scroll sweep completed against unchanged production. Baseline results are not candidate passes. |

The frozen combined and focused receipts, and the completed shared-release development receipt, contain identical SHA256 values for all five Base files. This establishes an exact source connection without changing when or where a run occurred. A Story build from the combined branch must not be described as a build from the focused branch. Earlier `eff2a78c`, `ae432fd7`, and `ded9eb2f` remain superseded historical heads.

| Shared Base file | SHA256 in the two frozen receipts and the development run |
|---|---|
| `crates/base/src/scroll_bounce.rs` | `455e6e850c2964fe5619f62df816fa83391d60b9fc2e0bd2bbbdfc9ba7ef85d2` |
| `crates/base/src/overscroll.rs` | `ad0c68cc406b7fc1b29466ce635ed661ab0c36cdda90bddbfd49f2fdd0236aaf` |
| `crates/base/src/input/base/element.rs` | `c5c76d523153af31a507ed876941f3091a5d7b9a2654a56938144c6c60b3b7fd` |
| `crates/base/src/input/base/state.rs` | `b431552d2bcd466a12484f8cca0a0f91337d0ec7d9e88c277030c22db49e756c` |
| `crates/base/src/virtual_list.rs` | `271e42de086d7c81a38bef79be526107c47d4e3e472af48a575e22bbb9be9f11` |

GitHub readback independently confirms the pushed combined commit and its final correction. The two local receipts record the tree and parent identities above. The focused [commit](https://github.com/zevarix/gpui-kit/commit/c35e463cc60ac8dd760e5a145c37bd23950191d9) and [five-file comparison](https://github.com/zevarix/gpui-kit/compare/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3...c35e463cc60ac8dd760e5a145c37bd23950191d9) are public in the fork. Its extraction contains exactly five Base files and no Sortable, documentation, or dependency changes.

## Correction and scope

The private Base routing now distinguishes a pending physical start, an event's claim, and an acquired gesture. A weak interruption token lets a fresh start retire the previous owner even when an earlier sibling stops Capture before that owner's listener runs. The former owner consumes the recorded interruption before claiming or painting, including returning a visibly stretched edge. The weak token does not retain the view.

The final mechanism records a physical phase and its observed time on that same weak gesture signal, replacing the intermediate Input-local pending state. It covers an inline token consuming Bubble, release over another viewport, and release over unclaimed space inside the same window. The acquired owner retains priority until the actual consumer applies the original packet. That consumer clears the queued signal and applies the delta once; a skipped owner finishes only the zero-movement phase on prepaint or its next nonterminal packet.

A real Ended or Cancelled phase supersedes a queued zero-Moved rest signal. A rest signal cannot conceal an actual release, and the bounded momentum timestamp is refreshed only when the queued phase really ends dragging. These rules preserve resting-touch cancellation without turning an acquired gesture's zero rest into a release.

Pending-start delivery, release priority, Input padding fallback, token Bubble interruption, terminal movement, and same-handle VirtualList composition retain focused regression coverage. Input applies horizontal movement once even when its vertical elastic edge consumes the entire vertical remainder.

The correction changes Base only. Public signatures, GPUI platform translation, dependencies, and spring parameters remain unchanged. The existing limitation for plain ancestors outside the claim protocol is not expanded into general scroll chaining.

## Evidence history and disposition

| Stage | Exact source binding | Observation | Disposition |
|---|---|---|---|
| Original merge qualification | `9be8874a83859fa2e001a3af2a09e73f0835ace6` | Existing Windows/Mac Sortable evidence and the original nested-wheel defect remain in the prior report and manifests. | Preserve unchanged. They do not qualify this later Base correction. |
| First correction | `eff2a78c7ca6bc08d2190fd1f01314a433539c23`, tree `7786eb369a4ded73824877f0706b61a090991b73` | The new-child public test failed on Pre: the old ancestor moved to −20 where −10 was expected after the child's hold expired. Earlier scoped test passes did not catch this. | Superseded; not approved. |
| Observer-only correction | `eff2a78c` plus preserved diff `84c9c39f46d73783ab53099d116bfd7898e3c0045bfd0bd2712b3f374add2f6a` | The original new-child diagnostic passed on both backends in the earlier development run. The subsequent exact sibling-negative snapshot failed both sibling cases on Pre. | Insufficient: a later former owner can miss the earlier sibling's Capture-consumed start. |
| Weak-token public diagnostics | Development source preceding the final commit; `lease-probes-status.json` records the commands and log hashes, but no complete working-tree diff identity | Both backends passed all 15 unique public cases. The four targets executed 26 tests because the new-start target also repeats the 11 v4 tests. | Development evidence only; do not retroactively bind these passes to the final commit. |
| Permanent development regressions | `eff2a78c` plus diff `2c5c7e1d872fc398f0141ecb3da3451db5422ad21c98f852abd969af094e9ed0`; five source hashes in its status receipt | Each backend passed 13 general and 2 sibling tests. Input passed 5 of 6; its new page-interruption test failed its initial stretch precondition. | Fixture fault diagnosed independently; retain the failed receipts. |
| Corrected committed fixtures | Combined `ae432fd7`; focused `ded9eb2f` | Input begins 20 px inside its bottom edge, so Started(−30) acquires it, consumes 20 px, and stretches the remaining 10 px before testing interruption. The unused test import was removed. | Both heads subsequently superseded by the Input terminal finding. |
| Input terminal negative | Exact `ae432fd7` production plus test-only diff `d37a317138d3998edfe3e8c73710e4d8b135f3b1677bd488884fcedad6bf5161` | In the first Ended(0) row, a real inline token consumed Bubble; after 300 ms a later wheel left the parent at −40 instead of moving it to −30. | Confirmed on Pre. The first assertion stopped execution; do not claim the other matrix rows ran or failed. |
| Input-local pending-terminal development correction | `ae432fd7` plus diff `7f247b765308a5e8ea9ea9303c7d77195d3953fa41e93ebdcae3c96a9ce8ec0b` | 23 tests passed on each Mac backend, including the two Input terminal matrices. | Completed development evidence; superseded by the shared mechanism after the ordinary page-body release negative. |
| Ordinary page-body release negative | `ae432fd7` plus diff `99b5a3ed9a2d764447c134a9e629b875305606a703485737f601a52d630bbdd3` | Both Pre tests failed their first Ended(0) row: exact-boundary ownership left the parent at 0 instead of −10; visible stretch left the inner viewport at 99.5 instead of 100 after refreshed frames. | 0 passed / 2 failed. Later Cancelled rows did not execute; this was the original page-body fixture, before the unclaimed-space extension. |
| Shared-release development correction | `ae432fd7` plus diff `a062c38ca2294f2dae4e9ef0761a2e05fd8c76486fb858280af86d79bad3d284` | Each Mac backend passed 15 general, 8 Input, and 3 sibling tests, including all new page-body, unclaimed-window, and queued-rest/terminal rows. | Completed development execution. Five file hashes match the frozen heads; final pipeline and native acceptance remain separate. |
| Frozen correction | Combined `4c0c3269`; focused `c35e463c` | Combined Mac automated receipt completed with scoped passes and attributed existing failures; focused Base-only checks separately completed. All corresponding logs are archived and hash-verified. | Bounded native acceptance complete on Mac and Windows; contributor/person review and upstream submission remain separate. |

In the observer-only sibling negative, the visible case remained at viewport y=99.5 instead of 100 after 1,920 ms of refreshed frames. The exact-boundary case later stretched the child while the parent remained at 0 instead of scrolling to −10. With the weak token, both public cases returned the later viewport to y=100 and then moved the parent to −10, leaving the earlier/later logical offsets at −20/−300.

The earlier failed Input setup put the Input exactly at its bottom and then sent a fresh outward start while the parent had room. Selecting the parent was intended behavior, so that initial-stretch assertion did not establish a production defect. The later inline-token terminal failure is a separate, valid ownership regression.

## Preserved baseline evidence

The 21-test fixture set frozen for `ae432fd7` was appended to unchanged production `4d9c4411`, with test-only diff SHA256 `1bbc8bbd2a8fb8b7c79846e4320e1e9183dd71dbd0132af3a1e9190c73ba3710`. The complete [baseline receipt](qa/base-wheel/20261208/baseline-regressions-status.json) records the exact commands and log hashes. Each macOS backend produced:

| Preserved fixture module | Passed | Failed |
|---|---:|---:|
| General lifecycle | 5 | 8 |
| Input boundaries | 2 | 4 |
| Sibling interruption | 1 | 1 |
| Total | 8 | 13 |

These results show both negative regressions and preservation controls. The two later token-terminal tests were not part of that baseline set. Preserve these completed receipts; no second baseline sweep is required for this report. A failing matrix row does not establish outcomes for subsequent unexecuted rows.

The existing scroll sweep excluded all three new modules. Against unchanged `4d9c4411`, Pre passed 189 tests with no failures; Fast passed 180 and failed 11. The manifest lists the exact 11 failure names, matching earlier Fast observations. The final runner permits old failures to resolve, rejects any new failure name or unexplained nonzero exit, and records both resolved names and the exact-match flag. Report retained failures explicitly; this is not a claim that the full Base suite is green.

## Frozen source inventory

These are source inventories, not final exact-commit passing totals. Superseded `ae432fd7` contained 21 macOS / 20 Windows entrypoints. The frozen source adds two Input, two general, and one sibling entrypoint:

| Permanent module | macOS | Windows |
|---|---:|---:|
| General lifecycle | 15 | 14 |
| Input boundaries | 8 | 8 |
| Sibling interruption | 3 | 3 |
| Total | 26 | 25 |

The platform difference is the macOS-specific resting-cancellation/phaseless-mouse test. Matrix rows within a test are not separate test functions; a failed row prevents later rows in that test from executing.

The public diagnostic inventory contains 15 unique cases: 11 v4 nested cases, one refresh-safe textarea case, one fresh-child case, and two sibling cases. Avoid adding duplicated target totals together.

The two new Input tests cover ownership after a token-intercepted terminal and visible release through prepaint without further wheel input. The two general tests extend that distinction to page-body and unclaimed-window releases. The new sibling test queues zero rest and a true terminal before repaint, without a fresh start, to prove that real release takes precedence. Independent review found no source or geometry-oracle issue in the two extended snippets; their exact hashes are recorded in the manifest.

All 26 Mac entrypoints passed in both the completed shared-release development run and the exact-commit automated receipt below. Windows separately passed all 25 applicable entrypoints per backend; its final evidence is incorporated below.

## Completed Mac automated qualification

The [complete exact-commit receipt](qa/base-wheel/20261208/mac-final-status-4c0c326.json), SHA256 `3c77df7a442b539546532a9190b36cbb32a4d5d39d6521e341a19db011672bb2`, binds the run to `4c0c3269` / tree `aa130edb` and the five source hashes above. Its completed status and all 24 final logs are archived in this bundle. Every local log hash and test-result summary matches the receipt. A separate [independent automation review](qa/base-wheel/20261208/independent-mac-final-automation-review-4c0c326.json) verified the source identity, remote bytes, result summaries, and resumed-runner handling before archival.

The run used Rust `1.100.1` on Intel `x86_64-apple-darwin`, macOS `15.8.3` build `24H241`, and locked dependencies. It finished at `2026-12-08T20:30:37.417404+00:00`.

| Exact combined-candidate check | GPUI Pre | GPUI Fast |
|---|---|---|
| New rendered Base regressions | 26 passed: 15 general, 8 Input, 3 sibling | Same 26 passed |
| Distinct public diagnostic cases | 15 passed: 11 v4, 2 sibling, 1 textarea, 1 separately filtered fresh-start case | Same 15 passed |
| Sortable integration tests | 28 passed | 28 passed |
| Production Base library Clippy, `--lib`, warnings denied | Exit 0 | Exit 0 |
| Kit integration-target Clippy, warnings denied | Exit 0 | Exit 0 |
| Existing Base scroll sweep, new modules excluded | 189 passed, 0 failed | 180 passed, the same 11 baseline failures; no new or resolved names |
| Broader Base Clippy, `--lib --tests`, warnings denied | Raw exit 101: 3 baseline diagnostics, no new diagnostics | Raw exit 101: 4 baseline diagnostics, no new diagnostics |
| Story build with embedded SVG assets | Exit 0; packaged | Exit 0; packaged |

Scoped formatting and whitespace checks also exited 0. The final fresh-start public target filtered out its 11 duplicated v4 cases, so this run executed 15 distinct public cases per backend without inflating the total. These are scoped checks, not a full Base-suite or whole-workspace CI pass. Successful `-D warnings` Clippy commands are not a claim that every log is warning-free: Cargo manifest/profile warnings remain, and the unchanged temporary sibling public probe reports an unused `Pixels` import.

### Test-Clippy attribution and CI scope

The broad `--lib --tests` commands remain failed raw diagnostics. The resumed qualification preserved their exit codes and compared diagnostic fingerprints against unchanged production. It required the production-library and integration-target Clippy commands to pass without suppression. The existing `clippy::redundant_clone` expressions are:

| Existing test location | Diagnostic expression | Backend |
|---|---|---|
| `resizable/resize_handle.rs:1098`, `resize_handle_focus_guard_respects_top_hitbox_and_adjacent_controls` | `workbench_focus.clone()` | Pre and Fast |
| `text/inline.rs:2349`, `dragging_across_a_row_selects_its_first_character` | `text[range.clone()]` | Pre and Fast |
| `virtual_list.rs:983` on baseline / `:984` on candidate, `scroll_to_bottom_lands_on_the_last_item_drawn_next` | `scroll_handle.clone()` | Pre and Fast |
| `resizable/mod.rs:947`, `redrawing_panels_where_they_were_leaves_their_readers_retained` | `state.clone()` | Fast-only test |

All four expressions were independently read in [baseline source](https://github.com/zevarix/gpui-kit/tree/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/crates/base/src). The [baseline Clippy receipt](qa/base-wheel/20261208/baseline-clippy-status.json) binds the raw failed runs to unchanged `4d9c4411` production and the preserved fixture diff. Both baseline lint logs are archived and hash-verified: `ac74e8c5994b648cbe3ba7435679368fed46de330429baa05fda9ca0df286e2f` (Pre), `9fab72726a5b8ef6e7f656c12612117da1b0c8312a342f3b81eef4810218de6f` (Fast). Their diagnostic blocks agree with the candidate logs; the VirtualList line-number shift does not change the expression. No lint suppression or unrelated cleanup was added.

The [resumed runner](qa/base-wheel/20261208/qualify-resume.py), SHA256 `1cc50d6fa1c63bcf3d0224a5767880e55afe4966045e5882e98782c0f245132b`, preserves the [initial failed-attempt receipt](qa/base-wheel/20261208/final-attempt-1-status.json), SHA256 `62124882429af7e90a4f7223c2a8a9ac144fd335ec60ddf385a61369fb1e509f`. It retains raw exit 101 and rejects new or unexplained diagnostics; ordinary hard-gate steps must still exit 0. It did not relabel the broad Clippy commands as passing.

The upstream [native Lint job at `4a82e129`](https://github.com/zevarix/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/.github/workflows/ci.yml) uses `cargo clippy --workspace --exclude gpui-shell --exclude webview --locked -- --deny warnings`, without `--tests` or `--all-targets`. Thus the broad Base test-target diagnostic is not the same command as that upstream job. Our scoped production pass also does not establish a whole-workspace CI pass. The job supplies no native toolchain version; the [setup action](https://github.com/actions-rust-lang/setup-rust-toolchain/blob/166cdcfd11aee3cb47222f9ddb555ce30ddb9659/action.yml) prefers a repository toolchain file and otherwise defaults to stable. Do not infer that an upstream run used this qualification's Rust `1.100.1`.

### Built artifacts and native identity

The exact receipt records these packaged executable hashes:

| Backend | Executable SHA256 | Bytes |
|---|---|---:|
| Pre | `49016be93c328c0be60935ca69ccee598ee2eb18a911ec69e34796c42ffc30e3` | 230,876,640 |
| Fast | `6bfb8ccb5a0f0cf72d4d961e95f1a1278a09f856528eb4115eaaf2591592feff` | 243,063,136 |

The build commands use `rust-embed/debug-embed`; repository theme hashes and local ad-hoc test-bundle packaging are recorded in the receipt. The Pre launcher checked its executable hash before starting the isolated Story; a separate read-only rehash during native review matched the Pre hash and size above. Its launch receipt names `4c0c3269` and the same process identity as all Pre wheel-step inspections. A successful build and packaging alone do not establish native interaction, audible accessibility, or clean shutdown.

## Completed Mac native acceptance

### Wheel lifecycle on both native backends

The [sanitized Pre wheel review](qa/base-wheel/20261208/mac-native-pre-wheel-review.json) records the original hashes of completed steps `001`–`020`, selected before/after geometry, the source and binary binding, and three owned-window crops. It excludes full-desktop captures and private preservation records. All 15 coordinate assertions match, and both the root reviewer and this evidence reviewer personally inspected the [initial](qa/base-wheel/20261208/mac-native/pre-003-wide-initial-window.png), [held outer stretch](qa/base-wheel/20261208/mac-native/pre-008-outer-acquired-held-window.png), and [settled](qa/base-wheel/20261208/mac-native/pre-020-native-wheel-settled-window.png) images.

The markers below are accessibility top-left screen coordinates in points. “Outer” is the **Apply moves** control; “flat” is **Reorder Desktop alerts**. At rest, their y coordinates are 300 and 336. Equal displacement preserves their 36-point separation and identifies outer presentation movement. Movement of only the flat marker identifies scrolling inside the child.

| Native sequence and receipts | Observed y coordinates: outer / flat | Result |
|---|---|---|
| Phaseless wheel −120, then +120 over the flat viewport; `005`–`006` | `300 / 336` → `300 / 216` → `300 / 336` | Child scrolls and reverses; surrounding page stays fixed. |
| Started(0), Moved(+60); `007`–`008` | `300 / 336` → `304.5 / 340.5`, retained in the held screenshot | Parent acquires the outward gesture; child does not stretch independently. |
| Ended(0), pointer still over child; `009`–`010` | `304.5 / 340.5` → `300 / 336`, stable in the next inspection | The acquired parent releases through the inner viewport. |
| Reacquire parent, move pointer to header `(700, 180)`, Ended(0); `011`–`014` | Held `304.5 / 340.5` persists during pointer movement, then returns to `300 / 336` | Release outside the scroll owner restores the page. |
| Reacquire parent, then fresh child Started(0), Moved(−60); `016`–`017` | `304.5 / 340.5` → `300 / 276` | Fresh child gesture retires the old outer stretch and scrolls the child 60 points. |
| Ended(−20); `018` | `300 / 276` → `300 / 256` | Final movement is applied exactly once. |
| Phaseless +80, then settled capture; `019`–`020` | `300 / 256` → `300 / 336`, stable in the screenshot | Child returns to its original position with no drag presentation or move request. |

The seven phase-bearing actions posted 11 native packets. The helper constructs pixel-unit `CGEvent`s, records their `NSEvent(cgEvent:)` readback, and then posts the original events at `cghidEventTap` after checking the exact foreground app. Recorded CG phases `1`, `2`, and `4` become NS phases `1` (Began), `4` (Changed), and `8` (Ended). Every sequenced packet reports `hasPreciseScrollingDeltas=true`, unchanged y delta, zero momentum phase, and zero requested interpacket delay. This is the native packet construction/readback boundary; it is not a trace captured inside GPUI, and zero delay does not prove that no paint occurred between packets.

The [final native review](qa/base-wheel/20261208/mac-native-final-review.json) independently records the same wheel coordinates and packet behavior on Fast. Both packaged executable hashes were independently recomputed and match their launch identities and build receipts. Native input was posted through macOS; this does not qualify physical trackpad behavior or provide an event trace captured inside GPUI.

### Sortable and compact presentation

The [Pre interaction review](qa/base-wheel/20261208/mac-native-pre-interaction-review.json) and final Fast review preserve the order, focus and status observations below.

| Interaction | Verified outcome on both backends |
|---|---|
| Flat pointer drag held at the bottom edge | Auto-scroll reaches the last destination; drop moves Desktop alerts after Weekly summary, request 1. |
| Flat keyboard Escape and commit | Space/Up/Escape cancels without changing order; Space/Up/Enter commits Desktop alerts before Weekly summary, request 2. |
| Flat provisional movement followed by Tab | Cancellation preserves order, focuses Enable Desktop alerts and reveals the focused row. |
| Whole-group pointer edge drag | Group order becomes Team, Project, Personal; child membership and order are preserved. |
| Nested Tab and Shift-Tab cancellation | No child move commits. Tab reaches the same row's checkbox; Shift-Tab reaches the previous row's Inspect control. Active reordering presentation clears. |
| Child keyboard commit | Status is “Applied in Personal: Email digest after Mobile push (request 2)”. |
| Compact dark view with Large text | 36-point rows; edge drag commits request 1. Tab then cancels provisional movement without another request and reveals the focused control. |

Selected archived images show [flat edge dragging](qa/base-wheel/20261208/mac-native/pre-024-flat-held-at-bottom-window.png), [Tab reveal](qa/base-wheel/20261208/mac-native/pre-032-flat-tab-revealed-window.png) and [group edge dragging](qa/base-wheel/20261208/mac-native/pre-039-group-held-at-bottom-window.png). The primary agent inspected the recorded meaningful owned-window captures on both backends. Fast crop hashes and retained-host locations are recorded in the final native review; those Fast images are not represented as copied into this bundle.

Full-resolution inspection of [Pre 070](qa/base-wheel/20261208/mac-native/pre-070-compact-tab-revealed-window.png), including the [lossless diagnostic crop](qa/base-wheel/20261208/mac-native/pre-070-right-controls-diagnostic.png), confirms complete “Enabled” and “Inspect” labels. The overlay scrollbar overlaps only the Inspect button's far-right padding. Fast 070 showed the same result. The existing gallery header description clips at compact width with Large text; it remains a separate issue.

### Preserved native setup and capture exceptions

Fast 008's original capture-helper failure remains a failure: macOS renamed a transient `.Screenshot` PNG between directory enumeration and `lstat`. The original screenshot was uniquely recovered without replaying screenshot input. Its owner, timestamp, PNG/hash, held geometry and unchanged prior-entry checks were reconciled. The public record contains sanitized provenance and hashes; the raw failed step and capture-attempt receipt remain preserved on the host.

Only the capture helper changed: ignore `FileNotFoundError` for a vanished `.Screenshot *.png` temporary entry, rethrow every other error, and retain strict existing-entry identity checks. The old helper is preserved. Application source and binaries were unchanged. Helper receipt SHA256 is `e7ba564207f3b95c2b0987c1e6baf95b08f9634a69c24f4187f13a3ba85efa97`; recovery is `2b10cc2b39849a0253c31be328a86adfd53838483f1a1f76b5ba11b119ac40f1`.

Fast 062's filename describes intended setup, but its 32-point rows and the subsequent selected Medium menu item establish **Dark + Medium**. The submenu opened on the other side, so the reused coordinate missed Large. Steps 062a–062c inspect the actual menu and press its Large item; 062d is the corrected capture. Only 062d and subsequent 36-point rows qualify compact Large behavior. The earlier capture remains setup provenance.

### Normal close and preservation

Pre exited normally with code 0 at `2026-12-08T20:58:08.995372+00:00`; Fast exited normally with code 0 at `2026-12-08T21:15:26.193722+00:00`. The sanitized final record reports no remaining owned Story process, all 24 protected files matching prior bytes/metadata, unchanged existing Fetcher process identity, and restoration of the prior foreground application. Private source receipt SHA256 is `e7a8c11a221e542323b905af0030bfbd5e6f4a84e9225a9301dcbb8484fba62e`; raw private inventories are excluded.

The four exact public diagnostic sources were archived before removing only their owned untracked copies from the combined worktree. Cleanup receipt `3fefffd4d897cc4bd8220cd0303a045583f21f24c76c4a8f797720698ab54f4d` confirms clean source at unchanged `4c0c3269`. The evidence includes the v4, textarea, fresh-start and sibling sources needed to reproduce the recorded diagnostic commands.


## Direct focused-branch Mac checks

The [focused receipt](qa/base-wheel/20261208/focused-checks-status.json), SHA256 `435dfa3b45e68751e3d4ae9b704402de51c3c97a82ff0d65cd908be15d056bbd`, records execution directly at `c35e463cc60ac8dd760e5a145c37bd23950191d9`, tree `0afda5b337bac1dbb5b5405c0ac8087e8603b239`. Both Pre and Fast passed the same 26 named Base regressions, and production Base `--lib` Clippy with `-D warnings` exited 0 on each backend. All eight local log hashes and test-result summaries match the receipt; it completed at `2026-12-08T20:44:59.227416+00:00`.

A separate [focused automation review](qa/base-wheel/20261208/independent-mac-focused-automation-review-c35e463c.json) confirmed the clean worktree, parent `4a82e129`, exactly five changed Base paths, byte equality with both commits, and all eight remote log hashes/results. Public diagnostics, Sortable integration checks, and Story builds retain their combined-branch `4c0c3269` identities; this focused run does not claim to repeat them.

## Completed Windows qualification

The [Windows manifest](qa/base-wheel/20261208/windows-native/manifest.json), SHA256 `e3eb1712def1858e6b12046c6bb4a839b72fca9fc5b55a583c4c52c26e9f0023`, binds this separate qualification to combined `4c0c3269` / tree `aa130edb`. It used Rust 1.100.0, `x86_64-pc-windows-msvc` and the recorded 96-DPI Windows setup.

| Recorded check, per backend | Pre | Fast |
|---|---:|---:|
| New rendered Base tests | 25 passed | 25 passed |
| Public diagnostics: v4 + textarea | 12 passed | 12 passed |
| Sortable integration | 28 passed | 28 passed |
| Production-library and integration Clippy, warnings denied | Exit 0 | Exit 0 |
| Portable Story build | Exit 0 | Exit 0 |
| Existing scroll sweep | 209 passed | 199 passed / 12 unchanged historical failures |
| Broad Base test Clippy | Raw 101; 3 existing diagnostics | Raw 101; 4 existing diagnostics |
| Native cases | 8 passed | 8 passed |

Sixteen automated log hashes/result summaries, 16 native case receipts and 58 screenshot hashes were independently checked. Twelve primary-agent-inspected owned-window screenshots are included. Native cases cover inner wheel routing/boundary handoff, reversal, flat/group edge dragging, keyboard commit, pointer/keyboard cancellation, nested Tab/Shift-Tab focus, compact dark Large text and normal close. Both native processes exited 0.

The [cleanup record](qa/base-wheel/20261208/windows-native/cleanup.json) confirms no owned process, task or transfer session remains. A newly active session belonging to another workstream was preserved. Existing Fetcher executable/creation identity remained unchanged in the preservation receipt; a fresh readback confirms the installed preview is still present.

Windows checkout files use CRLF; all five LF-normalized hashes match reviewed Mac/Git source. Raw checkout bytes are therefore not identical across platforms. The three additional Mac public diagnostic cases were not separately rerun on Windows. Its 12 existing Fast failures must not be conflated with Mac's 11.

## Remaining acceptance and delivery

The recorded native and automated scope is complete. The focused [five-file branch](https://github.com/zevarix/gpui-kit/tree/fix/base-wheel-lifecycle-20261208) is pushed at `c35e463c`. This report and evidence are prepared for a separate docs-only `qualification/base-wheel-lifecycle-20261208` branch atop `4c0c3269` and do not expand the focused source diff.

The Coding Guides require generated code to be reviewed and tested by a person. Agent code reviews, agent evidence reviews and agent screenshot inspection do not substitute for that owner acceptance. Contributor/person review, current upstream submission authority and upstream acceptance remain outstanding. The [final independent agent review](qa/base-wheel/20261208/independent-final-publication-review.json) is recorded after this package is frozen and is excluded from its own hash manifest.

Native Linux, other DPI configurations, physical trackpad behavior, audible VoiceOver/screen-reader timing, platform performance and minimum-supported-Rust qualification remain unestablished. No whole-workspace CI or entirely green Base-suite claim is made. No Fetcher implementation, upstream issue/comment/PR, release or deployment is part of this qualification.

## Provenance

Read-only copies were made from:

`/Users/pederklockmann/gpui-sortable-candidates/20261208-scroll-lifecycle`

The supplied [evidence manifest](qa/base-wheel/20261208/manifest.json) records byte counts and full hashes for 134 artifact files, including sanitized native records and selected owned-window PNGs. All 68 archived Mac log files were independently rehashed and matched to their status receipts: 34 earlier logs, 24 combined final logs, two baseline test-Clippy logs, and eight focused logs. The corresponding test-result summaries and recorded source/test diff hashes also match. Earlier snapshots and failed attempts remain immutable beside later completed receipts. No raw private preservation receipt or full-desktop capture was copied into this evidence bundle.

| Selected receipt or log | SHA256 |
|---|---|
| [mac-final-status-4c0c326.json](qa/base-wheel/20261208/mac-final-status-4c0c326.json) | `3c77df7a442b539546532a9190b36cbb32a4d5d39d6521e341a19db011672bb2` |
| [focused-checks-status.json](qa/base-wheel/20261208/focused-checks-status.json) | `435dfa3b45e68751e3d4ae9b704402de51c3c97a82ff0d65cd908be15d056bbd` |
| [independent-mac-final-automation-review-4c0c326.json](qa/base-wheel/20261208/independent-mac-final-automation-review-4c0c326.json) | `0d7b5d8c6b27c73d2ff8582d121415891f81a0e40a17e6d3d91351e960af5d59` |
| [independent-mac-focused-automation-review-c35e463c.json](qa/base-wheel/20261208/independent-mac-focused-automation-review-c35e463c.json) | `d173110db5327f0caaaddd8fdca2aec8af9ffead5312ff19b6dd7fb918cf4f9d` |
| [shared-release-commit.json](qa/base-wheel/20261208/shared-release-commit.json) | `85e0cac45c30d3df5958f827bcf8a4da0b89ccb4847557cd32e916044f2ea920` |
| [focused-branch-final-source.json](qa/base-wheel/20261208/focused-branch-final-source.json) | `92e8be8402fae095e4e75c6283f0fbfdcfd6682fcfb3f9eb79a14b48ea1f73fd` |
| [shared-release-dev-status.json](qa/base-wheel/20261208/shared-release-dev-status.json) | `b2e1cd77fcad4d1e21d222078343ff62399ff4a25316f3bb0b7801db3b99e6d9` |
| [corrected-commit.json](qa/base-wheel/20261208/corrected-commit.json) | `ec24576de2df19ad255a1e8546ce261b1d82374ce546cfe93c8de5a4bcc1364c` |
| [focused-branch.json](qa/base-wheel/20261208/focused-branch.json) | `2b92c4d8ebb4c83100f66568e6f5c6b2e17d6a7f1471de4a6236ec0a440c4698` |
| [new-start-before-status.json](qa/base-wheel/20261208/new-start-before-status.json) | `a831b79e402a15c018f64baa5592013f5b9f6350355a99fec740b82cb3def635` |
| [pre-new-start-before.log](qa/base-wheel/20261208/pre-new-start-before.log) | `bf576f019805f5ba161870f1c95e29f8639825813cfe29e859cdc30e0abdbcb4` |
| [observer-fix-before-lease.diff](qa/base-wheel/20261208/observer-fix-before-lease.diff) | `84c9c39f46d73783ab53099d116bfd7898e3c0045bfd0bd2712b3f374add2f6a` |
| [sibling-before-status.json](qa/base-wheel/20261208/sibling-before-status.json) | `b0a26a65017faf8dea83a0c65a2173df7b04b5e5d613280da49b29de24c5c920` |
| [pre-sibling-before.log](qa/base-wheel/20261208/pre-sibling-before.log) | `8ea4eb134451858e049eb97032381abd4eb5dc34688aea3cb7f47b1845fa24f2` |
| [lease-probes-status.json](qa/base-wheel/20261208/lease-probes-status.json) | `c4da1dbde7884fc9c8f853f10c48585425a24f1a4a3847d7253428441a5b769a` |
| [pre-lease-probes.log](qa/base-wheel/20261208/pre-lease-probes.log) | `b49265c49e4bcddb1afd068936b69fdfbb7b9db0625b6a60c9bec2ad697a4d88` |
| [fast-lease-probes.log](qa/base-wheel/20261208/fast-lease-probes.log) | `3eaf09170f8cea7eae4d0f4dd364d39c28c66878821ad2279c116b263714a8f7` |
| [permanent-regressions-dev-status.json](qa/base-wheel/20261208/permanent-regressions-dev-status.json) | `21d820606b3710de59271e1da7d93ac2fa844b5eb0310e9cb78831ecbff63d1d` |
| [permanent-regressions-dev-source.diff](qa/base-wheel/20261208/permanent-regressions-dev-source.diff) | `2c5c7e1d872fc398f0141ecb3da3451db5422ad21c98f852abd969af094e9ed0` |
| [baseline-regressions-status.json](qa/base-wheel/20261208/baseline-regressions-status.json) | `2c802ff36e93efe8e03fb64a85ce9679972395261acf224f013e9447d0e32bf4` |
| [pre-baseline-scroll.log](qa/base-wheel/20261208/pre-baseline-scroll.log) | `d1ef5fb58ef332f667c2e18fc1ad699eb4729076e183611698ca781fdfe71909` |
| [fast-baseline-scroll.log](qa/base-wheel/20261208/fast-baseline-scroll.log) | `c8566285febe3d67d8b26546d4c113a38f99604290c48fc4a81950eea24501f4` |
| [pre-input-terminal-before.log](qa/base-wheel/20261208/pre-input-terminal-before.log) | `5278f39b90d3c0596609a9e37e3fad05de495efe26135663f80910bb11d1cd9b` |
| [terminal-regressions-dev-source.diff](qa/base-wheel/20261208/terminal-regressions-dev-source.diff) | `7f247b765308a5e8ea9ea9303c7d77195d3953fa41e93ebdcae3c96a9ce8ec0b` |
| [terminal-regressions-dev-status.json](qa/base-wheel/20261208/terminal-regressions-dev-status.json) | `1349ddb0032301399accd45e020de80e7d944b43ef66a6b61c606e6681ab5a71` |
| [pre-handoff-before.log](qa/base-wheel/20261208/pre-handoff-before.log) | `adbf05251d701c82a653fc3c3063a3f75d46eefd0d002f13b7890a9fa2d59907` |
| [shared-release-dev-source.diff](qa/base-wheel/20261208/shared-release-dev-source.diff) | `a062c38ca2294f2dae4e9ef0761a2e05fd8c76486fb858280af86d79bad3d284` |

The evidence bundle contains the remaining development logs and source receipts. These historical files should remain immutable when final evidence is appended. The existing 9be Windows/Mac qualification files and screenshots were not edited.

## Final disposition

**The recorded scoped Mac/Windows qualification is complete.** Both pinned backends pass the new regressions, production/integration Clippy gates, builds and bounded native interactions stated above. Existing Fast scroll-test failures and broad Base test-Clippy failures remain attributed and preserved. The focused source branch is published in the fork; contributor/person review and upstream submission/acceptance are separate.
