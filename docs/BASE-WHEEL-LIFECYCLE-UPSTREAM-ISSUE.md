# scroll_bounce: Nested gestures can lose their start or release

## Description

Nested bouncing scroll areas can lose the beginning of a gesture or leave the
parent stretched after release. An idle child can consume a phase needed by the
parent that takes the movement.

This is a lifecycle follow-up to [#4441](https://github.com/longbridge/gpui-kit/pull/4441),
preserving its rule that a fresh gesture at an inner edge can reach the surrounding
area and an area that acquires a gesture keeps it through release.

## Environment

- GPUI Kit/Base source: upstream `4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3`.
  The recorded baseline runs used `4d9c441198367a5b138fb046ab587cc1523a3ec7`
  with test-only fixtures; its Base sources are unchanged from that upstream revision.
- Backends: GPUI Pre 0.3.16 and GPUI Fast 0.1.22, with locked dependencies.
- Reproduction platform: Intel macOS 15.8.3, Rust 1.100.1.

## Steps to Reproduce

Use the [nested rendered fixture and test-only patch](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/baseline-regressions-source.diff):
an outer 200×300 viewport containing an inner 200×100 viewport 100 pixels below
its top. Both areas have bounce enabled and start at their top boundary. Keep
the pointer inside the child. The values below are vertical pixel deltas.

1. **Start:** send `Started(0)`, refresh/draw, then `Moved(+30)` and refresh/draw.
   Compare with a fresh fixture receiving `Started(+30)`, refresh/draw, then
   `Moved(+30)` and refresh/draw.
2. **Release:** in a fresh fixture, send `Started(+30)` to acquire and stretch
   the parent, then `Moved(0)` and `Ended(0)` over the child. Refresh/draw between
   packets, then advance 120 frames of 16 ms with a refresh/draw for each frame.

## Expected

- The parent acquires and stretches for either start sequence; the child moves
  with the parent.
- The acquired parent receives the release and returns to rest.

## Actual

- The zero-start sequence does not stretch the parent. The nonzero-start control
  succeeds.
- The release sequence leaves the parent displaced at y=2 px instead of y=0,
  even after the animation frames.

Both failures are recorded on [Pre](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/pre-baseline-wheel_lifecycle.log)
and [Fast](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/fast-baseline-wheel_lifecycle.log)
in `fresh_edge_gestures_choose_the_same_owner_across_paints` and
`terminal_packets_release_the_viewport_that_acquired_the_gesture`.

## Proposed correction and evidence

A [focused five-file Base correction](https://github.com/zevarix/gpui-kit/compare/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3...c35e463cc60ac8dd760e5a145c37bd23950191d9)
passes both regressions on both backends. It carries the pending start to the
movement consumer and preserves acquired ownership through release. Public
signatures and dependencies are unchanged.

The [qualification report](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md)
links commands, baseline and candidate logs, native screenshots, and scoped Mac
and Windows results. The native Mac checks used OS-posted scroll events;
physical trackpad behavior remains unverified. Known broader test/lint failures
and other qualification limits are retained in the report.

The proposed code and this report were prepared with AI assistance.
