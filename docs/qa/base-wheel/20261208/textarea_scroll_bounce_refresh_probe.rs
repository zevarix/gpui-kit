//! Temporary public-API diagnostic for the textarea regression added by #4441.
//!
//! Source scenario: zevarix/gpui-kit@9be8874a83859fa2e001a3af2a09e73f0835ace6,
//! crates/base/src/input/base/element.rs,
//! a_bouncing_textarea_keeps_its_gesture_and_hands_on_the_next.
//!
//! Preserve its gesture, release interval, and expected outcomes. The deliberate
//! harness difference is TestWindowExt::render_frame: it explicitly refreshes
//! each frame before drawing, including every spring frame. No private Base
//! fields or production changes are required.

use gpui_kit::base::{ScrollBounce, input::TextareaState};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Context, Entity, InputEvent as _, Pixels,
    ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, TouchPhase, Window, WindowBounds,
    WindowOptions, div, point, prelude::*, px, size,
};
use std::time::Duration;

struct NestedTextarea {
    textarea: Entity<TextareaState>,
    outer: ScrollHandle,
}

impl Render for NestedTextarea {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ScrollBounce::new(
            "textarea-refresh-probe-outer-bounce",
            &self.outer,
            div()
                .id("textarea-refresh-probe-outer")
                .w(px(240.))
                .h(px(300.))
                .overflow_y_scroll()
                .track_scroll(&self.outer)
                .child(div().h(px(100.)))
                .child(div().h(px(120.)).child(self.textarea.clone()))
                .child(div().h(px(600.))),
        )
        .enabled(true)
    }
}

async fn open_nested(
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, Entity<TextareaState>, ScrollHandle) {
    cx.update(gpui_kit::init);
    let value = (1..=40)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let outer = ScrollHandle::new();
    let render_outer = outer.clone();
    let (handle, owner) = cx
        .update(move |cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(240.), px(400.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let textarea = cx.new(|cx| {
                        TextareaState::new(window, cx)
                            .scroll_bounce(true)
                            .default_value(value)
                    });
                    cx.new(move |_| NestedTextarea {
                        textarea,
                        outer: render_outer,
                    })
                },
            )
        })
        .await
        .expect("open isolated textarea scroll probe");
    let textarea = cx.update(|cx| owner.read(cx).textarea.clone());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.activate_window();
    })
    .expect("activate isolated textarea scroll probe");
    cx.run_until_parked();
    draw(handle, cx);
    (handle, textarea, outer)
}

fn draw(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
    })
    .expect("refresh isolated textarea scroll probe");
    cx.run_until_parked();
}

fn swipe(handle: AnyWindowHandle, dy: f32, phase: TouchPhase, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            ScrollEvent {
                position: point(px(100.), px(160.)),
                delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                touch_phase: phase,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .expect("dispatch isolated textarea scroll packet");
    draw(handle, cx);
}

#[derive(Debug)]
struct Geometry {
    textarea_scroll: Pixels,
    text_displacement: Pixels,
    input_bounds: Bounds<Pixels>,
    outer_scroll: Pixels,
}

fn geometry(
    stage: &str,
    textarea: &Entity<TextareaState>,
    outer: &ScrollHandle,
    cx: &mut TestAppContext,
) -> Geometry {
    let geometry = cx.update(|cx| {
        let state = textarea.read(cx);
        let input_bounds = state.input_bounds();
        let text_bounds = state.text_bounds().expect("fresh textarea text geometry");
        Geometry {
            textarea_scroll: state.scroll_offset().y,
            // In this exact candidate, the text origin's y remains unscrolled
            // and receives only the elastic displacement. The input viewport
            // stays fixed. Subtraction also cancels later outer-page movement.
            text_displacement: text_bounds.origin.y - input_bounds.origin.y,
            input_bounds,
            outer_scroll: outer.offset().y,
        }
    });
    eprintln!("{stage}: {geometry:?}");
    geometry
}

#[gpui_kit::test]
async fn a_bouncing_textarea_keeps_its_gesture_and_hands_on_the_next_with_fresh_frames(
    cx: &mut TestAppContext,
) {
    use TouchPhase::{Ended, Moved, Started};

    let (handle, textarea, outer) = open_nested(cx).await;
    let baseline = geometry("baseline", &textarea, &outer, cx);
    assert_eq!(baseline.textarea_scroll, px(0.));
    assert_eq!(baseline.outer_scroll, px(0.));
    assert_eq!(baseline.text_displacement, px(0.));
    assert!(outer.max_offset().y > px(0.), "the enclosing page must overflow");
    assert!(
        baseline.input_bounds.left() <= px(100.)
            && baseline.input_bounds.right() > px(100.)
            && baseline.input_bounds.top() <= px(160.)
            && baseline.input_bounds.bottom() > px(160.),
        "the upstream packet position must hit the textarea: {:?}",
        baseline.input_bounds
    );

    swipe(handle, -40., Started, cx);
    for _ in 0..40 {
        swipe(handle, -40., Moved, cx);
    }
    let held = geometry("gesture held at textarea end", &textarea, &outer, cx);
    assert!(held.textarea_scroll < px(0.), "the textarea scrolled to its end");
    assert!(
        held.text_displacement < px(0.),
        "the rest of the acquired gesture stretched the textarea edge"
    );
    assert_eq!(held.outer_scroll, px(0.), "the enclosing page kept still");

    swipe(handle, 0., Ended, cx);
    geometry("Ended packet painted", &textarea, &outer, cx);
    for frame in 1..=120 {
        cx.executor().advance_clock(Duration::from_millis(16));
        draw(handle, cx);
        if matches!(frame, 1 | 30 | 60 | 120) {
            geometry(&format!("release frame {frame}"), &textarea, &outer, cx);
        }
    }
    let settled = geometry("release settled", &textarea, &outer, cx);
    assert_eq!(settled.text_displacement, px(0.), "the edge sprang back");
    assert_eq!(settled.textarea_scroll, held.textarea_scroll);
    assert_eq!(settled.outer_scroll, px(0.), "release did not scroll the page");

    swipe(handle, -40., Started, cx);
    geometry("new Started packet painted", &textarea, &outer, cx);
    swipe(handle, -40., Moved, cx);
    let handed_on = geometry("new gesture handed to page", &textarea, &outer, cx);
    assert!(
        handed_on.outer_scroll < px(0.),
        "a new gesture from the textarea end scrolls its enclosing page"
    );
    assert_eq!(
        handed_on.text_displacement,
        px(0.),
        "the new gesture does not stretch the textarea"
    );
    assert_eq!(handed_on.textarea_scroll, held.textarea_scroll);
}
