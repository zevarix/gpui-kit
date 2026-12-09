//! Controlled reordering for small, bounded vertical lists.
//!
//! The owner supplies the current order and applies or ignores move requests.
//! Nest containers to move whole groups or reorder rows within their group.
//! Bind an existing scrollable ancestor for edge scrolling. Cross-list transfers
//! and virtualization are not supported.

mod interaction;
mod model;
mod scroll;

use std::{collections::HashSet, rc::Rc};

use gpui::{
    AnyElement, App, AppContext as _, Context, DispatchPhase, ElementId, EntityId,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseUpEvent, ParentElement,
    Render, RenderOnce, ScrollHandle, SharedString, StyleRefinement, Styled, Subscription,
    WeakEntity, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_base::TestSupportExt as _;

use crate::{
    ActiveTheme, Disableable as _, Icon, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    live_region::LiveRegion,
    v_flex,
};
use interaction::Interaction;
use model::{Direction, Input, ItemIdentity};
use scroll::Geometry;

type ReorderCallback = Rc<dyn Fn(&SortableMove, &mut Window, &mut App)>;
type MovePredicate = Rc<dyn Fn(&SortableMove, &App) -> bool>;

/// Where an item should be placed relative to the request's target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SortablePlacement {
    /// Place the moved item immediately before its target.
    Before,
    /// Place the moved item immediately after its target.
    After,
}

/// A controlled request to move an item, expressed in stable identities.
///
/// Resolve both IDs against the owner's current collection. A request does not
/// mean the owner accepted the move or persisted the resulting order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortableMove {
    item: ElementId,
    target: ElementId,
    placement: SortablePlacement,
}

impl SortableMove {
    /// The item being moved.
    pub fn item(&self) -> &ElementId {
        &self.item
    }

    /// The item beside which the moved item should be placed.
    pub fn target(&self) -> &ElementId {
        &self.target
    }

    /// Which side of the target receives the moved item.
    pub fn placement(&self) -> SortablePlacement {
        self.placement
    }
}

/// A row supplied to a [Sortable].
///
/// The ID must be stable across reordering and unique within its container.
/// Supply a meaningful name with [Self::accessibility_label]; row content
/// remains independently interactive.
pub struct SortableItem {
    id: ElementId,
    label: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl SortableItem {
    /// Creates an item with a stable domain identity, not its current index.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Item".into(),
            disabled: false,
            children: Vec::new(),
        }
    }

    /// Names this item for its reorder handle, drag preview and announcements.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Prevents this item starting a move.
    ///
    /// Other items may still move past it; this is not a fixed-position anchor.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for SortableItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A controlled vertical list with dedicated reorder handles.
///
/// Only interaction state is retained. The order always comes from [Self::items].
/// The owner may accept a move in [Self::on_reorder] or ignore it. Changing the
/// supplied order, item identities, disabled states, or handler availability
/// cancels any pending gesture.
///
/// Clicking or pressing Space or Enter on a handle starts keyboard reordering. Up and Down choose a
/// position, Space or Enter requests the move, and Escape cancels. Leaving the
/// handle, including with Tab, also cancels without trapping focus.
///
/// Nest a container inside an item's content to reorder that item's children.
/// Each container has an independent scope; moving an outer item leaves its
/// children attached, and a child cannot move into another container.
/// Bind an existing scrollable ancestor with [Self::scroll_handle] for edge
/// scrolling and keyboard destination reveal. Lists remain bounded and fully
/// rendered; cross-list transfers and virtualization are not supported.
#[derive(IntoElement)]
pub struct Sortable {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<SortableItem>,
    disabled: bool,
    can_move: Option<MovePredicate>,
    scroll_handle: Option<ScrollHandle>,
    on_reorder: Option<ReorderCallback>,
}

impl Sortable {
    /// Creates a sortable container with a stable element identity.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            items: Vec::new(),
            disabled: false,
            can_move: None,
            scroll_handle: None,
            on_reorder: None,
        }
    }

    /// Appends a row in its current, owner-supplied position.
    pub fn item(mut self, item: SortableItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends rows in their current, owner-supplied order.
    pub fn items(mut self, items: impl IntoIterator<Item = SortableItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Disables every reorder handle without disabling the row's own controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Filters move destinations within this container.
    ///
    /// The predicate must be side-effect-free: it is evaluated for insertion
    /// feedback, keyboard navigation, and again before requesting a move.
    /// Up and Down skip forbidden destinations. With no predicate, all
    /// non-no-op moves within this container are permitted. A predicate never
    /// enables cross-list moves.
    /// Unlike disabling a handle, this can keep an item at a fixed position by
    /// rejecting both moves of that item and moves across it.
    pub fn can_move(mut self, predicate: impl Fn(&SortableMove, &App) -> bool + 'static) -> Self {
        self.can_move = Some(Rc::new(predicate));
        self
    }

    /// Enables edge scrolling through an existing scrollable ancestor.
    ///
    /// Attach this handle to that ancestor with `track_scroll`, constrain its
    /// height, and enable vertical scrolling there. Sortable uses the handle's
    /// viewport, clipped by its ancestors; it does not create a scroll region.
    /// Bind each nested Sortable to the one ancestor its own drags should scroll.
    /// They may share a handle: only the source container drives a gesture.
    pub fn scroll_handle(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// Handles a move request after the pending gesture has been cleared.
    ///
    /// The callback runs once per committed, non-no-op move. Update the
    /// owner's model and notify its view to accept the request. Without a
    /// callback, handles are inert.
    pub fn on_reorder(
        mut self,
        callback: impl Fn(&SortableMove, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(callback));
        self
    }
}

impl Styled for Sortable {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone)]
struct DragItem {
    scope: EntityId,
    source: ElementId,
    label: SharedString,
    owner: WeakEntity<Interaction>,
    // Only GPUI's payload owns this token once dragging starts. The source
    // retains a Weak so an externally retired drag cannot later commit.
    lifetime: Rc<()>,
}

struct DragPreview {
    source: ElementId,
    label: SharedString,
    owner: WeakEntity<Interaction>,
    _observers: Vec<Subscription>,
}

impl DragPreview {
    fn new(drag: &DragItem, cx: &mut Context<Self>) -> Self {
        let observers = drag
            .owner
            .upgrade()
            .map(|owner| {
                vec![
                    cx.observe(&owner, |_, _, cx| cx.notify()),
                    cx.observe_release(&owner, |_, _, cx| cx.notify()),
                ]
            })
            .unwrap_or_default();
        Self {
            // A preview can outlive the payload in a rendered frame. It must
            // not retain the lifetime token used to establish drag ownership.
            source: drag.source.clone(),
            label: drag.label.clone(),
            owner: drag.owner.clone(),
            _observers: observers,
        }
    }
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.owner.upgrade().is_some_and(|owner| {
            let state = owner.read(cx);
            state.owns_pointer_drag()
                && state
                    .gesture
                    .as_ref()
                    .is_some_and(|gesture| gesture.source == self.source)
        });
        div().when(active, |this| {
            this.px_2()
                .py_1()
                .text_sm()
                .bg(cx.theme().accent)
                .text_color(cx.theme().accent_foreground)
                .rounded(cx.theme().radius)
                .shadow_md()
                .child(self.label.clone())
        })
    }
}

#[derive(Clone, PartialEq, gpui::Action)]
#[action(no_json, no_register)]
struct RevealFocusedRow;

/// Capture every release, even over a child control or outside the container.
/// Run cleanup after normal dispatch so a valid drop can commit first.
fn lifecycle(owner: WeakEntity<Interaction>, geometry: Rc<Geometry>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| geometry.measure(bounds, window),
        move |_, (), window, cx| {
            // This canvas paints after every row has been measured. Do not
            // schedule a recurring frame: only changed feedback notifies.
            let reveal = owner
                .update(cx, |state, cx| {
                    state.update_pointer(window, cx);
                    state.take_focus_reveal()
                })
                .ok()
                .flatten();
            if let Some(serial) = reveal {
                let owner = owner.clone();
                window.on_next_frame(move |window, cx| {
                    let focus = owner
                        .update(cx, |state, cx| {
                            state.focus_reveal_target(serial, window, cx)
                        })
                        .ok()
                        .flatten();
                    if let Some(focus) = focus {
                        // Release the source owner's lease before dispatch.
                        // The nearest nested Sortable owns the focused row.
                        focus.dispatch_action(&RevealFocusedRow, window, cx);
                    }
                });
            }
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                let serial = owner.upgrade().and_then(|owner| {
                    let state = owner.read(cx);
                    state
                        .gesture
                        .as_ref()
                        .filter(|gesture| gesture.input == Input::Pointer)
                        .map(|_| state.serial)
                });
                if let Some(serial) = serial {
                    let owner = owner.clone();
                    window.defer(cx, move |_, cx| {
                        _ = owner.update(cx, |state, cx| {
                            if state.serial == serial {
                                // GPUI owns payload retirement after mouse-up.
                                // Never stop another container's later drag.
                                state.cancel(cx);
                            }
                        });
                    });
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

fn keyboard(
    event: &KeyDownEvent,
    owner: &WeakEntity<Interaction>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(owner) = owner.upgrade() else {
        return;
    };
    owner.update(cx, |state, cx| state.cancel_expired_drag(cx));
    let state = owner.read(cx);
    let Some(gesture) = &state.gesture else {
        return;
    };
    if !state
        .focus(&gesture.source)
        .is_some_and(|focus| focus.is_focused(window))
    {
        return;
    }
    let input = gesture.input;
    let key = event.keystroke.key.as_str();
    if key == "tab" {
        owner.update(cx, |state, cx| state.cancel(cx));
        // Root or the platform keeps normal Tab and Shift-Tab navigation.
        return;
    }
    if event.keystroke.modifiers.modified() {
        return;
    }
    match key {
        "escape" => {
            owner.update(cx, |state, cx| state.cancel(cx));
            if input == Input::Pointer {
                cx.stop_active_drag(window);
            }
        }
        "up" | "down" if input == Input::Keyboard => {
            owner.update(cx, |state, cx| {
                state.step(
                    if key == "up" {
                        Direction::Previous
                    } else {
                        Direction::Next
                    },
                    window,
                    cx,
                );
            });
        }
        _ => return,
    }
    window.prevent_default();
    cx.stop_propagation();
}

impl RenderOnce for Sortable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut seen = HashSet::with_capacity(self.items.len());
        let valid_ids = self.items.iter().all(|item| seen.insert(item.id.clone()));
        let enabled = !self.disabled && self.on_reorder.is_some() && valid_ids;
        let identities = self
            .items
            .iter()
            .map(|item| ItemIdentity {
                id: item.id.clone(),
                disabled: item.disabled,
            })
            .collect();
        let owner = window.use_keyed_state((self.id.clone(), "sortable"), cx, |_, cx| {
            Interaction::new(cx)
        });
        let geometry = Rc::new(Geometry::new(self.items.len(), self.scroll_handle));
        owner.update(cx, |state, cx| {
            state.reconcile(identities, enabled, valid_ids, self.can_move, window, cx);
            state.set_geometry(&geometry);
        });
        let scope = owner.entity_id();
        let state = owner.read(cx);
        let container_focus = state.container_focus.clone();
        let gap = state.indicator_gap(cx);
        let active_source = state.gesture.as_ref().map(|gesture| gesture.source.clone());
        let announcement = state.announcement.clone();
        let total = self.items.len();
        let rows: Vec<_> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let identity = item.id.clone();
                let content_focus = owner.read(cx).content_focus(&identity);
                let label = item.label.clone();
                // Duplicate domain IDs must not create duplicate native keyed
                // controls. Content still renders, under inert diagnostic IDs.
                let row_id = if valid_ids {
                    identity.clone()
                } else {
                    ("invalid-sortable-item", index).into()
                };
                let mut handle = Button::new("handle")
                    .icon(Icon::new(gpui_kit_assets::IconName::GripVertical))
                    .ghost()
                    .when(active_source.as_ref() == Some(&identity), |handle| {
                        handle.primary()
                    })
                    .accessibility_label(format!("Reorder {}", item.label))
                    .disabled(!enabled || item.disabled)
                    .when(enabled && !item.disabled, |handle| handle.cursor_grab());

                if let Some(focus) = owner.read(cx).focus(&identity).filter(|_| valid_ids) {
                    handle = handle.track_focus(&focus);
                    if enabled && !item.disabled {
                        let drag = DragItem {
                            scope,
                            source: identity.clone(),
                            label: label.clone(),
                            owner: owner.downgrade(),
                            lifetime: Rc::new(()),
                        };
                        let drag_focus = focus.clone();
                        // Attach dragging to the semantic Button itself, so its
                        // own click handler still exposes native Press.
                        handle
                            .interactivity()
                            .on_drag(drag, move |drag, _, window, cx| {
                                drag_focus.focus(window, cx);
                                _ = drag.owner.update(cx, |state, cx| {
                                    state.begin_pointer(
                                        &drag.source,
                                        drag.label.clone(),
                                        &drag.lifetime,
                                        cx,
                                    );
                                });
                                cx.new(|cx| DragPreview::new(drag, cx))
                            });
                        let callback = self.on_reorder.clone();
                        let owner = owner.downgrade();
                        handle = handle.on_click(move |_, window, cx| {
                            focus.focus(window, cx);
                            cx.stop_propagation();
                            let request = owner
                                .update(cx, |state, cx| {
                                    state.cancel_expired_drag(cx);
                                    match state.gesture.as_ref() {
                                        Some(gesture) if gesture.input == Input::Pointer => None,
                                        Some(gesture) if gesture.source == identity => {
                                            state.finish(cx)
                                        }
                                        _ => {
                                            state.begin(
                                                &identity,
                                                label.clone(),
                                                Input::Keyboard,
                                                cx,
                                            );
                                            None
                                        }
                                    }
                                })
                                .ok()
                                .flatten();
                            if let (Some(request), Some(callback)) = (request, callback.as_ref()) {
                                callback(&request, window, cx);
                            }
                        });
                    }
                }

                let row_geometry = geometry.clone();
                let line_before = gap == Some(index);
                let line_after = index + 1 == total && gap == Some(total);
                h_flex()
                    .id(row_id)
                    .test_support()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .gap_2()
                    .items_center()
                    .child(handle)
                    .child(
                        div()
                            .id("content")
                            .when_some(content_focus, |content, focus| content.track_focus(&focus))
                            .flex_1()
                            .min_w_0()
                            .children(item.children),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| row_geometry.rows[index].set(Some(bounds)),
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .when(line_before || line_after, |row| {
                        row.child(
                            div()
                                .id("insertion-indicator")
                                .test_support()
                                .absolute()
                                .left_0()
                                .right_0()
                                .h(px(2.))
                                .bg(cx.theme().primary)
                                .when(line_before, |line| line.top_0())
                                .when(line_after, |line| line.bottom_0()),
                        )
                    })
            })
            .collect();

        v_flex()
            .id(self.id)
            .test_support()
            .relative()
            .w_full()
            .refine_style(&self.style)
            .track_focus(&container_focus)
            .tab_stop(false)
            .capture_key_down({
                let owner = owner.downgrade();
                move |event, window, cx| keyboard(event, &owner, window, cx)
            })
            .on_action({
                let owner = owner.downgrade();
                move |_: &RevealFocusedRow, window, cx| {
                    // Always consume this private action, including when this
                    // owner cannot scroll. An outer row may be an entire group.
                    cx.stop_propagation();
                    _ = owner.update(cx, |state, cx| state.reveal_focused_row(window, cx));
                }
            })
            .when(enabled, |this| {
                this.on_drag_move({
                    let owner = owner.downgrade();
                    move |event: &gpui::DragMoveEvent<DragItem>, window, cx| {
                        if event.drag(cx).scope != scope {
                            return;
                        }
                        _ = owner.update(cx, |state, cx| {
                            state.update_pointer(window, cx);
                        });
                    }
                })
                .when_some(self.on_reorder, |this, callback| {
                    // GPUI's typed drop handler consumes a matching payload
                    // before calling its predicate. Nested containers share
                    // our private payload type, so inspect source ownership
                    // in normal bubbling dispatch before retiring the drag.
                    // This listener is present before a drag starts; a fast
                    // start/release does not depend on an intervening paint.
                    this.on_mouse_up(MouseButton::Left, {
                        let owner = owner.downgrade();
                        let geometry = geometry.clone();
                        move |_, window, cx| {
                            if !cx.has_active_drag() {
                                return;
                            }
                            let Some(request) = owner
                                .update(cx, |state, cx| {
                                    if !state.owns_pointer_drag() {
                                        return None;
                                    }
                                    state.pointer_target(geometry.gap(window.mouse_position()), cx);
                                    Some(state.finish(cx))
                                })
                                .ok()
                                .flatten()
                            else {
                                return;
                            };
                            cx.stop_active_drag(window);
                            cx.stop_propagation();
                            if let Some(request) = request {
                                callback(&request, window, cx);
                            }
                        }
                    })
                })
            })
            .children(rows)
            .child(
                LiveRegion::new(("reorder-status", scope), announcement)
                    .absolute()
                    .size_0()
                    .overflow_hidden(),
            )
            .child(lifecycle(owner.downgrade(), geometry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sortable_builder() {
        let sortable = Sortable::new("sources")
            .item(
                SortableItem::new("first")
                    .accessibility_label("First source")
                    .disabled(true)
                    .child("A")
                    .children(["B", "C"]),
            )
            .items([SortableItem::new("second").child("D")])
            .disabled(true)
            .can_move(|movement, _| movement.item() != &ElementId::from("first"))
            .scroll_handle(&ScrollHandle::new())
            .gap_2()
            .on_reorder(|_, _, _| {});
        assert_eq!(sortable.id, "sources".into());
        assert_eq!(sortable.items.len(), 2);
        assert!(sortable.disabled);
        assert!(sortable.can_move.is_some());
        assert!(sortable.scroll_handle.is_some());
        assert!(sortable.on_reorder.is_some());
        let first = &sortable.items[0];
        assert_eq!(first.id, "first".into());
        assert_eq!(first.label, "First source");
        assert!(first.disabled);
        assert_eq!(first.children.len(), 3);
    }
}
