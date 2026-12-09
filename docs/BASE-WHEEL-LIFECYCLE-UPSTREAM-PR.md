# scroll_bounce: Preserve nested wheel starts and releases

Closes #4472

## Description

Follow-up to #4441: an idle inner scroll area can consume a zero-distance gesture start or release needed by the outer area that actually takes the movement. This can prevent the outer edge from stretching or leave it displaced after release. The reproductions in #4472 fail on the unchanged Base implementation and pass with this correction.

**Scope:** Wheel lifecycle handling in GPUI Kit's Base layer: ScrollBounce, Input and VirtualList. No GPUI engine, public API, dependency, lockfile, platform adapter, or spring-parameter changes. Sortable and downstream application integration are separate. The existing limitation for plain `overflow_y_scroll` ancestors outside the Base claim protocol remains.

### Review focus

- **ScrollOwner / ScrollBounce:** distinguish a pending physical start, the claim for the current event, and ownership of an acquired gesture. The first movement consumer receives the pending start. An acquired owner retains priority through release. A weak shared gesture signal retires interrupted owners and preserves a missed terminal phase when another listener consumes it or the pointer leaves the viewport. The actual consumer applies terminal movement once; skipped owners settle without replaying that movement.
- **Input:** reset per-event caches before hit testing, preserve padding fallback and inline-token propagation, and release an acquired gesture even when a child consumes the terminal event. Horizontal movement remains independent of vertical elastic absorption.
- **VirtualList and overscroll:** finish claims at dispatch boundaries and retire interrupted drag state without changing the public contract.

The [focused diff](https://github.com/zevarix/gpui-kit/compare/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3...c35e463cc60ac8dd760e5a145c37bd23950191d9) contains five Rust files, including the regression fixtures and assertions. The fix is AI-assisted.

## Coverage of #4441

| Existing behavior to preserve | Recorded coverage |
| --- | --- |
| Fresh wheel movement at the edge of a textarea chains to the surrounding area, including a bouncing parent | Existing `a_textarea_at_its_end_lets_the_wheel_scroll_the_area_around_it` and `a_textarea_at_its_end_lets_the_wheel_scroll_a_bouncing_area_around_it` passed in both Mac backend sweeps. |
| A scrollable TextView at its edge hands off to the surrounding area | Existing `a_scrollable_text_view_at_its_end_lets_the_wheel_scroll_the_area_around_it` passed in both Mac sweeps. |
| A VirtualList at its end lets the page scroll | Existing `the_wheel_at_the_list_end_scrolls_the_page` passed in both Mac sweeps. |
| A gesture acquired by an inner bouncing area stays there at its edge, then releases; the next gesture can move the surrounding area | Public composition probes `acquired_gesture_stays_inner_when_it_reaches_edge`, `inner_acquired_gesture_releases_on_zero_end_control`, and `fresh_inner_end_gesture_scrolls_parent_and_reverse_returns_to_inner` passed on both Mac backends. |
| A bouncing textarea keeps its current gesture, springs back, and hands off the next | The separate `a_bouncing_textarea_keeps_its_gesture_and_hands_on_the_next_with_fresh_frames` public probe passed on both Mac backends. It explicitly refreshes each test frame; this is not a claim that the original assertion passed in every test configuration. |

New rendered regression tests extend this contract to zero/repeated starts with and without intervening paint, long holds, reversal, cancellation, zero/nonzero and sideways terminal packets, Input/VirtualList claims, same-handle wrappers, padding and inline-token handlers, release outside the viewport, and interruption by siblings. They assert logical scroll offsets, viewport geometry, and consumption counts. The preserved baseline failures demonstrate negative coverage.

[Pre scroll sweep](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/final-pre-base-scroll.log) · [Fast scroll sweep](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/final-fast-base-scroll.log) · [Pre public probes](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/final-pre-public-probes.log) · [Fast public probes](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/final-fast-public-probes.log)

## Screenshot

The [baseline qualification report](https://github.com/zevarix/gpui-kit/blob/f60911038254246162ef71227608ac4fd320a5d4/docs/CONTROLLED-SORTABLE-MERGE-QUALIFICATION.md) documents the visible nested-bounce failure. The [corrected native evidence](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md) records the parent acquiring the gesture, settling on release, and returning to the original geometry. These are separate recorded runs of the Story fixture, not a matched before/after video.

## How to Test

On the contribution branch, reproduce the focused Mac checks below for both backends (replace `gpui-pre` with `gpui-fast` for the second run). Use the corresponding Rust toolchain on other platforms:

```sh
cargo +1.100.1 test -p gpui-base --lib --no-default-features --features gpui-pre,test-support --locked wheel_lifecycle -- --nocapture --test-threads=1
cargo +1.100.1 test -p gpui-base --lib --no-default-features --features gpui-pre,test-support --locked wheel_input_boundaries -- --nocapture --test-threads=1
cargo +1.100.1 test -p gpui-base --lib --no-default-features --features gpui-pre,test-support --locked wheel_sibling_interruption -- --nocapture --test-threads=1
cargo +1.100.1 clippy -p gpui-base --lib --no-default-features --features gpui-pre,test-support --locked -- -D warnings
```

The [qualification report](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md) records the exact commands, both baseline and candidate logs, screenshots, native interaction receipts, and source identities.

**Recorded fork-side validation** (per backend):

| Check | Intel macOS | Windows |
| --- | ---: | ---: |
| New rendered Base regressions | 26 passed | 25 passed |
| Distinct public composition diagnostics | 15 passed | 12 passed |
| Sortable integration | 28 passed | 28 passed |
| Production Base library and integration Clippy | Passed | Passed |
| Story builds and scoped native interactions | Passed | Passed |

Focused commit `c35e463c` is based on `4a82e129`. Its five Base files are byte-equivalent to the combined Story candidate `4c0c3269`. Both Mac backends also passed all 26 new tests and production library Clippy directly on the focused commit. The Story, Sortable, and public diagnostic results retain their combined-candidate identity. Rust 1.100.1 (Mac), 1.100.0 (Windows), locked GPUI Pre 0.3.16 / Fast 0.1.22.

**Independent upstream validation:** in [the maintainer's response to #4472](https://github.com/longbridge/gpui-kit/issues/4472#issuecomment-7534267809), the maintainer agent reproduced both failures on Linux / GPUI Pre at `704b5b85`, applied the candidate successfully, and reported both regressions plus the sideways-terminal test passing, **2,024 Base library tests passing**, and no new Clippy findings. The reported run is attributed to upstream; it was not executed by the fork-side team. The two subsequent commits to the contribution's base `4a82e129` change Avatar and Sidebar, not Base.

**Limits:** the broader Fast scroll sweeps retain 11 Mac and 12 Windows baseline failures; broader Base test-target Clippy retains existing diagnostics. See the report for exact attribution. The upstream Linux result is Pre only. The recorded native Mac wheel checks used OS-posted events, not a physical trackpad. Audible accessibility, additional native platforms/display scales and platform-performance profiling remain unverified. No full-workspace CI pass is claimed.

## Contributor review

I personally reviewed the five changed Rust files at `c35e463c`, including ScrollOwner and Input, and read the contribution guide. I also ran the retained before/after native Story builds on Intel macOS. These runs confirm contributor Story use; a physical-trackpad comparison of the wheel-edge start/release behavior is not claimed. The wheel-lifecycle evidence remains the scoped validation recorded above.

## Checklist

- [x] I have read the [CONTRIBUTING](https://github.com/longbridge/gpui-kit/blob/main/CONTRIBUTING.md) document and followed the guidelines.
- [x] Reviewed the changes in this PR and confirmed AI generated code (If any) is accurate.
- [x] Ran the affected Story application using the retained native builds; see the validation and contributor review above.
- [ ] Tested macOS, Windows and Linux platforms performance (if the change is platform-specific)
