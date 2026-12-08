# scroll_bounce: Preserve nested wheel starts and releases

> Prepared upstream PR body. The focused source branch is published in the fork; upstream submission and the contributor's required personal review remain separate.

## Problem

Nested bouncing scroll areas can lose the first movement of a trackpad gesture or leave a parent visibly stretched after release. A zero-distance Started packet may reach an idle child even when the first movement belongs to its parent. Without carrying that start to the eventual consumer, behavior can depend on whether a frame was painted between packets. An idle child can also take a release from an acquired parent gesture.

This preserves the contract introduced in [#4441](https://github.com/longbridge/gpui-kit/pull/4441): a fresh gesture at an inner edge can reach the surrounding area, while an area that acquires movement keeps the gesture through release. A fresh start must also retire an old owner whose listener is skipped because an earlier sibling consumes Capture.

## Change

The five-file Base correction separates a pending physical start, the current event's claim and the acquired gesture. Pending starts reach the first movement consumer, including a nonzero terminal packet. Acquired owners retain priority through actual consumption; terminal movement applies once.

A weak shared gesture signal retires interrupted owners and records phase/time when a release is missed, including an inline token consuming Bubble or the pointer leaving the owner's viewport. The real consumer applies the original packet. A skipped owner finishes only its zero-movement phase on prepaint or the next nonterminal packet. A true terminal outranks queued zero rest, and only actual release refreshes the bounded momentum timestamp.

ScrollBounce, Input and VirtualList finish claims at their dispatch boundaries. Input resets per-event caches before hit testing, preserves padded-frame fallback and applies horizontal movement independently of vertical elastic absorption. Overscroll exposes private dragging state and interrupted-drag release.

All helpers remain private to Base. Public signatures, application call sites, dependencies, GPUI platform translation and spring parameters are unchanged. Sortable and application integration remain separate.

## Regression coverage

Rendered Base tests cover zero/repeated starts with and without a paint, later movement, long holds, reversal, zero/nonzero/horizontally dominant terminals, resting cancellation and phaseless mouse input. Cross-participant cases exercise Textarea, VirtualList and same-handle wrappers.

Sibling tests prove retirement when an earlier child consumes Capture. Input tests use real padding hits and inline-token Bubble handlers. Other cases release over parent body or unclaimed window space and distinguish visible spring release from logical ownership. Assertions use geometry, logical offsets and child-handler receipts; every test frame explicitly refreshes before drawing. Preserved baseline failures establish meaningful negative coverage.

## Verified scope

Focused [`c35e463c`](https://github.com/zevarix/gpui-kit/commit/c35e463cc60ac8dd760e5a145c37bd23950191d9) is based on `4a82e129` and changes exactly five Base files. Its Base bytes match combined Story candidate [`4c0c3269`](https://github.com/zevarix/gpui-kit/commit/4c0c3269c40626be283f8c1a053d2c2325621484).

| Per-backend check | Intel macOS | Windows |
|---|---:|---:|
| New Base regressions | 26 passed | 25 passed |
| Distinct public diagnostics | 15 passed | 12 passed |
| Sortable integration | 28 passed | 28 passed |
| Production-library and integration Clippy, warnings denied | Passed | Passed |
| Story builds and bounded native behavior | Passed | Passed |

Mac used Rust 1.100.1; Windows used 1.100.0, both with locked Pre 0.3.16/Fast 0.1.22 dependencies. Scoped formatting and whitespace passed. Direct focused-source checks separately passed the same 26 Mac Base tests and production-library Clippy per backend. Story, public-diagnostic and Sortable results retain their combined-branch identity.

Native checks exercised wheel ownership/release, fresh-child interruption, terminal movement once, flat/group dragging, keyboard commit/cancellation, nested focus and compact dark Large text. Applications closed normally with exit0. Mac's capture-helper race was recovered from the original screenshot; Fast's initial Medium-text setup was corrected and excluded from Large acceptance.

Inherited diagnostics remain explicit: Mac Fast's old scroll sweep retains 11 failures; Windows retains 12. Broad Base test-target Clippy retains raw exit 101 for three Pre/four Fast existing redundant-clone diagnostics. Production-library and integration Clippy are separate passing gates. No suppression or unrelated cleanup was added.

The [full qualification report](BASE-WHEEL-LIFECYCLE-QUALIFICATION.md) preserves commands, hashes, baseline attribution, native evidence and source mapping. Reproduce the new Base scope by running `wheel_lifecycle`, `wheel_input_boundaries` and `wheel_sibling_interruption` with `cargo test -p gpui-base --lib --no-default-features --features <gpui-pre|gpui-fast>,test-support --locked` and the recorded toolchain.

## Limits and acceptance

This is scoped qualification, not a full Base-suite or whole-workspace CI pass. Plain overflow ancestors outside Base's claim protocol retain their existing limitation. Native Linux, other DPI settings, physical trackpad input, spoken accessibility and platform performance need separate evidence.

The Coding Guides require contributor/person review of generated code. The recorded independent reviews are agent reviews and do not constitute human acceptance or authorize upstream submission.
