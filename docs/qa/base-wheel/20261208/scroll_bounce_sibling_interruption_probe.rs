//! Temporary public-API regression for a later scroll owner's interrupted drag.
//! Earlier siblings can consume Capture before that former owner observes the
//! new Started or Ended. Test both an invisible held boundary and visible stretch.

use gpui_kit::base::ScrollBounce;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, InputEvent as _, Pixels,
    ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, TouchPhase, Window,
    WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};
use std::time::Duration;

#[derive(Clone)]
struct Siblings {
    outer: ScrollHandle,
    earlier: ScrollHandle,
    later: ScrollHandle,
}

impl Render for Siblings {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ScrollBounce::new(
            "sibling-probe-page-bounce",
            &self.outer,
            div()
                .id("sibling-probe-page")
                .w(px(200.))
                .h(px(300.))
                .overflow_y_scroll()
                .track_scroll(&self.outer)
                .child(
                    ScrollBounce::new(
                        "sibling-probe-earlier-bounce",
                        &self.earlier,
                        div()
                            .id("sibling-probe-earlier")
                            .w(px(200.))
                            .h(px(100.))
                            .overflow_y_scroll()
                            .track_scroll(&self.earlier)
                            .child(div().h(px(400.)).w_full()),
                    )
                    .enabled(true),
                )
                .child(
                    ScrollBounce::new(
                        "sibling-probe-later-bounce",
                        &self.later,
                        div()
                            .id("sibling-probe-later")
                            .w(px(200.))
                            .h(px(100.))
                            .overflow_y_scroll()
                            .track_scroll(&self.later)
                            .child(div().h(px(400.)).w_full()),
                    )
                    .enabled(true),
                )
                .child(div().h(px(600.)).w_full()),
        )
        .enabled(true)
    }
}

fn draw(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("refresh sibling probe frame");
    cx.run_until_parked();
}

async fn open_siblings(cx: &mut TestAppContext) -> (AnyWindowHandle, Siblings) {
    cx.update(gpui_kit::init);
    let areas = Siblings {
        outer: ScrollHandle::new(),
        earlier: ScrollHandle::new(),
        later: ScrollHandle::new(),
    };
    let render_areas = areas.clone();
    let (handle, _) = cx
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
                move |_, cx| cx.new(move |_| render_areas),
            )
        })
        .await
        .expect("open isolated sibling probe");
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.activate_window();
    })
    .unwrap();
    cx.run_until_parked();
    areas.later.set_offset(point(px(0.), px(-250.)));
    draw(handle, cx);
    assert_eq!(areas.outer.bounds().origin.y, px(0.));
    assert_eq!(areas.earlier.bounds().origin.y, px(0.));
    assert_eq!(areas.later.bounds().origin.y, px(100.));
    assert_eq!(areas.outer.max_offset().y, px(500.));
    assert_eq!(areas.earlier.max_offset().y, px(300.));
    assert_eq!(areas.later.max_offset().y, px(300.));
    assert!(areas.earlier.bounds().contains(&point(px(100.), px(50.))));
    assert!(areas.later.bounds().contains(&point(px(100.), px(150.))));
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.earlier.offset().y, px(0.));
    assert_eq!(areas.later.offset().y, px(-250.));
    (handle, areas)
}

fn packets(
    handle: AnyWindowHandle,
    events: &[(f32, f32, TouchPhase)],
    cx: &mut TestAppContext,
) {
    cx.update_window(handle, |_, window, cx| {
        for &(y, dy, touch_phase) in events {
            window.dispatch_event(
                ScrollEvent {
                    position: point(px(100.), px(y)),
                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                    touch_phase,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
        }
    })
    .unwrap();
}

fn trace(stage: &str, areas: &Siblings) {
    eprintln!(
        "{stage}: offsets outer={:?} earlier={:?} later={:?}; viewport_y outer={:?} earlier={:?} later={:?}",
        areas.outer.offset().y,
        areas.earlier.offset().y,
        areas.later.offset().y,
        areas.outer.bounds().origin.y,
        areas.earlier.bounds().origin.y,
        areas.later.bounds().origin.y,
    );
}

async fn exercise_interruption(
    initial_delta: f32,
    visible_stretch: bool,
    cx: &mut TestAppContext,
) {
    let (handle, areas) = open_siblings(cx).await;
    let outer_origin = areas.outer.bounds().origin.y;
    let earlier_relative = areas.earlier.bounds().origin.y - outer_origin;
    let later_relative = areas.later.bounds().origin.y - outer_origin;

    packets(handle, &[(150., initial_delta, TouchPhase::Started)], cx);
    draw(handle, cx);
    trace("later gesture acquired", &areas);
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.earlier.offset().y, px(0.));
    assert_eq!(areas.later.offset().y, px(-300.));
    let later_displacement =
        areas.later.bounds().origin.y - areas.outer.bounds().origin.y - later_relative;
    if visible_stretch {
        assert!(later_displacement < px(0.), "the old gesture visibly stretched");
    } else {
        assert_eq!(later_displacement, px(0.), "the old gesture ended exactly at its boundary");
    }

    // Both new events are consumed by the earlier sibling, before the later
    // sibling's ordinary capture listeners can observe them. No paint intervenes.
    packets(
        handle,
        &[
            (50., -20., TouchPhase::Started),
            (50., 0., TouchPhase::Ended),
        ],
        cx,
    );
    draw(handle, cx);
    trace("earlier gesture ended", &areas);
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.earlier.offset().y, px(-20.));
    assert_eq!(areas.later.offset().y, px(-300.));

    for _ in 0..120 {
        cx.executor().advance_clock(Duration::from_millis(16));
        draw(handle, cx);
    }
    trace("after 1920 ms of refreshed frames", &areas);
    assert_eq!(areas.outer.offset().y, px(0.));
    assert_eq!(areas.earlier.offset().y, px(-20.));
    assert_eq!(areas.later.offset().y, px(-300.));
    assert_eq!(areas.outer.bounds().origin.y, outer_origin);
    assert_eq!(areas.earlier.bounds().origin.y - outer_origin, earlier_relative);
    assert_eq!(
        areas.later.bounds().origin.y - outer_origin,
        later_relative,
        "a sibling's fresh start must release the old visible stretch"
    );

    // No Started: after the momentum gap this packet must use fresh edge
    // routing, rather than the later area's interrupted physical drag.
    packets(handle, &[(150., -10., TouchPhase::Moved)], cx);
    draw(handle, cx);
    trace("later phaseless packet", &areas);
    assert_eq!(areas.outer.offset().y, px(-10.), "the parent has room and takes the wheel");
    assert_eq!(areas.earlier.offset().y, px(-20.));
    assert_eq!(areas.later.offset().y, px(-300.));
    assert_eq!(areas.outer.bounds().origin.y, outer_origin);
    assert_eq!(
        areas.earlier.bounds().origin.y - outer_origin,
        earlier_relative + px(-10.)
    );
    assert_eq!(
        areas.later.bounds().origin.y - outer_origin,
        later_relative + px(-10.),
        "the later viewport follows parent scrolling without its own stretch"
    );
}

#[gpui_kit::test]
async fn earlier_sibling_retires_later_drag_at_exact_boundary(cx: &mut TestAppContext) {
    exercise_interruption(-50., false, cx).await;
}

#[gpui_kit::test]
async fn earlier_sibling_releases_later_visible_stretch(cx: &mut TestAppContext) {
    exercise_interruption(-60., true, cx).await;
}
