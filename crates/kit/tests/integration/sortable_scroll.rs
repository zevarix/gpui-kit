use std::time::Duration;

use gpui_kit::base::ScrollBounce;
use gpui_kit::component::{
    button::Button,
    h_flex,
    scroll::ScrollableElement as _,
    sortable::{Sortable, SortableItem, SortableMove, SortablePlacement},
    v_flex,
};
use gpui_kit::test::{TestEventExt, TestQueryExt, TestSupportExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, InputEvent as _,
    KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseUpEvent, Pixels, Point, ScrollDelta,
    ScrollHandle, TestAppContext, Window, WindowBounds, WindowOptions, div, point, prelude::*, px,
    size,
};

struct ScrollFixture {
    rows: Vec<usize>,
    scroll: ScrollHandle,
    requests: Vec<SortableMove>,
    bind_scroll: bool,
    mounted: bool,
    disabled: bool,
    disabled_source: bool,
    has_handler: bool,
    accept_requests: bool,
    clip_height: Option<Pixels>,
    interactive_content: bool,
}

impl Default for ScrollFixture {
    fn default() -> Self {
        Self {
            rows: (0..16).collect(),
            scroll: ScrollHandle::new(),
            requests: Vec::new(),
            bind_scroll: true,
            mounted: true,
            disabled: false,
            disabled_source: false,
            has_handler: true,
            accept_requests: true,
            clip_height: None,
            interactive_content: false,
        }
    }
}

fn row_id(id: usize) -> ElementId {
    ("row", id).into()
}

fn apply_move(rows: &mut Vec<usize>, movement: &SortableMove) {
    let source = rows
        .iter()
        .position(|id| row_id(*id) == *movement.item())
        .expect("source remains owned");
    let row = rows.remove(source);
    let target = rows
        .iter()
        .position(|id| row_id(*id) == *movement.target())
        .expect("target remains owned");
    rows.insert(
        target + usize::from(movement.placement() == SortablePlacement::After),
        row,
    );
}

impl Render for ScrollFixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .items_start()
            .p_4()
            .gap_4()
            .child(
                div()
                    .id("viewport")
                    .test_support()
                    .w(px(320.))
                    .h(px(176.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .when(self.mounted, |viewport| {
                        viewport.child(
                            Sortable::new("rows")
                                .disabled(self.disabled)
                                .when(self.bind_scroll, |sortable| {
                                    sortable.scroll_handle(&self.scroll)
                                })
                                .items(self.rows.iter().map(|id| {
                                    SortableItem::new(row_id(*id))
                                        .accessibility_label(format!("Row {id}"))
                                        .disabled(self.disabled_source && *id == 0)
                                        .child(
                                            div()
                                                .h(px(40.))
                                                .when(self.interactive_content, |row| {
                                                    row.child(
                                                        Button::new("edit")
                                                            .label(format!("Edit row {id}")),
                                                    )
                                                })
                                                .when(!self.interactive_content, |row| {
                                                    row.child(format!("Row {id}"))
                                                }),
                                        )
                                }))
                                .when(self.has_handler, |sortable| {
                                    sortable.on_reorder(cx.listener(
                                        |this, movement: &SortableMove, _, cx| {
                                            this.requests.push(movement.clone());
                                            if this.accept_requests {
                                                apply_move(&mut this.rows, movement);
                                            }
                                            cx.notify();
                                        },
                                    ))
                                }),
                        )
                    })
                    .map(|viewport| {
                        div()
                            .id("clip")
                            .test_support()
                            .w(px(320.))
                            .flex_shrink_0()
                            .when_some(self.clip_height, |clip, height| {
                                clip.h(height).overflow_hidden()
                            })
                            .child(viewport)
                    }),
            )
            .child(
                div()
                    .id("outside")
                    .test_support()
                    .w(px(320.))
                    .h(px(40.))
                    .when(self.interactive_content, |outside| {
                        outside.child(Button::new("outside-control").label("Outside control"))
                    })
                    .when(!self.interactive_content, |outside| {
                        outside.child("Outside the list")
                    }),
            )
    }
}

async fn open_fixture(
    cx: &mut TestAppContext,
    configure: impl FnOnce(&mut ScrollFixture),
) -> (AnyWindowHandle, Entity<ScrollFixture>) {
    let mut fixture = ScrollFixture::default();
    configure(&mut fixture);
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(520.), px(420.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| fixture),
            )
        })
        .await
        .expect("open scrollable Sortable window");
    activate(handle, cx);
    (handle, content)
}

fn activate(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.activate_window();
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.is_window_active());
    })
    .unwrap();
    cx.run_until_parked();
}

fn begin_drag(window: &mut Window, label: &str, cx: &mut App) {
    let start = window.find_by_label(label).bounds().center();
    window.pointer_down(start, MouseButton::Left, cx);
    window.pointer_move(start + point(px(12.), px(0.)), Some(MouseButton::Left), cx);
    assert!(cx.has_active_drag(), "the handle starts a native drag");
}

fn edge(bounds: Bounds<Pixels>, bottom: bool) -> Point<Pixels> {
    point(
        bounds.center().x,
        if bottom {
            bounds.bottom() - px(2.)
        } else {
            bounds.top() + px(2.)
        },
    )
}

fn frames(handle: AnyWindowHandle, count: usize, cx: &mut TestAppContext) {
    cx.run_until_parked();
    for _ in 0..count {
        cx.background_executor
            .advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.simulate_next_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn settle(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    // Finish deferred focus recovery and its layout without advancing timers.
    for _ in 0..2 {
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.simulate_next_frame(cx);
        })
        .unwrap();
    }
    cx.run_until_parked();
}

fn no_indicator(window: &Window) {
    assert!(
        window
            .find_all("insertion-indicator")
            .iter()
            .all(|indicator| !indicator.visible())
    );
}

#[gpui_kit::test]
async fn stationary_pointer_scrolls_and_retargets_before_drop(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |_| {}).await;
    let (pointer, first_indicator) = cx
        .update_window(handle, |_, window, cx| {
            let pointer = edge(window.find("viewport").bounds(), true);
            begin_drag(window, "Reorder Row 0", cx);
            window.pointer_move(pointer, Some(MouseButton::Left), cx);
            assert_eq!(content.read(cx).scroll.offset().y, px(0.));
            let indicator = window.find("insertion-indicator");
            assert!(indicator.visible());
            (pointer, indicator.path().to_vec())
        })
        .unwrap();
    // No further pointer event occurs before these frames and assertions.
    frames(handle, 10, cx);
    cx.update_window(handle, |_, window, cx| {
        assert!(content.read(cx).scroll.offset().y < px(-100.));
        assert!(content.read(cx).requests.is_empty());
        let indicator = window.find("insertion-indicator");
        assert!(indicator.visible(), "feedback follows newly revealed rows");
        assert_ne!(indicator.path(), first_indicator.as_slice());
        assert!(
            (indicator.bounds().top() - pointer.y).abs() <= px(42.),
            "the insertion line stays near the stationary pointer"
        );
        window.pointer_up(pointer, MouseButton::Left, cx);
        let state = content.read(cx);
        assert_eq!(state.requests.len(), 1);
        assert_eq!(state.requests[0].item(), &row_id(0));
        assert!(state.rows.iter().position(|id| *id == 0).unwrap() >= 6);
        assert_eq!(
            state
                .rows
                .iter()
                .copied()
                .filter(|id| *id != 0)
                .collect::<Vec<_>>(),
            (1..16).collect::<Vec<_>>()
        );
        assert!(!cx.has_active_drag());
        no_indicator(window);
    })
    .unwrap();
    settle(handle, cx);
    let stopped = cx.update(|cx| content.read(cx).scroll.offset());
    frames(handle, 8, cx);
    cx.update(|cx| {
        assert_eq!(content.read(cx).scroll.offset(), stopped);
        assert_eq!(content.read(cx).requests.len(), 1);
    });
}

#[gpui_kit::test]
async fn clipping_defines_the_visible_auto_scroll_edge(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |fixture| fixture.clip_height = Some(px(100.))).await;
    let pointer = cx
        .update_window(handle, |_, window, cx| {
            let viewport = content.read(cx).scroll.bounds();
            let clip = window.find("clip").bounds();
            let pointer = edge(clip, true);
            assert!(viewport.bottom() > clip.bottom() + px(16.));
            assert_eq!(
                gpui_kit::base::AutoScroll::compute_delta(pointer.y, viewport),
                None,
                "the raw tracked bounds alone would miss the visible edge"
            );
            begin_drag(window, "Reorder Row 0", cx);
            window.pointer_move(pointer, Some(MouseButton::Left), cx);
            pointer
        })
        .unwrap();
    frames(handle, 6, cx);
    cx.update_window(handle, |_, window, cx| {
        assert!(content.read(cx).scroll.offset().y < px(-80.));
        assert!(content.read(cx).requests.is_empty());
        assert!(window.find("insertion-indicator").visible());
        window.pointer_up(pointer, MouseButton::Left, cx);
        let state = content.read(cx);
        assert_eq!(state.requests.len(), 1);
        assert_eq!(state.requests[0].item(), &row_id(0));
        assert!(state.rows.iter().position(|id| *id == 0).unwrap() >= 3);
        assert!(!cx.has_active_drag());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn release_after_offset_change_uses_unpainted_geometry(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |_| {}).await;
    cx.update_window(handle, |_, window, cx| {
        let pointer = edge(window.find("viewport").bounds(), true);
        begin_drag(window, "Reorder Row 0", cx);
        window.pointer_move(pointer, Some(MouseButton::Left), cx);
        let fourth_center = window.find(row_id(4)).bounds().center().y;
        let fifth_center = window.find(row_id(5)).bounds().center().y;
        assert!(window.find(row_id(3)).bounds().center().y < pointer.y);
        assert!(pointer.y < fourth_center);

        // App::flush_effects may draw after a timer update. Keep the owner's
        // real offset change and release inside this one window update, with
        // no refresh or draw between them, to exercise genuinely stale bounds.
        let scroll = content.read(cx).scroll.clone();
        let previous = scroll.offset();
        let changed = point(previous.x, previous.y - px(40.));
        scroll.set_offset(changed);
        let translation = changed.y - previous.y;
        assert!(fourth_center + translation < pointer.y);
        assert!(pointer.y < fifth_center + translation);
        window.dispatch_event(
            MouseUpEvent {
                position: pointer,
                button: MouseButton::Left,
                click_count: 1,
                modifiers: Default::default(),
            }
            .to_platform_input(),
            cx,
        );
        let state = content.read(cx);
        assert_eq!(state.requests.len(), 1);
        assert_eq!(state.requests[0].target(), &row_id(4));
        assert_eq!(state.requests[0].placement(), SortablePlacement::After);
        assert_eq!(state.rows[4], 0);
        assert!(!cx.has_active_drag());
        window.render_frame(cx);
        no_indicator(window);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn keyboard_destinations_are_revealed_without_continuous_scrolling(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for ending in ["accepted", "ignored", "escape", "tab"] {
        let (handle, content) = open_fixture(cx, |fixture| {
            fixture.accept_requests = ending != "ignored";
        })
        .await;
        cx.update_window(handle, |_, window, cx| {
            window.within(row_id(0)).click("handle", cx);
            for _ in 0..9 {
                window.press("down", cx);
            }
        })
        .unwrap();
        settle(handle, cx);
        let stopped = cx
            .update_window(handle, |_, window, cx| {
                assert!(content.read(cx).requests.is_empty());
                assert!(content.read(cx).scroll.offset().y < px(0.));
                assert!(window.find("insertion-indicator").visible());
                assert_eq!(window.find_by_label("Reorder Row 0").focused(), Some(true));
                content.read(cx).scroll.offset()
            })
            .unwrap();
        frames(handle, 8, cx);
        cx.update_window(handle, |_, window, cx| {
            assert_eq!(content.read(cx).scroll.offset(), stopped);
            window.press(
                match ending {
                    "escape" => "escape",
                    "tab" => "tab",
                    _ => "enter",
                },
                cx,
            );
        })
        .unwrap();
        settle(handle, cx);
        cx.update_window(handle, |_, window, cx| {
            let state = content.read(cx);
            assert_eq!(
                state.requests.len(),
                usize::from(matches!(ending, "accepted" | "ignored"))
            );
            if ending == "accepted" {
                assert_eq!(state.rows[9], 0);
            } else {
                assert_eq!(state.rows, (0..16).collect::<Vec<_>>());
            }
            let source = window.find_by_label("Reorder Row 0");
            if ending == "tab" {
                assert_ne!(source.focused(), Some(true));
                let target = window.find_by_label("Reorder Row 1");
                let viewport = window.find("viewport").bounds();
                assert_eq!(target.focused(), Some(true));
                assert!(target.bounds().top() >= viewport.top());
                assert!(target.bounds().bottom() <= viewport.bottom());
                assert!(
                    source.bounds().bottom() <= viewport.top(),
                    "focus departure reveals the new row, not the old source"
                );
            } else {
                assert_eq!(source.focused(), Some(true));
                assert!(
                    source.visible(),
                    "{ending} leaves the focused source visible"
                );
            }
            no_indicator(window);
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn focus_departure_reveals_the_new_row_and_leaves_outside_targets_alone(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    for case in ["next child", "previous child", "outside control"] {
        let (handle, content) = open_fixture(cx, |fixture| {
            fixture.interactive_content = true;
        })
        .await;
        let source = usize::from(case == "previous child");
        cx.update_window(handle, |_, window, cx| {
            window.within(row_id(source)).click("handle", cx);
            for _ in 0..9 {
                window.press("down", cx);
            }
        })
        .unwrap();
        settle(handle, cx);
        let stopped = cx
            .update_window(handle, |_, window, cx| {
                let viewport = window.find("viewport").bounds();
                assert!(
                    window.find_by_label("Edit row 0").bounds().bottom() < viewport.top(),
                    "{case}: the next focus target starts clipped"
                );
                assert!(content.read(cx).requests.is_empty());
                assert!(window.find("insertion-indicator").visible());
                let stopped = content.read(cx).scroll.offset();
                window.press(
                    if case == "next child" {
                        "tab"
                    } else {
                        "shift-tab"
                    },
                    cx,
                );
                stopped
            })
            .unwrap();
        settle(handle, cx);
        cx.update_window(handle, |_, window, cx| {
            let state = content.read(cx);
            assert!(state.requests.is_empty(), "{case}");
            assert_eq!(state.rows, (0..16).collect::<Vec<_>>(), "{case}");
            no_indicator(window);
            let source = window.find_by_label(&format!("Reorder Row {source}"));
            assert_ne!(source.focused(), Some(true), "{case}");
            if case == "outside control" {
                assert_eq!(
                    window.find_by_label("Outside control").focused(),
                    Some(true)
                );
                assert_eq!(
                    state.scroll.offset(),
                    stopped,
                    "leaving the container must not restore its source"
                );
            } else {
                let target = window.find_by_label("Edit row 0");
                let viewport = window.find("viewport").bounds();
                assert_eq!(target.focused(), Some(true), "{case}");
                assert!(target.bounds().top() >= viewport.top(), "{case}");
                assert!(target.bounds().bottom() <= viewport.bottom(), "{case}");
                assert!(target.visible(), "{case}");
            }
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn edge_scrolling_clamps_and_restarts_in_the_opposite_direction(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |_| {}).await;
    cx.update_window(handle, |_, window, cx| {
        begin_drag(window, "Reorder Row 0", cx);
        window.pointer_move(
            edge(window.find("viewport").bounds(), true),
            Some(MouseButton::Left),
            cx,
        );
    })
    .unwrap();
    frames(handle, 80, cx);
    let bottom = cx.update(|cx| {
        let scroll = &content.read(cx).scroll;
        assert!(scroll.max_offset().y > px(0.));
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        scroll.offset()
    });
    frames(handle, 8, cx);
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(content.read(cx).scroll.offset(), bottom);
        window.pointer_move(
            edge(window.find("viewport").bounds(), false),
            Some(MouseButton::Left),
            cx,
        );
    })
    .unwrap();
    frames(handle, 8, cx);
    cx.update_window(handle, |_, window, cx| {
        assert!(content.read(cx).scroll.offset().y > bottom.y);
        assert!(content.read(cx).scroll.offset().y < px(0.));
        window.press("escape", cx);
        assert!(content.read(cx).requests.is_empty());
        no_indicator(window);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn leaving_the_viewport_stops_scrolling_and_reentry_resumes(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |_| {}).await;
    let pointer = cx
        .update_window(handle, |_, window, cx| {
            begin_drag(window, "Reorder Row 0", cx);
            let pointer = edge(window.find("viewport").bounds(), true);
            window.pointer_move(pointer, Some(MouseButton::Left), cx);
            pointer
        })
        .unwrap();
    frames(handle, 4, cx);
    let stopped = cx
        .update_window(handle, |_, window, cx| {
            assert!(content.read(cx).scroll.offset().y < px(0.));
            let outside = point(
                window.find("viewport").bounds().right() + px(24.),
                pointer.y,
            );
            window.pointer_move(outside, Some(MouseButton::Left), cx);
            no_indicator(window);
            content.read(cx).scroll.offset()
        })
        .unwrap();
    frames(handle, 8, cx);
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(content.read(cx).scroll.offset(), stopped);
        window.pointer_move(pointer, Some(MouseButton::Left), cx);
    })
    .unwrap();
    frames(handle, 4, cx);
    cx.update_window(handle, |_, window, cx| {
        assert!(content.read(cx).scroll.offset().y < stopped.y);
        let outside = window.find("outside").bounds().center();
        window.pointer_up(outside, MouseButton::Left, cx);
        assert!(content.read(cx).requests.is_empty());
    })
    .unwrap();
    frames(handle, 4, cx);
    cx.update_window(handle, |_, window, _| no_indicator(window))
        .unwrap();
}

#[gpui_kit::test]
async fn cancellation_and_owner_changes_stop_edge_scroll(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for change in [
        "escape",
        "outside release",
        "remove source",
        "disable source",
        "disable list",
        "remove callback",
        "remove scroll binding",
        "unmount",
        "external stop",
    ] {
        let (handle, content) = open_fixture(cx, |_| {}).await;
        cx.update_window(handle, |_, window, cx| {
            begin_drag(window, "Reorder Row 0", cx);
            window.pointer_move(
                edge(window.find("viewport").bounds(), true),
                Some(MouseButton::Left),
                cx,
            );
        })
        .unwrap();
        frames(handle, 4, cx);
        cx.update_window(handle, |_, window, cx| {
            assert!(content.read(cx).scroll.offset().y < px(0.), "{change}");
            match change {
                "escape" => window.press("escape", cx),
                "outside release" => {
                    let outside = window.find("outside").bounds().center();
                    window.pointer_up(outside, MouseButton::Left, cx);
                }
                "external stop" => {
                    cx.stop_active_drag(window);
                }
                _ => content.update(cx, |this, cx| {
                    match change {
                        "remove source" => this.rows.retain(|id| *id != 0),
                        "disable source" => this.disabled_source = true,
                        "disable list" => this.disabled = true,
                        "remove callback" => this.has_handler = false,
                        "remove scroll binding" => this.bind_scroll = false,
                        "unmount" => this.mounted = false,
                        _ => unreachable!(),
                    }
                    cx.notify();
                }),
            }
            window.render_frame(cx);
        })
        .unwrap();
        settle(handle, cx);
        let stopped = cx.update(|cx| content.read(cx).scroll.offset());
        frames(handle, 8, cx);
        cx.update_window(handle, |_, window, cx| {
            assert_eq!(content.read(cx).scroll.offset(), stopped, "{change}");
            assert!(content.read(cx).requests.is_empty(), "{change}");
            if change != "remove scroll binding" {
                no_indicator(window);
            }
            cx.stop_active_drag(window);
            window.remove_window();
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn unbound_or_short_lists_do_not_auto_scroll(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for long in [true, false] {
        let (handle, content) = open_fixture(cx, |fixture| {
            fixture.bind_scroll = !long;
            if !long {
                fixture.rows.truncate(2);
            }
        })
        .await;
        cx.update_window(handle, |_, window, cx| {
            begin_drag(window, "Reorder Row 0", cx);
            window.pointer_move(
                edge(window.find("viewport").bounds(), true),
                Some(MouseButton::Left),
                cx,
            );
        })
        .unwrap();
        frames(handle, 8, cx);
        cx.update_window(handle, |_, window, cx| {
            assert_eq!(content.read(cx).scroll.offset(), point(px(0.), px(0.)));
            assert!(content.read(cx).requests.is_empty());
            window.press("escape", cx);
        })
        .unwrap();
    }
}

struct Group {
    id: &'static str,
    rows: Vec<usize>,
    scroll: ScrollHandle,
}

struct GroupedScrollFixture {
    groups: Vec<Group>,
    scroll: ScrollHandle,
    separate_viewports: bool,
    interactive_content: bool,
    group_requests: usize,
    row_requests: Vec<(&'static str, SortableMove)>,
}

impl GroupedScrollFixture {
    fn new(separate_viewports: bool) -> Self {
        Self {
            groups: ["North", "South", "West"]
                .map(|id| Group {
                    id,
                    rows: (0..16).collect(),
                    scroll: ScrollHandle::new(),
                })
                .into(),
            scroll: ScrollHandle::new(),
            separate_viewports,
            interactive_content: false,
            group_requests: 0,
            row_requests: Vec::new(),
        }
    }
}

impl Render for GroupedScrollFixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().size_full().items_start().p_4().child(
            div()
                .id("group-viewport")
                .test_support()
                .w(px(360.))
                .h(px(240.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(
                    Sortable::new("groups")
                        .scroll_handle(&self.scroll)
                        .items(self.groups.iter().map(|group| {
                            let group_id = group.id;
                            SortableItem::new(group_id)
                                .accessibility_label(group_id)
                                .child(
                                v_flex().child(div().h(px(32.)).child(group_id)).child(
                                    div()
                                        .id("row-viewport")
                                        .test_support()
                                        .when(self.separate_viewports, |viewport| {
                                            viewport
                                                .h(px(160.))
                                                .overflow_y_scroll()
                                                .track_scroll(&group.scroll)
                                        })
                                        .child(
                                            Sortable::new("rows")
                                                .scroll_handle(if self.separate_viewports {
                                                    &group.scroll
                                                } else {
                                                    &self.scroll
                                                })
                                                .items(group.rows.iter().map(|id| {
                                                    SortableItem::new(row_id(*id))
                                                        .accessibility_label(format!(
                                                            "{group_id} row {id}"
                                                        ))
                                                        .child(
                                                            div().h(px(40.)).when(
                                                                self.interactive_content,
                                                                |row| {
                                                                    row.child(
                                                                        Button::new("edit")
                                                                            .label(format!(
                                                                                "Edit {group_id} row {id}"
                                                                            )),
                                                                    )
                                                                },
                                                            ).when(!self.interactive_content, |row| {
                                                                row.child(format!("Row {id}"))
                                                            }),
                                                        )
                                                }))
                                                .on_reorder(cx.listener(
                                                    move |this, movement: &SortableMove, _, cx| {
                                                        this.row_requests
                                                            .push((group_id, movement.clone()));
                                                        let group = this
                                                            .groups
                                                            .iter_mut()
                                                            .find(|group| group.id == group_id)
                                                            .unwrap();
                                                        apply_move(&mut group.rows, movement);
                                                        cx.notify();
                                                    },
                                                )),
                                        ),
                                ),
                            )
                        }))
                        .on_reorder(cx.listener(|this, _, _, cx| {
                            this.group_requests += 1;
                            cx.notify();
                        })),
                ),
        )
    }
}

#[gpui_kit::test]
async fn nested_drag_scrolls_exactly_its_selected_ancestor(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for separate_viewports in [false, true] {
        let (handle, content) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(520.), px(420.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| GroupedScrollFixture::new(separate_viewports)),
                )
            })
            .await
            .expect("open nested scrolling window");
        activate(handle, cx);
        let (pointer, delta) = cx
            .update_window(handle, |_, window, cx| {
                begin_drag(window, "Reorder North row 0", cx);
                let viewport = if separate_viewports {
                    window.within("North").find("row-viewport").bounds()
                } else {
                    window.find("group-viewport").bounds()
                };
                let pointer = edge(viewport, true);
                window.pointer_move(pointer, Some(MouseButton::Left), cx);
                let delta = gpui_kit::base::AutoScroll::compute_delta(pointer.y, viewport)
                    .expect("edge requests a scroll step");
                (pointer, delta)
            })
            .unwrap();
        frames(handle, 1, cx);
        cx.update(|cx| {
            let state = content.read(cx);
            let selected = if separate_viewports {
                &state.groups[0].scroll
            } else {
                &state.scroll
            };
            assert_eq!(
                selected.offset().y,
                -delta,
                "a shared ancestor is advanced once, by the source gesture"
            );
            if separate_viewports {
                assert_eq!(state.scroll.offset().y, px(0.));
            }
            assert_eq!(state.groups[1].scroll.offset().y, px(0.));
            assert_eq!(state.groups[2].scroll.offset().y, px(0.));
        });
        frames(handle, 7, cx);
        cx.update_window(handle, |_, window, cx| {
            window.pointer_up(pointer, MouseButton::Left, cx);
            let state = content.read(cx);
            assert_eq!(state.group_requests, 0);
            assert_eq!(state.row_requests.len(), 1);
            assert_eq!(state.row_requests[0].0, "North");
            assert_eq!(state.row_requests[0].1.item(), &row_id(0));
            assert!(state.groups[0].rows.iter().position(|id| *id == 0).unwrap() >= 4);
            assert_eq!(state.groups[1].rows, (0..16).collect::<Vec<_>>());
            assert_eq!(state.groups[2].rows, (0..16).collect::<Vec<_>>());
            no_indicator(window);
        })
        .unwrap();
        settle(handle, cx);
        if separate_viewports {
            let (pointer, inner_offsets) = cx
                .update_window(handle, |_, window, cx| {
                    let inner_offsets = content
                        .read(cx)
                        .groups
                        .iter()
                        .map(|group| group.scroll.offset())
                        .collect::<Vec<_>>();
                    begin_drag(window, "Reorder North", cx);
                    let pointer = edge(window.find("group-viewport").bounds(), true);
                    window.pointer_move(pointer, Some(MouseButton::Left), cx);
                    (pointer, inner_offsets)
                })
                .unwrap();
            frames(handle, 5, cx);
            cx.update_window(handle, |_, window, cx| {
                assert!(content.read(cx).scroll.offset().y < px(0.));
                assert_eq!(
                    content
                        .read(cx)
                        .groups
                        .iter()
                        .map(|group| group.scroll.offset())
                        .collect::<Vec<_>>(),
                    inner_offsets,
                    "a group drag must not scroll its child viewports"
                );
                window.pointer_up(pointer, MouseButton::Left, cx);
                assert_eq!(content.read(cx).group_requests, 1);
                assert_eq!(content.read(cx).row_requests.len(), 1);
                no_indicator(window);
            })
            .unwrap();
            settle(handle, cx);
            cx.update_window(handle, |_, window, _| {
                let source = window.find_by_label("Reorder North");
                assert_eq!(source.focused(), Some(true));
                assert!(source.visible());
            })
            .unwrap();
        } else {
            // The preceding child drag reveals the centered group handle.
            // Returning from keyboard sorting must keep that handle fully in
            // view even when the whole group is taller than the viewport.
            cx.update_window(handle, |_, window, cx| {
                let source = window.find_by_label("Reorder North");
                assert!(source.visible());
                let position = source.bounds().center();
                window.pointer_down(position, MouseButton::Left, cx);
                window.pointer_up(position, MouseButton::Left, cx);
                window.press("down", cx);
                window.press("escape", cx);
            })
            .unwrap();
            settle(handle, cx);
            cx.update_window(handle, |_, window, cx| {
                let source = window.find_by_label("Reorder North");
                let viewport = window.find("group-viewport").bounds();
                assert_eq!(source.focused(), Some(true));
                assert!(source.visible());
                assert!(source.bounds().top() >= viewport.top());
                assert!(source.bounds().bottom() <= viewport.bottom());
                assert_eq!(content.read(cx).group_requests, 0);
                assert_eq!(content.read(cx).row_requests.len(), 1);
                no_indicator(window);
            })
            .unwrap();
        }
    }
}

#[gpui_kit::test]
async fn nested_focus_reveal_uses_the_nearest_sortable_scroll_owner(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for case in ["shared child", "separate child", "shared group"] {
        let separate_viewports = case == "separate child";
        let group_source = case == "shared group";
        let (handle, content) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(520.), px(420.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        cx.new(|_| GroupedScrollFixture {
                            interactive_content: true,
                            ..GroupedScrollFixture::new(separate_viewports)
                        })
                    },
                )
            })
            .await
            .expect("open nested focus window");
        activate(handle, cx);
        cx.update_window(handle, |_, window, cx| {
            if group_source {
                // Start with the oversized group's centered handle visible.
                content.read(cx).scroll.set_offset(point(px(0.), px(-200.)));
                window.render_frame(cx);
                let source = window.find_by_label("Reorder North");
                assert!(source.visible());
                let position = source.bounds().center();
                window.pointer_down(position, MouseButton::Left, cx);
                window.pointer_up(position, MouseButton::Left, cx);
                window.press("down", cx);
            } else {
                window.within("North").within(row_id(0)).click("handle", cx);
                for _ in 0..9 {
                    window.press("down", cx);
                }
            }
        })
        .unwrap();
        settle(handle, cx);
        let label = if group_source {
            "Reorder North row 0"
        } else {
            "Edit North row 0"
        };
        let outer_offset = cx
            .update_window(handle, |_, window, cx| {
                let viewport = window
                    .within("North")
                    .find("row-viewport")
                    .bounds()
                    .intersect(&window.find("group-viewport").bounds());
                assert!(
                    window.find_by_label(label).bounds().bottom() < viewport.top(),
                    "{case}: target starts clipped"
                );
                let outer_offset = content.read(cx).scroll.offset();
                window.press("tab", cx);
                outer_offset
            })
            .unwrap();
        settle(handle, cx);
        frames(handle, 3, cx);
        cx.update_window(handle, |_, window, cx| {
            let target = window.find_by_label(label);
            let viewport = window
                .within("North")
                .find("row-viewport")
                .bounds()
                .intersect(&window.find("group-viewport").bounds());
            assert_eq!(target.focused(), Some(true), "{case}");
            assert!(target.bounds().top() >= viewport.top(), "{case}");
            assert!(target.bounds().bottom() <= viewport.bottom(), "{case}");
            assert!(target.visible(), "{case}");
            let state = content.read(cx);
            assert_eq!(state.group_requests, 0, "{case}");
            assert!(state.row_requests.is_empty(), "{case}");
            for group in &state.groups {
                assert_eq!(group.rows, (0..16).collect::<Vec<_>>(), "{case}");
            }
            if separate_viewports {
                assert_eq!(
                    state.scroll.offset(),
                    outer_offset,
                    "a child focus reveal must not scroll the outer viewport"
                );
                assert_eq!(state.groups[0].scroll.offset().y, px(0.));
            } else {
                assert!(
                    !window.find_by_label("Reorder North").visible(),
                    "the outer group must not recenter after revealing its child"
                );
            }
            assert_eq!(state.groups[1].scroll.offset().y, px(0.));
            assert_eq!(state.groups[2].scroll.offset().y, px(0.));
            no_indicator(window);
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn nested_focus_departure_repaints_without_an_unrelated_refresh(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(520.), px(420.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| {
                        let mut fixture = GroupedScrollFixture::new(false);
                        fixture.interactive_content = true;
                        for group in &mut fixture.groups {
                            group.rows = (0..6).collect();
                        }
                        fixture
                    })
                },
            )
        })
        .await
        .expect("open nested focus invalidation window");
    activate(handle, cx);
    cx.update_window(handle, |_, window, cx| {
        let viewport = window.find("group-viewport").bounds();
        let source = window.find_by_label("Reorder South row 1").bounds();
        content
            .read(cx)
            .scroll
            .set_offset(point(px(0.), viewport.top() + px(40.) - source.top()));
        window.render_frame(cx);
        assert!(window.find_by_label("Reorder South row 1").visible());
        window.within("South").within(row_id(1)).click("handle", cx);
        for _ in 0..10 {
            window.press("down", cx);
        }
        assert!(window.find("insertion-indicator").visible());
        assert_eq!(
            window.find_by_label("Reorder South row 1").focused(),
            Some(true)
        );
    })
    .unwrap();
    // Drain the begin/step notifications before the focus departure, so an
    // older pending update cannot accidentally repaint the cancellation.
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        // Root handles Tab before Sortable's raw key listener. Dispatch the
        // native key pair without the test helper's extra forced redraw:
        // cancellation must schedule its own update after focus leaves.
        let key = Keystroke::parse_with_os("tab", cx.platform_info().os).unwrap();
        window.dispatch_event(
            KeyDownEvent {
                keystroke: key.clone(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(KeyUpEvent { keystroke: key }.to_platform_input(), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(
            window.find_by_label("Edit South row 1").focused(),
            Some(true)
        );
        no_indicator(window);
        let state = content.read(cx);
        assert_eq!(state.group_requests, 0);
        assert!(state.row_requests.is_empty());
        for group in &state.groups {
            assert_eq!(group.rows, (0..6).collect::<Vec<_>>());
        }
    })
    .unwrap();
}

#[derive(Default)]
struct WheelScrollFixture {
    outer: ScrollHandle,
    inner: ScrollHandle,
}

impl Render for WheelScrollFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let list = div()
            .id("wheel-inner")
            .test_support()
            .relative()
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.inner)
            .child(
                Sortable::new("wheel-rows")
                    .scroll_handle(&self.inner)
                    .items((0..16).map(|id| {
                        SortableItem::new(row_id(id))
                            .accessibility_label(format!("wheel row {id}"))
                            .child(div().h(px(40.)).child(format!("Row {id}")))
                    }))
                    .on_reorder(|_, _, _| {}),
            )
            .map(|viewport| {
                v_flex()
                    .relative()
                    .h(px(160.))
                    .w_full()
                    .min_h_0()
                    .overflow_hidden()
                    .child(ScrollBounce::new("inner-bounce", &self.inner, viewport))
                    .vertical_scrollbar(&self.inner)
            });

        v_flex().size_full().p_4().child(
            div()
                .id("wheel-outer")
                .test_support()
                .relative()
                .size_full()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.outer)
                .child(
                    v_flex()
                        .child(div().id("wheel-outside").test_support().h(px(40.)))
                        .child(list)
                        .child(div().id("wheel-footer").test_support().h(px(400.))),
                )
                .map(|viewport| {
                    v_flex()
                        .relative()
                        .w(px(320.))
                        .h(px(240.))
                        .min_h_0()
                        .overflow_hidden()
                        .child(ScrollBounce::new("outer-bounce", &self.outer, viewport))
                        .vertical_scrollbar(&self.outer)
                }),
        )
    }
}

#[gpui_kit::test]
async fn nested_wheel_scrolling_keeps_the_sortable_viewport_owner(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(520.), px(420.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| WheelScrollFixture::default()),
            )
        })
        .await
        .expect("open nested wheel window");
    activate(handle, cx);
    let footer = cx
        .update_window(handle, |_, window, cx| {
            let footer = window.find("wheel-footer").bounds();
            assert!(content.read(cx).outer.max_offset().y > px(0.));
            assert!(content.read(cx).inner.max_offset().y > px(0.));
            window.scroll(
                "wheel-inner",
                ScrollDelta::Pixels(point(px(0.), px(-80.))),
                cx,
            );
            footer
        })
        .unwrap();
    settle(handle, cx);
    cx.update_window(handle, |_, window, cx| {
        let state = content.read(cx);
        assert!(state.inner.offset().y < px(0.));
        assert_eq!(state.outer.offset(), point(px(0.), px(0.)));
        assert_eq!(
            window.find("wheel-footer").bounds(),
            footer,
            "wheel input inside the list must not move the surrounding page"
        );
        let inner_offset = state.inner.offset();
        window.scroll(
            "wheel-outside",
            ScrollDelta::Pixels(point(px(0.), px(-80.))),
            cx,
        );
        assert!(content.read(cx).outer.offset().y < px(0.));
        assert_eq!(content.read(cx).inner.offset(), inner_offset);
        no_indicator(window);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn closing_the_window_releases_the_scrolling_owner(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx, |_| {}).await;
    cx.update_window(handle, |_, window, cx| {
        begin_drag(window, "Reorder Row 0", cx);
        window.pointer_move(
            edge(window.find("viewport").bounds(), true),
            Some(MouseButton::Left),
            cx,
        );
    })
    .unwrap();
    frames(handle, 4, cx);
    let scroll = cx.update(|cx| content.read(cx).scroll.clone());
    assert!(scroll.offset().y < px(0.));
    let owner = content.downgrade();
    drop(content);
    cx.update_window(handle, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(owner.upgrade().is_none());
    let stopped = scroll.offset();
    for _ in 0..8 {
        cx.background_executor
            .advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
        assert_eq!(scroll.offset(), stopped);
    }
    assert!(owner.upgrade().is_none());
    assert!(cx.update_window(handle, |_, _, _| ()).is_err());
}
