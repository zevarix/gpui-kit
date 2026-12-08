//! Temporary diagnostic for the wheel-routing change in upstream #4441.
//!
//! This target uses only public Kit/Base/GPUI APIs. Production source remains
//! unchanged. It distinguishes fresh edge gestures from gestures already owned
//! by the inner viewport, including events delivered before the next paint.

use gpui_kit::base::ScrollBounce;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, InputEvent as _, Pixels,
    ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, TouchPhase, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};

struct NestedScroll {
    outer: ScrollHandle,
    inner: ScrollHandle,
}

impl Render for NestedScroll {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ScrollBounce::new(
            "merge-probe-outer-bounce",
            &self.outer,
            div()
                .id("merge-probe-outer")
                .w(px(200.))
                .h(px(300.))
                .overflow_y_scroll()
                .track_scroll(&self.outer)
                .child(div().h(px(100.)).w_full())
                .child(
                    ScrollBounce::new(
                        "merge-probe-inner-bounce",
                        &self.inner,
                        div()
                            .id("merge-probe-inner")
                            .w(px(200.))
                            .h(px(100.))
                            .overflow_y_scroll()
                            .track_scroll(&self.inner)
                            .child(div().h(px(400.)).w_full()),
                    )
                    .enabled(true),
                )
                .child(div().h(px(600.)).w_full()),
        )
        .enabled(true)
    }
}

async fn open_nested(cx: &mut TestAppContext) -> (AnyWindowHandle, ScrollHandle, ScrollHandle) {
    cx.update(gpui_kit::init);
    let outer = ScrollHandle::new();
    let inner = ScrollHandle::new();
    let render_outer = outer.clone();
    let render_inner = inner.clone();
    let (handle, _content) = cx
        .update(move |cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(400.), px(400.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    cx.new(move |_| NestedScroll {
                        outer: render_outer,
                        inner: render_inner,
                    })
                },
            )
        })
        .await
        .expect("open isolated nested-scroll probe");
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.activate_window();
    })
    .unwrap();
    cx.run_until_parked();
    draw(handle, cx);
    assert_eq!(outer.offset().y, px(0.));
    assert_eq!(inner.offset().y, px(0.));
    assert!(outer.max_offset().y > px(0.));
    assert_eq!(inner.max_offset().y, px(300.));
    (handle, outer, inner)
}

fn draw(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn packet(delta: f32, phase: TouchPhase) -> ScrollEvent {
    ScrollEvent {
        position: point(px(100.), px(150.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
        touch_phase: phase,
        ..Default::default()
    }
}

fn send(handle: AnyWindowHandle, event: ScrollEvent, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(event.to_platform_input(), cx);
    })
    .unwrap();
}

fn assert_outer_stretched(
    outer: &ScrollHandle,
    inner: &ScrollHandle,
    outer_origin: Pixels,
    relative_origin: Pixels,
) {
    let outer_y = outer.bounds().origin.y;
    let inner_y = inner.bounds().origin.y;
    eprintln!(
        "outer_y={outer_y:?}, inner_y={inner_y:?}, outer_origin={outer_origin:?}, relative_origin={relative_origin:?}"
    );
    assert_eq!(inner.offset().y, px(0.));
    assert_eq!(outer.offset().y, px(0.));
    assert!(
        outer_y > outer_origin,
        "a fresh outward gesture with both areas at the top should stretch the outer area"
    );
    assert_eq!(
        inner_y - outer_y,
        relative_origin,
        "the inner viewport should move with its parent, not stretch separately"
    );
}

async fn exercise_fresh_top_gesture(
    first_delta: f32,
    redraw_after_start: bool,
    cx: &mut TestAppContext,
) {
    let (handle, outer, inner) = open_nested(cx).await;
    let outer_origin = outer.bounds().origin.y;
    let relative_origin = inner.bounds().origin.y - outer_origin;
    // Delivering both packets in one update guarantees there is no intervening
    // draw. Zero-delta Started changes no geometry and can precede Moved in the
    // same native frame; event routing must not depend on that redraw timing.
    if redraw_after_start {
        send(handle, packet(first_delta, TouchPhase::Started), cx);
        draw(handle, cx);
        send(handle, packet(30., TouchPhase::Moved), cx);
    } else {
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(packet(first_delta, TouchPhase::Started).to_platform_input(), cx);
            window.dispatch_event(packet(30., TouchPhase::Moved).to_platform_input(), cx);
        })
        .unwrap();
    }
    draw(handle, cx);
    assert_outer_stretched(&outer, &inner, outer_origin, relative_origin);
}

#[gpui_kit::test]
async fn fresh_nonzero_start_stretches_outer_control(cx: &mut TestAppContext) {
    exercise_fresh_top_gesture(30., true, cx).await;
}

#[gpui_kit::test]
async fn zero_start_followed_by_paint_stretches_outer(cx: &mut TestAppContext) {
    exercise_fresh_top_gesture(0., true, cx).await;
}

#[gpui_kit::test]
async fn zero_start_before_next_paint_stretches_outer(cx: &mut TestAppContext) {
    exercise_fresh_top_gesture(0., false, cx).await;
}

fn trace_geometry(stage: &str, outer: &ScrollHandle, inner: &ScrollHandle) {
    eprintln!(
        "{stage}: outer_y={:?}, inner_y={:?}, outer_offset={:?}, inner_offset={:?}",
        outer.bounds().origin.y,
        inner.bounds().origin.y,
        outer.offset().y,
        inner.offset().y,
    );
}

async fn exercise_zero_start_continuation(
    redraw_after_start: bool,
    next_phase: TouchPhase,
    cx: &mut TestAppContext,
) {
    let (handle, outer, inner) = open_nested(cx).await;
    let outer_origin = outer.bounds().origin.y;
    let relative_origin = inner.bounds().origin.y - outer_origin;
    let case = format!("redraw_after_start={redraw_after_start}, next_phase={next_phase:?}");
    trace_geometry(&format!("{case}, baseline"), &outer, &inner);
    if redraw_after_start {
        send(handle, packet(0., TouchPhase::Started), cx);
        draw(handle, cx);
        trace_geometry(&format!("{case}, zero Started painted"), &outer, &inner);
        send(handle, packet(30., next_phase), cx);
    } else {
        cx.update_window(handle, |_, window, cx| {
            window.dispatch_event(packet(0., TouchPhase::Started).to_platform_input(), cx);
            window.dispatch_event(packet(30., next_phase).to_platform_input(), cx);
        })
        .unwrap();
    }
    draw(handle, cx);
    trace_geometry(&format!("{case}, first nonzero painted"), &outer, &inner);
    send(handle, packet(30., TouchPhase::Moved), cx);
    draw(handle, cx);
    trace_geometry(&format!("{case}, second nonzero painted"), &outer, &inner);
    assert_outer_stretched(&outer, &inner, outer_origin, relative_origin);
}

#[gpui_kit::test]
async fn zero_start_with_paint_keeps_later_moves_on_outer(cx: &mut TestAppContext) {
    exercise_zero_start_continuation(true, TouchPhase::Moved, cx).await;
}

#[gpui_kit::test]
async fn zero_start_without_paint_keeps_later_moves_on_outer(cx: &mut TestAppContext) {
    exercise_zero_start_continuation(false, TouchPhase::Moved, cx).await;
}

#[gpui_kit::test]
async fn zero_start_with_paint_then_nonzero_start_stretches_outer(cx: &mut TestAppContext) {
    // macOS maps both MayBegin and Began to Started. A zero MayBegin followed
    // by a nonzero Began must not route differently because a frame happened.
    exercise_zero_start_continuation(true, TouchPhase::Started, cx).await;
}

#[gpui_kit::test]
async fn zero_start_without_paint_then_nonzero_start_stretches_outer(cx: &mut TestAppContext) {
    exercise_zero_start_continuation(false, TouchPhase::Started, cx).await;
}

#[gpui_kit::test]
async fn fresh_inner_end_gesture_scrolls_parent_and_reverse_returns_to_inner(cx: &mut TestAppContext) {
    let (handle, outer, inner) = open_nested(cx).await;
    inner.set_offset(point(px(0.), -inner.max_offset().y));
    draw(handle, cx);
    let inner_end = inner.offset().y;
    send(handle, packet(-30., TouchPhase::Started), cx);
    draw(handle, cx);
    assert_eq!(inner.offset().y, inner_end);
    assert!(outer.offset().y < px(0.), "fresh input at the inner end reaches its parent");
    let parent_offset = outer.offset();
    send(handle, packet(30., TouchPhase::Started), cx);
    draw(handle, cx);
    assert!(inner.offset().y > inner_end, "reversing returns scrolling to the inner area");
    assert_eq!(outer.offset(), parent_offset);
}

#[gpui_kit::test]
async fn acquired_gesture_stays_inner_when_it_reaches_edge(cx: &mut TestAppContext) {
    let (handle, outer, inner) = open_nested(cx).await;
    let inner_origin = inner.bounds().origin.y;
    send(handle, packet(-200., TouchPhase::Started), cx);
    draw(handle, cx);
    assert_eq!(inner.offset().y, px(-200.));
    send(handle, packet(-200., TouchPhase::Moved), cx);
    draw(handle, cx);
    assert_eq!(inner.offset().y, -inner.max_offset().y);
    assert_eq!(outer.offset().y, px(0.));
    assert!(inner.bounds().origin.y < inner_origin, "the acquired inner gesture bounces at its edge");
}

fn settle(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..120 {
        cx.background_executor
            .advance_clock(std::time::Duration::from_millis(16));
        draw(handle, cx);
    }
}

#[gpui_kit::test]
async fn outer_acquired_gesture_releases_on_zero_end(cx: &mut TestAppContext) {
    let (handle, outer, inner) = open_nested(cx).await;
    let outer_origin = outer.bounds().origin.y;
    let relative_origin = inner.bounds().origin.y - outer_origin;
    send(handle, packet(30., TouchPhase::Started), cx);
    draw(handle, cx);
    assert_outer_stretched(&outer, &inner, outer_origin, relative_origin);
    trace_geometry("outer-acquired, before Ended(0)", &outer, &inner);
    send(handle, packet(0., TouchPhase::Ended), cx);
    draw(handle, cx);
    settle(handle, cx);
    trace_geometry("outer-acquired, after Ended(0) and 1920 ms", &outer, &inner);
    assert_eq!(outer.offset().y, px(0.));
    assert_eq!(inner.offset().y, px(0.));
    assert_eq!(
        outer.bounds().origin.y,
        outer_origin,
        "the outer area that acquired the gesture must receive its terminal packet and settle"
    );
    assert_eq!(inner.bounds().origin.y - outer.bounds().origin.y, relative_origin);
}

#[gpui_kit::test]
async fn inner_acquired_gesture_releases_on_zero_end_control(cx: &mut TestAppContext) {
    let (handle, outer, inner) = open_nested(cx).await;
    let outer_origin = outer.bounds().origin.y;
    let inner_origin = inner.bounds().origin.y;
    send(handle, packet(-200., TouchPhase::Started), cx);
    draw(handle, cx);
    send(handle, packet(-200., TouchPhase::Moved), cx);
    draw(handle, cx);
    assert_eq!(inner.offset().y, -inner.max_offset().y);
    assert!(inner.bounds().origin.y < inner_origin);
    trace_geometry("inner-acquired, before Ended(0)", &outer, &inner);
    send(handle, packet(0., TouchPhase::Ended), cx);
    draw(handle, cx);
    settle(handle, cx);
    trace_geometry("inner-acquired, after Ended(0) and 1920 ms", &outer, &inner);
    assert_eq!(outer.offset().y, px(0.));
    assert_eq!(inner.offset().y, -inner.max_offset().y);
    assert_eq!(outer.bounds().origin.y, outer_origin);
    assert_eq!(
        inner.bounds().origin.y,
        inner_origin,
        "the same terminal-packet and frame harness releases an inner-acquired bounce"
    );
}

#[gpui_kit::test]
async fn a_new_child_gesture_retires_the_old_outer_drag(cx: &mut TestAppContext) {
    let (handle, outer, inner) = open_nested(cx).await;
    for (delta, phase) in [
        (30., TouchPhase::Started),
        (-40., TouchPhase::Moved),
        (-20., TouchPhase::Started),
        (0., TouchPhase::Ended),
    ] {
        send(handle, packet(delta, phase), cx);
        draw(handle, cx);
    }
    let outer_before = outer.offset();
    assert_eq!(inner.offset().y, px(-20.));
    cx.background_executor.advance_clock(std::time::Duration::from_millis(300));
    draw(handle, cx);
    send(handle, packet(-10., TouchPhase::Moved), cx);
    draw(handle, cx);
    trace_geometry("after the child hold expires", &outer, &inner);
    assert_eq!(outer.offset(), outer_before, "the retired ancestor cannot take the later packet");
    assert_eq!(inner.offset().y, px(-30.));
}
