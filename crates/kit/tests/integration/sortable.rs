use gpui_kit::component::{
    button::Button,
    h_flex,
    sortable::{Sortable, SortableItem, SortableMove, SortablePlacement},
    switch::Switch,
};
use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, MouseButton, Pixels,
    Point, Role, TestAppContext, Window, WindowBounds, WindowOptions, div, point, prelude::*, px,
    size,
};

#[derive(Clone)]
struct Row {
    id: &'static str,
    label: &'static str,
    checked: bool,
    clicks: usize,
}

struct SortableFixture {
    rows: Vec<Row>,
    requests: Vec<(ElementId, ElementId, SortablePlacement)>,
    accept_requests: bool,
    has_handler: bool,
    disabled: bool,
    disabled_item: Option<&'static str>,
    inspect_id: &'static str,
}

impl Default for SortableFixture {
    fn default() -> Self {
        Self {
            rows: [
                ("alpha", "Alpha"),
                ("beta", "Beta"),
                ("gamma", "Gamma"),
                ("delta", "Delta"),
            ]
            .into_iter()
            .map(|(id, label)| Row {
                id,
                label,
                checked: false,
                clicks: 0,
            })
            .collect(),
            requests: Vec::new(),
            accept_requests: true,
            has_handler: true,
            disabled: false,
            disabled_item: None,
            inspect_id: "inspect",
        }
    }
}

impl SortableFixture {
    fn request_reorder(&mut self, movement: &SortableMove, _: &mut Window, cx: &mut Context<Self>) {
        self.requests.push((
            movement.item().clone(),
            movement.target().clone(),
            movement.placement(),
        ));
        if self.accept_requests {
            let source = self
                .rows
                .iter()
                .position(|row| ElementId::from(row.id) == *movement.item())
                .expect("the requested item is still owned");
            let row = self.rows.remove(source);
            let target = self
                .rows
                .iter()
                .position(|row| ElementId::from(row.id) == *movement.target())
                .expect("the target is still owned and differs from the source");
            let insertion = target + usize::from(movement.placement() == SortablePlacement::After);
            self.rows.insert(insertion, row);
        }
        cx.notify();
    }

    fn order(&self) -> Vec<&'static str> {
        self.rows.iter().map(|row| row.id).collect()
    }
}

impl Render for SortableFixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("fixture")
            .tab_group()
            .size_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_4()
            .child(
                Sortable::new("sortable")
                    .w_full()
                    .disabled(self.disabled)
                    .items(self.rows.iter().map(|row| {
                        let id = row.id;
                        SortableItem::new(id)
                            .accessibility_label(row.label)
                            .disabled(self.disabled_item == Some(id))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_3()
                                    .child(div().flex_1().child(row.label))
                                    .child(
                                        Switch::new("enabled")
                                            .label("Enabled")
                                            .accessibility_label(format!("Enable {}", row.label))
                                            .checked(row.checked)
                                            .on_change(cx.listener(move |this, checked, _, cx| {
                                                this.rows
                                                    .iter_mut()
                                                    .find(|row| row.id == id)
                                                    .expect("rendered row exists")
                                                    .checked = *checked;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new(self.inspect_id)
                                            .label("Inspect")
                                            .accessibility_label(format!("Inspect {}", row.label))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.rows
                                                    .iter_mut()
                                                    .find(|row| row.id == id)
                                                    .expect("rendered row exists")
                                                    .clicks += 1;
                                                cx.notify();
                                            })),
                                    ),
                            )
                    }))
                    .when(self.has_handler, |sortable| {
                        sortable.on_reorder(cx.listener(Self::request_reorder))
                    }),
            )
            .child(
                Button::new("after-list")
                    .label("After list")
                    .on_click(|_, _, _| {}),
            )
    }
}

async fn open_fixture(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<SortableFixture>) {
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(480.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| SortableFixture::default()),
            )
        })
        .await
        .expect("open sortable test window");
    activate_fixture(handle, cx);
    (handle, content)
}

fn activate_fixture(handle: AnyWindowHandle, cx: &mut TestAppContext) {
    // Focus observers are deferred, and TestPlatform windows start inactive.
    // Settle both before sending input so blur follows the production path.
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

fn begin_drag(window: &mut Window, item: &'static str, cx: &mut App) {
    let start = window.within(item).find("handle").bounds().center();
    window.pointer_down(start, MouseButton::Left, cx);
    window.pointer_move(start + point(px(12.), px(0.)), Some(MouseButton::Left), cx);
}

fn target_point(window: &Window, item: &'static str, after: bool) -> Point<Pixels> {
    let bounds = window.find(item).bounds();
    point(
        bounds.center().x,
        bounds.top() + bounds.size.height * if after { 0.75 } else { 0.25 },
    )
}

fn assert_order(
    window: &Window,
    content: &Entity<SortableFixture>,
    expected: &[&'static str],
    cx: &App,
) {
    assert_eq!(content.read(cx).order(), expected);
    for pair in expected.windows(2) {
        let first = window.find(pair[0]).bounds();
        let next = window.find(pair[1]).bounds();
        assert!(
            first.bottom() <= next.top(),
            "{pair:?} must follow the owner order"
        );
    }
}

#[track_caller]
fn assert_no_indicator(window: &Window) {
    assert!(
        window
            .find_all("insertion-indicator")
            .iter()
            .all(|line| !line.visible())
    );
}

#[gpui_kit::test]
async fn pointer_reorder_is_controlled_and_uses_row_midpoints(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let original = ["alpha", "beta", "gamma", "delta"];
        assert_order(window, &content, &original, cx);
        let target = target_point(window, "delta", true);
        begin_drag(window, "alpha", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        assert!(
            content.read(cx).requests.is_empty(),
            "hover must not commit"
        );
        assert_order(window, &content, &original, cx);
        let lines = window
            .find_all("insertion-indicator")
            .into_iter()
            .filter(|line| line.visible())
            .collect::<Vec<_>>();
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0].bounds().bottom(),
            window.find("delta").bounds().bottom()
        );
        window.pointer_up(target, MouseButton::Left, cx);
        assert_order(window, &content, &["beta", "gamma", "delta", "alpha"], cx);
        assert_eq!(
            content.read(cx).requests,
            vec![("alpha".into(), "delta".into(), SortablePlacement::After)]
        );
        assert_no_indicator(window);

        let target = target_point(window, "beta", false);
        begin_drag(window, "alpha", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        let lines = window
            .find_all("insertion-indicator")
            .into_iter()
            .filter(|line| line.visible())
            .collect::<Vec<_>>();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].bounds().top(), window.find("beta").bounds().top());
        window.pointer_up(target, MouseButton::Left, cx);
        assert_order(window, &content, &original, cx);
        assert_eq!(content.read(cx).requests.len(), 2);
        assert_eq!(
            content.read(cx).requests[1],
            ("alpha".into(), "beta".into(), SortablePlacement::Before)
        );

        for (source, target, after) in [("alpha", "beta", false), ("delta", "gamma", true)] {
            let target = target_point(window, target, after);
            begin_drag(window, source, cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            assert_no_indicator(window);
            window.pointer_up(target, MouseButton::Left, cx);
            assert_eq!(
                content.read(cx).requests.len(),
                2,
                "adjacent gaps are no-ops"
            );
        }
        let source_handle = window.within("alpha").find("handle").bounds().center();
        begin_drag(window, "alpha", cx);
        window.pointer_move(source_handle, Some(MouseButton::Left), cx);
        window.pointer_up(source_handle, MouseButton::Left, cx);
        assert_eq!(content.read(cx).requests.len(), 2);
        assert_no_indicator(window);
        window.press("down", cx);
        assert_no_indicator(window);
        assert_eq!(
            content.read(cx).requests.len(),
            2,
            "a no-op drag back to the handle must not begin keyboard reordering"
        );

        content.update(cx, |this, cx| {
            this.accept_requests = false;
            cx.notify();
        });
        window.render_frame(cx);
        let target = target_point(window, "delta", true);
        begin_drag(window, "beta", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(
            content.read(cx).requests.len(),
            3,
            "an ignored request is still delivered once"
        );
        assert_order(window, &content, &original, cx);
        assert_no_indicator(window);
        assert!(!cx.has_active_drag());
        content.update(cx, |this, cx| {
            this.accept_requests = true;
            cx.notify();
        });
        window.render_frame(cx);
        let target = target_point(window, "delta", true);
        begin_drag(window, "beta", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(content.read(cx).requests.len(), 4);
        assert_order(window, &content, &["alpha", "gamma", "delta", "beta"], cx);
        for (id, control, after, expected) in [
            (
                "gamma",
                "enabled",
                true,
                ["gamma", "alpha", "delta", "beta"],
            ),
            (
                "beta",
                "inspect",
                false,
                ["gamma", "delta", "alpha", "beta"],
            ),
        ] {
            let row = content
                .read(cx)
                .rows
                .iter()
                .find(|row| row.id == id)
                .expect("target exists");
            let checked = row.checked;
            let clicks = row.clicks;
            let requests = content.read(cx).requests.len();
            let child = window.within(id).find(control).bounds();
            let target = point(
                child.center().x,
                child.top() + child.size.height * if after { 0.75 } else { 0.25 },
            );
            begin_drag(window, "alpha", cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            window.pointer_up(target, MouseButton::Left, cx);
            assert_eq!(content.read(cx).requests.len(), requests + 1);
            assert_order(window, &content, &expected, cx);
            let row = content
                .read(cx)
                .rows
                .iter()
                .find(|row| row.id == id)
                .expect("target still exists");
            assert_eq!(
                row.checked, checked,
                "dropping onto a switch must not toggle it"
            );
            assert_eq!(
                row.clicks, clicks,
                "dropping onto a button must not activate it"
            );
        }
    })
    .unwrap();
}

#[gpui_kit::test]
async fn keyboard_reorder_preserves_identity_focus_and_navigation(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.press("tab", cx);
        let handle = window.find_by_label("Reorder Alpha");
        assert_eq!(handle.role(), Some(Role::Button));
        assert_eq!(handle.focused(), Some(true));
        let identity = handle.path().to_vec();
        window.press("space", cx);
        window.press("up", cx);
        window.press("enter", cx);
        assert!(
            content.read(cx).requests.is_empty(),
            "the first boundary is a no-op"
        );

        window.press("space", cx);
        window.press("down", cx);
        window.press("down", cx);
        assert!(content.read(cx).requests.is_empty());
        assert_order(window, &content, &["alpha", "beta", "gamma", "delta"], cx);
        window.press("enter", cx);
        assert_order(window, &content, &["beta", "gamma", "alpha", "delta"], cx);
        assert_eq!(content.read(cx).requests.len(), 1);
        let moved = window.find_by_label("Reorder Alpha");
        assert_eq!(moved.path(), identity.as_slice());
        assert_eq!(moved.focused(), Some(true));

        window.press("enter", cx);
        window.press("up", cx);
        window.press("escape", cx);
        assert_eq!(content.read(cx).requests.len(), 1);
        assert_no_indicator(window);
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
        window.press("space", cx);
        window.press("down", cx);
        window.press("tab", cx);
    })
    .unwrap();
    // Root's Tab action delivers focus-out effects after window dispatch.
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(content.read(cx).requests.len(), 1);
        assert_eq!(window.find_by_label("Enable Alpha").focused(), Some(true));
        assert_no_indicator(window);
        window.press("space", cx);
        assert_eq!(window.find_by_label("Enable Alpha").checked(), Some(true));
        window.press("shift-tab", cx);
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
        window.press("space", cx);
        window.press("up", cx);
        window.press("shift-tab", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(content.read(cx).requests.len(), 1);
        assert_eq!(window.find_by_label("Inspect Gamma").focused(), Some(true));
        assert_no_indicator(window);
        window.press("tab", cx);
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
        window.press("space", cx);
        window.press("down", cx);
        window.press("down", cx);
        window.press("space", cx);
        assert_order(window, &content, &["beta", "gamma", "delta", "alpha"], cx);
        assert_eq!(content.read(cx).requests.len(), 2);
        assert_eq!(window.find_by_label("Enable Alpha").checked(), Some(true));
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
        window.press("space", cx);
        window.press("down", cx);
        window.press("enter", cx);
        assert_eq!(
            content.read(cx).requests.len(),
            2,
            "the last boundary is a no-op"
        );
        window.within("alpha").click("handle", cx);
        window.press("up", cx);
        assert_eq!(
            content.read(cx).requests.len(),
            2,
            "clicking a handle begins without committing"
        );
        window.within("alpha").click("handle", cx);
        assert_eq!(content.read(cx).requests.len(), 3);
        assert_order(window, &content, &["beta", "gamma", "alpha", "delta"], cx);
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn disabled_and_unhandled_lists_keep_row_controls_interactive(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    for (disabled, has_handler, disabled_item) in [
        (true, true, None),
        (false, false, None),
        (false, true, Some("alpha")),
    ] {
        content.update(cx, |this, cx| {
            this.disabled = disabled;
            this.has_handler = has_handler;
            this.disabled_item = disabled_item;
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find_by_label("Reorder Alpha").disabled(), Some(true));
            let target = target_point(window, "delta", true);
            begin_drag(window, "alpha", cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            window.pointer_up(target, MouseButton::Left, cx);
            assert!(content.read(cx).requests.is_empty());
            assert!(!cx.has_active_drag());
            assert_no_indicator(window);
            let checked = content.read(cx).rows[0].checked;
            let clicks = content.read(cx).rows[0].clicks;
            window.within("alpha").click("enabled", cx);
            assert_eq!(content.read(cx).rows[0].checked, !checked);
            window.within("alpha").click("inspect", cx);
            assert_eq!(content.read(cx).rows[0].clicks, clicks + 1);
            assert!(content.read(cx).requests.is_empty());
        })
        .unwrap();
    }
    cx.update_window(handle, |_, window, cx| {
        let target = target_point(window, "alpha", false);
        begin_drag(window, "beta", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_order(window, &content, &["beta", "alpha", "gamma", "delta"], cx);
        assert_eq!(
            content.read(cx).requests.len(),
            1,
            "a disabled source is not a fixed anchor"
        );
    })
    .unwrap();
    content.update(cx, |this, cx| {
        this.inspect_id = "handle";
        cx.notify();
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let clicks = content
            .read(cx)
            .rows
            .iter()
            .find(|row| row.id == "alpha")
            .expect("Alpha exists")
            .clicks;
        window.within("alpha").within("content").click("handle", cx);
        assert_eq!(
            content
                .read(cx)
                .rows
                .iter()
                .find(|row| row.id == "alpha")
                .expect("Alpha exists")
                .clicks,
            clicks + 1
        );
        assert_eq!(
            content.read(cx).requests.len(),
            1,
            "a child using the handle ID remains an independent button"
        );
        let start = window.find_by_label("Reorder Beta").bounds().center();
        let target = target_point(window, "delta", true);
        window.pointer_down(start, MouseButton::Left, cx);
        window.pointer_move(start + point(px(12.), px(0.)), Some(MouseButton::Left), cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(content.read(cx).requests.len(), 2);
        assert_order(window, &content, &["alpha", "gamma", "delta", "beta"], cx);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn pending_pointer_reorder_cancels_when_owner_changes_the_inputs(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for change in [
        "remove source",
        "remove target",
        "external order",
        "disable source",
        "disable container",
        "remove handler",
        "duplicate identity",
    ] {
        let (handle, content) = open_fixture(cx).await;
        let target = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let target = target_point(window, "delta", true);
                begin_drag(window, "beta", cx);
                window.pointer_move(target, Some(MouseButton::Left), cx);
                assert!(cx.has_active_drag(), "{change}");
                assert_eq!(
                    window
                        .find_all("insertion-indicator")
                        .iter()
                        .filter(|line| line.visible())
                        .count(),
                    1
                );
                target
            })
            .unwrap();
        content.update(cx, |this, cx| {
            match change {
                "remove source" => this.rows.retain(|row| row.id != "beta"),
                "remove target" => this.rows.retain(|row| row.id != "delta"),
                "external order" => this.rows.reverse(),
                "disable source" => this.disabled_item = Some("beta"),
                "disable container" => this.disabled = true,
                "remove handler" => this.has_handler = false,
                "duplicate identity" => this.rows.push(this.rows[0].clone()),
                _ => unreachable!(),
            }
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_no_indicator(window);
            window.pointer_up(target, MouseButton::Left, cx);
            assert!(
                content.read(cx).requests.is_empty(),
                "{change} must cancel the pending request"
            );
            assert!(!cx.has_active_drag(), "{change}");
        })
        .unwrap();
        cx.run_until_parked();
        if change == "remove source" {
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                assert!(
                    window
                        .find_all("handle")
                        .iter()
                        .any(|handle| handle.focused() == Some(true)),
                    "removed focused source restores a surviving handle"
                );
            })
            .unwrap();
        }
    }
}

#[derive(Default)]
struct SiblingLists {
    requests: [usize; 2],
}

impl SiblingLists {
    fn list(&self, id: &'static str, owner: usize, cx: &mut Context<Self>) -> Sortable {
        Sortable::new(id)
            .flex_1()
            .items(
                [("alpha", "Alpha"), ("beta", "Beta"), ("gamma", "Gamma")].map(|(id, label)| {
                    SortableItem::new(id)
                        .accessibility_label(label)
                        .child(label)
                }),
            )
            .on_reorder(cx.listener(move |this, _, _, cx| {
                this.requests[owner] += 1;
                cx.notify();
            }))
    }
}

impl Render for SiblingLists {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .items_start()
            .p_4()
            .gap_4()
            .child(self.list("left", 0, cx))
            .child(self.list("right", 1, cx))
    }
}

#[gpui_kit::test]
async fn sibling_sortables_keep_requests_scoped_when_item_ids_are_reused(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| SiblingLists::default())
            })
        })
        .await
        .expect("open sibling sortable test window");
    activate_fixture(handle, cx);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let start = window
            .within("left")
            .find_by_label("Reorder Alpha")
            .bounds()
            .center();
        let target = window.within("right").find("gamma").bounds();
        window.drag(
            start,
            point(target.center().x, target.top() + target.size.height * 0.75),
            cx,
        );
        assert_eq!(
            content.read(cx).requests,
            [0, 0],
            "a sibling cannot accept the other list's drag"
        );
        assert!(!cx.has_active_drag());
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_no_indicator(window);
    })
    .unwrap();
    for (scope, expected) in [("left", [1, 0]), ("right", [1, 1])] {
        cx.update_window(handle, |_, window, cx| {
            let start = window
                .within(scope)
                .find_by_label("Reorder Alpha")
                .bounds()
                .center();
            let target = window.within(scope).find("gamma").bounds();
            window.drag(
                start,
                point(target.center().x, target.top() + target.size.height * 0.75),
                cx,
            );
            assert_eq!(content.read(cx).requests, expected);
            assert_no_indicator(window);
        })
        .unwrap();
    }
}

#[gpui_kit::test]
async fn escape_and_outside_release_cancel_then_allow_new_gestures(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    for cancel_with_escape in [true, false] {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let target = target_point(window, "delta", true);
            begin_drag(window, "alpha", cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            if cancel_with_escape {
                window.press("escape", cx);
                assert_no_indicator(window);
                window.pointer_up(target, MouseButton::Left, cx);
            } else {
                let outside = window.find("after-list").bounds().center();
                // A release can arrive without another move clearing the target.
                window.pointer_up(outside, MouseButton::Left, cx);
            }
            assert!(content.read(cx).requests.is_empty());
            assert!(!cx.has_active_drag());
        })
        .unwrap();
        // Outside-release cleanup runs after normal drop dispatch.
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_no_indicator(window);
        })
        .unwrap();
    }
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(window.find_by_label("Reorder Alpha").focused(), Some(true));
        window.press("space", cx);
        window.press("down", cx);
        window.press("enter", cx);
        assert_eq!(
            content.read(cx).requests.len(),
            1,
            "cancelled pointer state cannot block keyboard activation"
        );
        assert_order(window, &content, &["beta", "alpha", "gamma", "delta"], cx);
        let target = target_point(window, "delta", true);
        begin_drag(window, "alpha", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(content.read(cx).requests.len(), 2);
        assert_order(window, &content, &["beta", "gamma", "delta", "alpha"], cx);
    })
    .unwrap();
}
