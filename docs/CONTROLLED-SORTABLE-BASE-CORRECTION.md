# Bounded Base correction proposal — exact Kit 9be8874a

This is an implementation proposal for review. It is not a patch applied to any repository, and it does not authorize a Base change or an upstream submission.

## Purpose and scope

Correct the lifecycle of nested precise-wheel gestures introduced by the fresh-edge routing work in upstream GPUI Kit PR #4441, as present in `9be8874a83859fa2e001a3af2a09e73f0835ace6`. Preserve its intended behavior: a fresh gesture at an inner boundary can reach an ancestor; a gesture that has actually moved an area stays with that area through its bounce and terminal packet.

Keep this separate from the controlled Sortable implementation. The Sortable production source and Story composition did not change in this merge. Its macOS Story uses the affected existing Base composition: an outer `Scrollable`/`ScrollBounce` and an inner `ScrollBounce`, both enabled by default on macOS when reduced motion is off.

Expected production surfaces are the private wheel-routing and gesture bookkeeping in `crates/base/src/scroll_bounce.rs`, with corresponding ownership completion/phase handling at the existing Input and VirtualList protocol participants in `crates/base/src/input/base/element.rs`, `crates/base/src/input/base/state.rs`, and `crates/base/src/virtual_list.rs`. Touch `crates/base/src/overscroll.rs` only if a small private lifecycle helper is necessary; do not change its physics or platform-specific mouse policy. No public state object, Component/Shell rewrite, new dependency, or manifest/lockfile change is proposed.

Repository AGENTS.md requires an explicit user request for a Base-layer change. Existing authorization covers investigation and scratch diagnostics. Production editing requires that specific scope authorization.

## Confirmed evidence and current limits

The public-API diagnostic was run on exact 9be on the Intel Mac with GPUI Pre 0.3.16 and Fast 0.1.22. Both v2 runs compiled and returned the same three passing controls and two failing cases. The reviewer independently read both logs and checked their SHA-256 values.

| Sequence with both viewports at their top boundary | Observed result after the shown sequence |
| --- | --- |
| `Started(+30)`, paint, `Moved(+30)` | Outer y=4.5; inner y=104.5. Correct outer stretch, unchanged inner-relative position. |
| `Started(0)`, paint, `Moved(+30)` | Outer y=0; inner y=100. Neither area stretches. |
| `Started(0)` then `Moved(+30)` before any paint | Outer y=0; inner y=102. Inner stretches instead of outer. |

Logical scroll offsets remained zero in all three cases. Fresh inner-end input reaching a parent with room to scroll and an inner-acquired gesture retaining its edge both passed. Thus this finding does not assert that ordinary logical edge chaining or the Sortable reorder model fails.

The Kit test helper explicitly invokes `window.refresh()` before `window.draw(cx).clear(cx)`. The framed and unframed cases deliberately distinguish actual hitbox replacement from reuse of the same rendered frame.

v2 source SHA-256: `9a75635017ec07df0916e3520ee3ed6186669d10d02d89f0d773707b30c767cf`.

Pre v2 log SHA-256: `037830d2ddaeb6cce5618182878d13c9b9570a939bab1699a70b91f8f497403b`.

Fast v2 log SHA-256: `8059ad8b3e5c16afd5815b0644c8852ee15676213759a17227411a6b7cc0ffa3`.

The expanded v4 diagnostic preserves the original five tests and adds continuation, MayBegin/Began-equivalent, and outer/inner terminal-packet controls. Its SHA-256 is `fe2b91c56420e29e6304c89f900a0982ed0de480c2f350d61003e1cadc97467b`. The reviewer independently read its status and both complete test logs. Both backends returned **5 passed / 6 failed**, with identical named failures and geometry.

| Additional v4 sequence | Verified outcome on both backends |
| --- | --- |
| Zero Started, paint, two positive Moved packets | Both viewports remain at their original geometry after both moves. |
| Zero Started, no paint, two positive Moved packets with a paint after each move | Outer remains y=0; inner moves y=102 then y=104.5. Wrong ownership persists. |
| Zero Started, paint, positive Started then Moved | Outer y=2 then y=4.5; inner follows its parent. Pass. |
| Zero Started, no paint, positive Started then Moved | Outer y=0; inner y=102 then y=104.5. This also covers consecutive Started phases such as MayBegin/Began. |
| Outer-acquired positive Started, Ended(0), 120 explicitly refreshed frames over 1920 ms | Outer remains y=2; inner remains y=102. The page does not release its stretch. |
| Inner-acquired gesture, Ended(0), identical clock/frame treatment | Inner returns from y=93 to y=100; logical offset remains at its end, −300. The release harness works. |

Pre v4 log SHA-256: `ebaf1f8f682bcd02865d9dc1abf79b59d22cb15f0537a1eedde07ba280c53acc`.

Fast v4 log SHA-256: `d8332aa6273f895aebb7190b28128ecbb7b779aaaf76abf5b7718282f41436c1`.

The reviewer also independently read native Pre event/AX receipts 043–055. Their recorded process identity binds to exact 9be and binary SHA-256 `4b9295c6a1c90396d81ce94af0ecde8d607e377b9b31f13966e405c981dccb0c`. Native conversion telemetry verifies precise packets with Started phase 1, Moved phase 4, and Ended phase 8. The primary tester personally inspected the retained screenshots; this independent review establishes the receipt and geometry evidence rather than a separate pixel inspection.

| Native Pre receipt | Apply moves y | Reorder Desktop alerts y | Reset example y |
| --- | ---: | ---: | ---: |
| 044 baseline | 300 | 336 | 767.5 |
| 045 zero Started then positive Moved without a delay between them | 300 | 340.5 | 767.5 |
| 047 Ended(0) releases that inner stretch | 300 | 336 | 767.5 |
| 049 fresh positive Started | 304.5 | 340.5 | 772 |
| 051 Ended(0) while pointer remains over inner viewport | 304.5 | 340.5 | 772 |
| 052 later inspection, more than 61 seconds after 051 completed | 304.5 | 340.5 | 772 |
| 054 pointer over page body, then Ended(0) | 300 | 336 | 767.5 |

The same-frame zero-start case selects the inner stretch; the nonzero control selects the outer page. The outer stretch remains held after a real native terminal packet and elapsed time, then recovers when a terminal packet reaches the outer area without the inner interception. This is a concrete user-visible Base defect, not only a synthetic assertion or a delayed animation frame.

The intended outer-stretch oracle comes from the new PR #4441 edge-routing contract and its new nested-list test. The preceding implementation always claimed the innermost overflowing area. Do not describe this diagnostic as an unchanged test suite that passed on parent 3e, or rewrite the completed parent qualification; it specifically checks the newly introduced behavior.

### Separate textarea and Fast unit-test disposition

The Windows Base sweep produced 11 preexisting Fast failures plus the newly added textarea spring-release test. The Windows reviewer reproduced the same 11 old failures at parent 3e. Several tests mutate a plain scroll handle or advance the fake clock and then call `window.draw` without explicitly invalidating retained frames; this is different from the Kit integration helper.

A separate public-API textarea probe preserves the new test's gesture and release sequence but explicitly refreshes each frame. Its source SHA-256 is `baacbc0eed48530f5f8346290c2fd5c090b20c63453adf163091be34776c7792`. This reviewer independently inspected its source/oracle and read all four execution logs: it passes on both pinned backends on both macOS and Windows. Textarea logical offset reaches −920, its held stretch is −27.925201, the stretch returns to zero by frame 60 while offsets stay exact, and the fresh gesture moves the parent to −40 then −80 without stretching or moving the textarea further.

| Platform/backend | Verified log SHA-256 |
| --- | --- |
| macOS Pre | `dc42881bd29de1a2e460131397310c6187b74d566885ff72ea621ec6462ec58f` |
| macOS Fast | `06f3e77ee98daf7b939e39da3cadaaa60806309238f2d58f5d7a51503100d74c` |
| Windows Pre | `7f1753bbce1dbecd3671d253d24059b611f6008793dbad2e9189d650cf98ddb1` |
| Windows Fast | `f6c29d0dda92c8eed82f26b7b35b449e21d51ebf9dd036aea1759d6aa3ffa6c9` |

The new textarea unit failure is therefore refresh-sensitive harness evidence; it does not independently establish a textarea production regression. The original failure receipts remain valid and must be retained. This is not a claim that the full Fast Base suite passes or that all retained-frame behavior is qualified. It is separate from the nested ScrollBounce failure, which persists with explicit refresh and has an actual native Story reproduction.

## Root causes in exact source

1. **A claim can outlive the event it describes.** `ScrollOwner` is global. `claimed_around` releases only the current hitbox's old claim, then treats any still-hit previous owner as an ancestor claim. Immediately after a zero packet consumed by the inner area, an outer listener sees that prior descendant as an area around it. Before a new paint, this inhibits outer stretching. A paint replaces the hitbox IDs and changes the result. The private claim must describe one dispatch, while gesture ownership deliberately persists across dispatches.

2. **The eventual outer owner missed the physical start.** Only the selected inner consumer receives `Started(0)`. After a paint, the outer area takes the nonzero `Moved`, but its overscroll engine has not received Started. `Overscroll::packet` deliberately suppresses macOS bouncing for a stream that has never been marked touched. This protects phaseless mouse input; removing that condition would regress intentional platform behavior. Calling only `touch_phase` would mark the stream touched but would not perform `physics.begin`, producing a momentum throw rather than a held drag.

3. **An inner zero packet can take the terminal event from an outer gesture.** `takes_wheel` accepts zero deltas for every overflowing inner viewport, even when an ancestor owns an active stretch. The inner consumer stops propagation. The ancestor therefore never runs `Overscroll::packet` with Ended/Cancelled and does not call `physics.let_go`. This is a distinct invariant from stale per-event claims and is not corrected by only clearing a claim after consumption.

## Precise implementation plan

### A. End each event claim at consumption

Retain `WheelHold` as the private mechanism for intentional gesture continuity. Do not use the previous event's `ScrollOwner` value as continuity state.

Make the existing private release operation available to all three protocol participants, or introduce a narrowly named private consume/take helper that checks the expected hitbox and removes its claim atomically. A ScrollBounce consumer should take its claim before applying the packet, including its early-return paths. VirtualList should take its own claim at its existing bubble-phase stop. Input must release its capture claim when its existing handler consumes or declines the packet; preserve the claim long enough for surrounding ScrollBounce capture listeners to know that the input is the selected area.

Inspect every claim path and every exit before considering this complete. A deferred end-of-update cleanup alone is insufficient: two dispatches can happen in one update. Do not infer event identity from the address of a temporary ScrollEvent, elapsed wall time, or whether a repaint happened. If a narrow consume helper cannot guarantee dispatch-local lifetime for an existing early-stop path, resolve that path explicitly rather than leaving stale claims by design.

### B. Preserve a start until an area actually acquires movement

Extend only private gesture bookkeeping to distinguish observing a physical Started from acquiring the gesture's movement. All participating areas that may receive the gesture need to retain that start information without consuming its delta or moving content.

When an area first acquires a later Moved packet after observing an unconsumed Started, begin its overscroll drag before applying that packet's delta once. Deliver the corresponding phase to axis-lock bookkeeping consistently. Clear the pending start once consumed, and clear/replace it when a terminal or newer start is observed. An area that merely observed a zero start must not acquire a persistent movement hold.

Keep a phaseless sequence of Moved packets phaseless: it must not be converted to a trackpad gesture. Preserve existing macOS mouse behavior. Preserve the existing resting-gesture cancellation interpretation as well: these pinned macOS backends map native phases other than MayBegin/Began/Ended to Moved, and Overscroll already interprets a zero Moved after an unmoved start as cancellation. A pending start must not survive that cancellation and misclassify a later mouse stream. Ensure terminal observation cannot remain stale merely because the pointer moved to another nested area.

### C. Give terminal packets to the actual held gesture

At claim selection, distinguish an ancestor's active gesture/edge from an ordinary candidate that could scroll. A descendant with no acquired gesture must not supersede that ancestor only because the current delta is zero. A descendant that actually owns the gesture must still retain it. This can be represented in the existing private claim metadata; no public collection or application-owned state API is needed.

The selected owner must receive Ended and Cancelled exactly once, including zero-delta packets. Preserve any legitimate final nonzero delta instead of observing termination early and accidentally applying that delta after the drag has already been released. Clear pending phase state for areas that observed the start but did not acquire movement, without moving their content or throwing an edge.

### D. Keep the change bounded

Do not alter Sortable order callbacks, identity scopes, keyboard/focus behavior, row layout, drag auto-scroll, physics constants, or the supported dependency versions. Do not disable bounce in the Story to hide the defect. `enabled(false)` may be an application-level workaround, but it would change the native behavior under qualification and would not fix the reusable Base protocol.

The older public rustdoc describing every nested gesture as always innermost is separately stale relative to PR #4441. Correct it only as part of describing the final verified routing behavior; it is not the regression fix.

## Required regression and acceptance evidence

- Run the unchanged public v4 target against unmodified 9be and the corrected candidate on both pinned backends. Keep the failure receipts, exact source hash, and final candidate identity. Preserve before-paint dispatches; do not insert redraws to make the test pass.
- Cover both `Started(0) → Moved(nonzero)` and `Started(0) → Started(nonzero)` with and without a paint, plus a second Moved. Pinned macOS conversion maps both MayBegin and Began to Started.
- Verify outer-acquired and inner-acquired gestures both settle after Ended(0), using identical explicit-refresh clock/frame treatment; cover direct Cancelled and the pinned macOS zero-Moved cancellation representation where their private lifecycle paths differ. Also cover a nonzero terminal delta so it is neither lost nor applied twice.
- Exercise the same ownership boundary for Input and VirtualList through public APIs, including an input wrapped by a ScrollBounce on its own handle. Retain ordinary line-wheel chaining and a phaseless macOS mouse control.
- Retain the two passing behavioral controls: a parent with available logical room receives a fresh edge gesture, and an already acquired inner gesture keeps its remainder at the edge. Reversal must still return logical scrolling to the inner area on a fresh gesture.
- Run the existing 28 focused Sortable integration tests and integration-target Clippy for both backends, then rebuild the actual Story. Recheck the native shared-edge sequence and held/released page positions on the Intel Mac, including a normal terminal packet over the inner viewport. Finish with a bounded native drag/cancel smoke test to confirm the shared scroll changes did not disturb Sortable.
- Keep unrelated existing Fast Base-test failures separate. The Windows reviewer reproduced all 11 preexisting failing cases at parent 3e, and the new textarea case passes the independently reviewed explicit-refresh public probe on both backends and operating systems. Do not claim a fully green Base suite or silently expand this fix into its broader rendering/cache issues.
- Obtain an independent review tied to the exact corrected commit and report native screenshots/receipts tied to the same build before treating the merged candidate as qualified.

## Risks and approval boundary

The main risks are over-clearing a claim before a child or ancestor has used it, converting phaseless mouse streams into trackpad drags, handling a terminal delta twice, and changing ownership of an already acquired inner gesture. The bounded tests above address those risks directly.

No production change has been applied by this proposal's author. The concrete requested scope is a small private Base wheel-routing/lifecycle correction, its regression coverage, and renewed qualification of the affected native behavior. It is separate from any authorization to submit an upstream issue or PR, publish a release, migrate Fetcher, or change Base architecture.
