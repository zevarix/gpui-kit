use std::{cell::Cell, rc::Rc};

use gpui_kit::component::{
    button::Button,
    h_flex,
    sortable::{Sortable, SortableItem, SortableMove, SortablePlacement},
    switch::Switch,
    v_flex,
};
use gpui_kit::test::{TestEventExt, TestQueryExt, TestSupportExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, InputEvent as _,
    KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Role, TestAppContext, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};

struct Row {
    id: &'static str,
    checked: bool,
    inspections: usize,
}

struct Group {
    id: &'static str,
    label: &'static str,
    rows: Vec<Row>,
}

struct GroupedFixture {
    groups: Vec<Group>,
    group_requests: Vec<SortableMove>,
    row_requests: Vec<(&'static str, SortableMove)>,
    accept_requests: bool,
    use_policy: bool,
    allow_moves: Rc<Cell<bool>>,
}

impl Default for GroupedFixture {
    fn default() -> Self {
        Self {
            groups: [("north", "North"), ("south", "South"), ("west", "West")]
                .into_iter()
                .map(|(id, label)| Group {
                    id,
                    label,
                    // Repeated row IDs deliberately exercise native container scopes.
                    rows: ["first", "second", "third"]
                        .into_iter()
                        .map(|id| Row {
                            id,
                            checked: false,
                            inspections: 0,
                        })
                        .collect(),
                })
                .collect(),
            group_requests: Vec::new(),
            row_requests: Vec::new(),
            accept_requests: true,
            use_policy: false,
            allow_moves: Rc::new(Cell::new(true)),
        }
    }
}

fn apply_move<T>(items: &mut Vec<T>, movement: &SortableMove, identity: impl Fn(&T) -> ElementId) {
    let source = items
        .iter()
        .position(|item| identity(item) == *movement.item())
        .expect("the owner still has the requested source");
    let item = items.remove(source);
    let target = items
        .iter()
        .position(|item| identity(item) == *movement.target())
        .expect("the owner still has a distinct target");
    items.insert(
        target + usize::from(movement.placement() == SortablePlacement::After),
        item,
    );
}

impl GroupedFixture {
    fn group(&self, id: &str) -> &Group {
        self.groups.iter().find(|group| group.id == id).unwrap()
    }

    fn row_mut(&mut self, group: &str, row: &str) -> &mut Row {
        self.groups
            .iter_mut()
            .find(|item| item.id == group)
            .unwrap()
            .rows
            .iter_mut()
            .find(|item| item.id == row)
            .unwrap()
    }

    fn group_order(&self) -> Vec<&'static str> {
        self.groups.iter().map(|group| group.id).collect()
    }

    fn row_order(&self, group: &str) -> Vec<&'static str> {
        self.group(group).rows.iter().map(|row| row.id).collect()
    }
}

impl Render for GroupedFixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().id("fixture").tab_group().size_full().p_4().child(
            Sortable::new("groups")
                .gap_4()
                .items(self.groups.iter().map(|group| {
                    let group_id = group.id;
                    SortableItem::new(group_id)
                        .accessibility_label(group.label)
                        .child(
                            v_flex()
                                .gap_2()
                                .child(div().id("heading").test_support().child(group.label))
                                .child(
                                    Sortable::new("rows")
                                        .when(self.use_policy, |sortable| {
                                            let owner = cx.weak_entity();
                                            sortable.can_move(move |movement, cx| {
                                                // A real owner reads its current policy through App.
                                                owner.upgrade().is_some_and(|owner| {
                                                    owner.read(cx).allow_moves.get()
                                                        && movement.target()
                                                            != &ElementId::from("second")
                                                })
                                            })
                                        })
                                        .items(group.rows.iter().map(|row| {
                                            let row_id = row.id;
                                            let label = format!("{} {}", group.label, row.id);
                                            SortableItem::new(row_id)
                                                .accessibility_label(label.clone())
                                                .child(
                                                    h_flex()
                                                        .w_full()
                                                        .gap_3()
                                                        .child(div().flex_1().child(label.clone()))
                                                        .child(
                                                            Switch::new("enabled")
                                                                .label("Enabled")
                                                                .accessibility_label(format!(
                                                                    "Enable {label}"
                                                                ))
                                                                .checked(row.checked)
                                                                .on_change(cx.listener(
                                                                    move |this, checked, _, cx| {
                                                                        this.row_mut(
                                                                            group_id, row_id,
                                                                        )
                                                                        .checked = *checked;
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                        )
                                                        .child(
                                                            Button::new("inspect")
                                                                .label("Inspect")
                                                                .accessibility_label(format!(
                                                                    "Inspect {label}"
                                                                ))
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        this.row_mut(
                                                                            group_id, row_id,
                                                                        )
                                                                        .inspections += 1;
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                        ),
                                                )
                                        }))
                                        .on_reorder(cx.listener(
                                            move |this, movement: &SortableMove, _, cx| {
                                                this.row_requests
                                                    .push((group_id, movement.clone()));
                                                if this.accept_requests {
                                                    let group = this
                                                        .groups
                                                        .iter_mut()
                                                        .find(|group| group.id == group_id)
                                                        .unwrap();
                                                    apply_move(&mut group.rows, movement, |row| {
                                                        row.id.into()
                                                    });
                                                }
                                                cx.notify();
                                            },
                                        )),
                                ),
                        )
                }))
                .on_reorder(cx.listener(|this, movement: &SortableMove, _, cx| {
                    this.group_requests.push(movement.clone());
                    if this.accept_requests {
                        apply_move(&mut this.groups, movement, |group| group.id.into());
                    }
                    cx.notify();
                })),
        )
    }
}

async fn open_fixture(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<GroupedFixture>) {
    let (handle, content) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(640.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| GroupedFixture::default()),
            )
        })
        .await
        .expect("open grouped sortable test window");
    // Match a live window: install deferred blur observers and activate before input.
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
    (handle, content)
}

fn begin_drag(window: &mut Window, label: &str, cx: &mut App) {
    let start = window.find_by_label(label).bounds().center();
    window.pointer_down(start, MouseButton::Left, cx);
    window.pointer_move(start + point(px(12.), px(0.)), Some(MouseButton::Left), cx);
    assert!(
        cx.has_active_drag(),
        "the semantic handle must start a drag"
    );
}

fn row_target(
    window: &mut Window,
    group: &'static str,
    row: &'static str,
    after: bool,
) -> Point<Pixels> {
    let bounds = window.within(group).within("rows").find(row).bounds();
    point(
        bounds.center().x,
        bounds.top() + bounds.size.height * if after { 0.75 } else { 0.25 },
    )
}

fn assert_no_indicator(window: &Window) {
    assert!(
        window
            .find_all("insertion-indicator")
            .iter()
            .all(|line| !line.visible())
    );
}

fn assert_group_order(
    window: &Window,
    content: &Entity<GroupedFixture>,
    expected: &[&'static str],
    cx: &App,
) {
    assert_eq!(content.read(cx).group_order(), expected);
    for pair in expected.windows(2) {
        assert!(
            window.find(pair[0]).bounds().bottom() <= window.find(pair[1]).bounds().top(),
            "group geometry must follow the owner's order"
        );
    }
}

#[gpui_kit::test]
async fn parent_drag_crosses_nested_rows_and_keeps_groups_atomic(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    cx.update_window(handle, |_, window, cx| {
        window
            .within("north")
            .within("rows")
            .within("first")
            .click("enabled", cx);
        assert!(content.read(cx).group("north").rows[0].checked);
        let identity = window.find_by_label("Reorder North").path().to_vec();
        let target = window
            .find_by_label("Inspect South third")
            .bounds()
            .center();
        assert!(target.y > window.find("south").bounds().center().y);
        begin_drag(window, "Reorder North", cx);
        let intermediate = row_target(window, "south", "first", false);
        window.pointer_move(intermediate, Some(MouseButton::Left), cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        assert_group_order(window, &content, &["north", "south", "west"], cx);
        assert!(content.read(cx).group_requests.is_empty());
        assert!(content.read(cx).row_requests.is_empty());
        let indicators = window
            .find_all("insertion-indicator")
            .into_iter()
            .filter(|line| line.visible())
            .collect::<Vec<_>>();
        assert_eq!(indicators.len(), 1, "only the outer scope may offer a move");
        assert_eq!(
            indicators[0].bounds().top(),
            window.find("west").bounds().top()
        );

        // The inner Sortable must not consume the outer group's payload.
        window.pointer_up(target, MouseButton::Left, cx);
        assert_group_order(window, &content, &["south", "north", "west"], cx);
        let state = content.read(cx);
        assert_eq!(state.group_requests.len(), 1);
        assert_eq!(state.group_requests[0].item(), &ElementId::from("north"));
        assert_eq!(state.group_requests[0].target(), &ElementId::from("south"));
        assert_eq!(
            state.group_requests[0].placement(),
            SortablePlacement::After
        );
        assert!(state.row_requests.is_empty());
        for group in ["north", "south", "west"] {
            assert_eq!(state.row_order(group), ["first", "second", "third"]);
        }
        assert!(state.group("north").rows[0].checked);
        assert_eq!(state.group("south").rows[2].inspections, 0);
        assert_eq!(
            window.find_by_label("Reorder North").path(),
            identity.as_slice()
        );
        assert_eq!(window.find_by_label("Reorder North").focused(), Some(true));
        assert_no_indicator(window);
        assert!(!cx.has_active_drag());

        // Exercise the other half of a nested group, including a Switch target.
        let target = window.find_by_label("Enable South first").bounds().center();
        assert!(target.y < window.find("south").bounds().center().y);
        begin_drag(window, "Reorder North", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_group_order(window, &content, &["north", "south", "west"], cx);
        assert_eq!(content.read(cx).group_requests.len(), 2);
        assert!(content.read(cx).row_requests.is_empty());
        assert!(!content.read(cx).group("south").rows[0].checked);
        assert_no_indicator(window);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn child_drag_stays_in_its_group_despite_repeated_sibling_ids(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;

    for destination in ["south", "west", "heading"] {
        cx.update_window(handle, |_, window, cx| {
            begin_drag(window, "Reorder North first", cx);
            let valid = row_target(window, "north", "third", true);
            window.pointer_move(valid, Some(MouseButton::Left), cx);
            assert_eq!(
                window
                    .find_all("insertion-indicator")
                    .iter()
                    .filter(|line| line.visible())
                    .count(),
                1,
            );
            let target = if destination == "heading" {
                window.within("north").find("heading").bounds().center()
            } else {
                row_target(window, destination, "third", true)
            };
            window.pointer_move(target, Some(MouseButton::Left), cx);
            assert_no_indicator(window);
            window.pointer_up(target, MouseButton::Left, cx);
            assert!(content.read(cx).group_requests.is_empty());
            assert!(content.read(cx).row_requests.is_empty());
            assert_group_order(window, &content, &["north", "south", "west"], cx);
            for group in ["north", "south", "west"] {
                assert_eq!(
                    content.read(cx).row_order(group),
                    ["first", "second", "third"]
                );
            }
            assert!(!cx.has_active_drag());
        })
        .unwrap();
        cx.run_until_parked();
    }

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_no_indicator(window);
        let identity = window.find_by_label("Reorder North first").path().to_vec();
        let target = row_target(window, "north", "third", true);
        begin_drag(window, "Reorder North first", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        let state = content.read(cx);
        assert_eq!(state.row_order("north"), ["second", "third", "first"]);
        assert_eq!(state.row_order("south"), ["first", "second", "third"]);
        assert_eq!(state.row_order("west"), ["first", "second", "third"]);
        assert!(state.group_requests.is_empty());
        assert_eq!(state.row_requests.len(), 1);
        assert_eq!(state.row_requests[0].0, "north");
        assert_eq!(state.row_requests[0].1.item(), &ElementId::from("first"));
        assert_eq!(state.row_requests[0].1.target(), &ElementId::from("third"));
        assert_eq!(
            window.find_by_label("Reorder North first").path(),
            identity.as_slice()
        );
        assert_eq!(
            window.find_by_label("Reorder North first").focused(),
            Some(true)
        );
        assert_no_indicator(window);
        assert!(!cx.has_active_drag());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn nested_keyboard_moves_keep_scope_focus_and_child_controls(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    cx.update_window(handle, |_, window, cx| {
        window.press("tab", cx);
        let group = window.find_by_label("Reorder North");
        assert_eq!(group.role(), Some(Role::Button));
        assert_eq!(group.focused(), Some(true));
        let group_identity = group.path().to_vec();
        window.press("space", cx);
        window.press("down", cx);
        window.press("enter", cx);
        assert_group_order(window, &content, &["south", "north", "west"], cx);
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert!(content.read(cx).row_requests.is_empty());
        assert_eq!(
            window.find_by_label("Reorder North").path(),
            group_identity.as_slice()
        );
        assert_eq!(window.find_by_label("Reorder North").focused(), Some(true));

        window
            .within("north")
            .within("rows")
            .within("first")
            .click("handle", cx);
        let row_identity = window.find_by_label("Reorder North first").path().to_vec();
        window.press("down", cx);
        assert_eq!(
            content.read(cx).row_order("north"),
            ["first", "second", "third"]
        );
        window.press("enter", cx);
        assert_eq!(
            content.read(cx).row_order("north"),
            ["second", "first", "third"]
        );
        assert_eq!(
            content.read(cx).row_order("south"),
            ["first", "second", "third"]
        );
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert_eq!(content.read(cx).row_requests.len(), 1);
        assert_eq!(
            window.find_by_label("Reorder North first").path(),
            row_identity.as_slice()
        );
        assert_eq!(
            window.find_by_label("Reorder North first").focused(),
            Some(true)
        );

        window.press("space", cx);
        window.press("down", cx);
        window.press("escape", cx);
        assert_eq!(content.read(cx).row_requests.len(), 1);
        assert_no_indicator(window);
        window.press("space", cx);
        window.press("up", cx);
        window.press("tab", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_no_indicator(window);
        assert_eq!(content.read(cx).row_requests.len(), 1);
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert_eq!(
            window.find_by_label("Enable North first").focused(),
            Some(true)
        );
        window.press("space", cx);
        assert_eq!(
            window.find_by_label("Enable North first").checked(),
            Some(true)
        );
        window
            .within("north")
            .within("rows")
            .within("first")
            .click("inspect", cx);
        let row = content
            .read(cx)
            .group("north")
            .rows
            .iter()
            .find(|row| row.id == "first")
            .unwrap();
        assert!(row.checked);
        assert_eq!(row.inspections, 1);
        assert_eq!(content.read(cx).row_requests.len(), 1);
        assert_eq!(content.read(cx).group_requests.len(), 1);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn nested_owner_can_ignore_group_and_child_requests(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    content.update(cx, |this, cx| {
        this.accept_requests = false;
        cx.notify();
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let target = row_target(window, "south", "third", true);
        begin_drag(window, "Reorder North", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert!(content.read(cx).row_requests.is_empty());
        assert_group_order(window, &content, &["north", "south", "west"], cx);
        assert_no_indicator(window);

        let target = row_target(window, "north", "third", true);
        begin_drag(window, "Reorder North first", cx);
        window.pointer_move(target, Some(MouseButton::Left), cx);
        window.pointer_up(target, MouseButton::Left, cx);
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert_eq!(content.read(cx).row_requests.len(), 1);
        for group in ["north", "south", "west"] {
            assert_eq!(
                content.read(cx).row_order(group),
                ["first", "second", "third"]
            );
        }
        assert_no_indicator(window);
        assert!(!cx.has_active_drag());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn group_drop_does_not_require_a_frame_after_drag_start(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    cx.update_window(handle, |_, window, cx| {
        let start = window.find_by_label("Reorder North").bounds().center();
        let target = window
            .find_by_label("Inspect South third")
            .bounds()
            .center();
        window.pointer_down(start, MouseButton::Left, cx);

        // Keep the pre-drag scene for both events. A receiver installed only by
        // the next render would miss this legitimate release.
        window.dispatch_event(
            MouseMoveEvent {
                position: target,
                pressed_button: Some(MouseButton::Left),
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        assert!(cx.has_active_drag());
        window.dispatch_event(
            MouseUpEvent {
                position: target,
                button: MouseButton::Left,
                click_count: 1,
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
        assert_group_order(window, &content, &["south", "north", "west"], cx);
        assert_eq!(content.read(cx).group_requests.len(), 1);
        assert!(content.read(cx).row_requests.is_empty());
        assert_eq!(content.read(cx).group("south").rows[2].inspections, 0);
        assert_no_indicator(window);
        assert!(!cx.has_active_drag());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn stopped_drag_cannot_commit_from_retained_nested_gesture(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for replacement in [false, true] {
        let (handle, content) = open_fixture(cx).await;
        cx.update_window(handle, |_, window, cx| {
            let target = row_target(window, "south", "third", true);
            begin_drag(window, "Reorder North", cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            assert!(cx.stop_active_drag(window));

            if replacement {
                let start = window.find_by_label("Reorder West first").bounds().center();
                // Do not repaint or flush deferred blur effects between the
                // stopped outer gesture and this replacement inner drag.
                window.dispatch_event(
                    gpui_kit::MouseDownEvent {
                        position: start,
                        button: MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(
                    MouseMoveEvent {
                        position: start + point(px(12.), px(0.)),
                        pressed_button: Some(MouseButton::Left),
                        ..Default::default()
                    }
                    .to_platform_input(),
                    cx,
                );
                assert!(
                    cx.has_active_drag(),
                    "the replacement handle must start a drag"
                );
                window.dispatch_event(
                    MouseMoveEvent {
                        position: target,
                        pressed_button: Some(MouseButton::Left),
                        ..Default::default()
                    }
                    .to_platform_input(),
                    cx,
                );
                assert!(cx.has_active_drag());
                // South is inside the old outer scope but outside West's
                // inner scope. The stopped source must not claim this payload.
            }

            window.dispatch_event(
                MouseUpEvent {
                    position: target,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            assert!(
                content.read(cx).group_requests.is_empty(),
                "the stopped outer gesture must not commit; replacement={replacement}",
            );
            assert!(content.read(cx).row_requests.is_empty());
            assert!(!cx.has_active_drag());
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert_no_indicator(window);
            assert_group_order(window, &content, &["north", "south", "west"], cx);
            let target = row_target(window, "west", "third", true);
            begin_drag(window, "Reorder West first", cx);
            window.pointer_move(target, Some(MouseButton::Left), cx);
            window.pointer_up(target, MouseButton::Left, cx);
            assert!(content.read(cx).group_requests.is_empty());
            assert_eq!(content.read(cx).row_requests.len(), 1);
            assert_eq!(content.read(cx).row_requests[0].0, "west");
            assert_eq!(
                content.read(cx).row_order("west"),
                ["second", "third", "first"]
            );
            assert!(!cx.has_active_drag());
        })
        .unwrap();
    }
}
#[gpui_kit::test]
async fn move_policy_hides_denied_pointer_targets_and_skips_them_on_keyboard(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let (handle, content) = open_fixture(cx).await;
    content.update(cx, |this, cx| {
        this.use_policy = true;
        cx.notify();
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let denied = row_target(window, "north", "second", true);
        begin_drag(window, "Reorder North first", cx);
        window.pointer_move(denied, Some(MouseButton::Left), cx);
        assert_no_indicator(window);
        window.pointer_up(denied, MouseButton::Left, cx);
        assert!(content.read(cx).row_requests.is_empty());
        assert!(content.read(cx).group_requests.is_empty());
        assert_eq!(
            content.read(cx).row_order("north"),
            ["first", "second", "third"]
        );

        window
            .within("north")
            .within("rows")
            .within("first")
            .click("handle", cx);
        window.press("down", cx);
        let indicators = window
            .find_all("insertion-indicator")
            .into_iter()
            .filter(|line| line.visible())
            .collect::<Vec<_>>();
        assert_eq!(indicators.len(), 1);
        let end = window
            .within("north")
            .within("rows")
            .find("third")
            .bounds()
            .bottom();
        assert_eq!(indicators[0].bounds().bottom(), end);
        assert!(content.read(cx).row_requests.is_empty());
        window.press("enter", cx);
        let state = content.read(cx);
        assert_eq!(state.row_order("north"), ["second", "third", "first"]);
        assert_eq!(state.row_requests.len(), 1);
        assert_eq!(state.row_requests[0].1.target(), &ElementId::from("third"));
        assert_eq!(state.row_order("south"), ["first", "second", "third"]);
        assert!(state.group_requests.is_empty());
        assert_no_indicator(window);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn live_owner_policy_is_rechecked_at_pointer_and_keyboard_commit(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for keyboard in [false, true] {
        let (handle, content) = open_fixture(cx).await;
        content.update(cx, |this, cx| {
            this.use_policy = true;
            cx.notify();
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let target = row_target(window, "north", "third", true);
            if keyboard {
                window
                    .within("north")
                    .within("rows")
                    .within("first")
                    .click("handle", cx);
                window.press("down", cx);
            } else {
                begin_drag(window, "Reorder North first", cx);
                window.pointer_move(target, Some(MouseButton::Left), cx);
            }
            assert_eq!(
                window
                    .find_all("insertion-indicator")
                    .iter()
                    .filter(|line| line.visible())
                    .count(),
                1,
            );
            // Change the owner's policy after the visible preview, without
            // notifying or repainting. Commit must consult current App state.
            content.read(cx).allow_moves.set(false);
            if keyboard {
                let keystroke = Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap();
                window.dispatch_event(
                    KeyDownEvent {
                        keystroke: keystroke.clone(),
                        is_held: false,
                        prefer_character_input: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                window.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
            } else {
                window.dispatch_event(
                    MouseUpEvent {
                        position: target,
                        button: MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    }
                    .to_platform_input(),
                    cx,
                );
            }
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(
                content.read(cx).row_requests.is_empty(),
                "input: keyboard={keyboard}"
            );
            assert!(content.read(cx).group_requests.is_empty());
            assert_eq!(
                content.read(cx).row_order("north"),
                ["first", "second", "third"]
            );
            assert_no_indicator(window);
            assert!(!cx.has_active_drag());

            // Denial must leave the handle ready for the next valid request.
            content.read(cx).allow_moves.set(true);
            window
                .within("north")
                .within("rows")
                .within("first")
                .click("handle", cx);
            window.press("down", cx);
            window.press("enter", cx);
            assert_eq!(
                content.read(cx).row_order("north"),
                ["second", "third", "first"]
            );
            assert_eq!(content.read(cx).row_requests.len(), 1);
        })
        .unwrap();
    }
}
