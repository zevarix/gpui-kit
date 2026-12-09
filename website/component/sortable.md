---
title: Sortable
description: Controlled reordering for bounded lists and groups, with handles, keyboard access and edge auto-scroll.
maturity: [experimental]
---

# Sortable

`Sortable` requests changes to the order supplied by its owner. It provides a
dedicated handle, drag preview, insertion indicator and keyboard interaction;
the application owns the collection, its stable IDs and any persistence.
`SortableItem` keeps normal row content, including buttons and switches,
separate from the reorder handle.

**Prototype scope:** bounded vertical lists and groups, including content taller
than its viewport. Nest a Sortable inside a group's content to reorder groups
and their rows independently. Use `can_move` for application-specific
destination rules and `scroll_handle` to opt into drag edge scrolling.
Cross-list transfers and virtualization are not supported.
This prototype is not part of the GPUI Kit 0.13.0 release.

## Import

```rust
use gpui_kit::component::sortable::{
    Sortable, SortableItem, SortableMove, SortablePlacement,
};
```

Call `gpui_kit::init(cx)` before opening the window, as for other styled
components. Sortable uses the handle Button's normal activation behavior.

## Controlled ordering

Supply items in their current order. A valid commit calls `on_reorder` once
with the moved item's ID, a target item's ID, and `Before` or `After` placement.
Resolve those IDs against the owner's current collection, update that collection
if the move is allowed, and call `cx.notify()`.

This complete view shows the ownership contract:

```rust
use gpui_kit::{Context, ElementId, IntoElement, Render, SharedString, Window, prelude::*};
use gpui_kit::component::sortable::{
    Sortable, SortableItem, SortableMove, SortablePlacement,
};

struct ChannelOrder {
    items: Vec<(ElementId, SharedString)>,
}

impl Default for ChannelOrder {
    fn default() -> Self {
        Self {
            items: [
                ("desktop", "Desktop alerts"),
                ("email", "Email digest"),
                ("mobile", "Mobile push"),
            ]
            .into_iter()
            .map(|(id, label)| (id.into(), label.into()))
            .collect(),
        }
    }
}

impl ChannelOrder {
    fn request_reorder(
        &mut self,
        movement: &SortableMove,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self.items.iter().position(|(id, _)| id == movement.item());
        let target = self.items.iter().position(|(id, _)| id == movement.target());
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        if source == target {
            return;
        }

        let gap = target + usize::from(movement.placement() == SortablePlacement::After);
        let insertion = gap - usize::from(source < gap);
        let item = self.items.remove(source);
        self.items.insert(insertion, item);
        cx.notify();
    }
}

impl Render for ChannelOrder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Sortable::new("channel-order")
            .w_full()
            .items(self.items.iter().map(|(id, label)| {
                SortableItem::new(id.clone())
                    .accessibility_label(label.clone())
                    .child(label.clone())
            }))
            .on_reorder(cx.listener(Self::request_reorder))
    }
}
```

The component clears its pending gesture before invoking the callback. The
callback may synchronously update or remove the view. If the owner ignores the
request, the supplied order stays unchanged and the gesture ends. There is no
collection-owning `SortableState` and no implicit save operation.

A container without `on_reorder` is inert: its handles do not offer reordering.
Register a callback only when the owner can handle a move request.

## Groups and nested lists

Model a group as an outer `SortableItem`, then put an inner `Sortable` in
that item's content. The outer callback moves the whole group value, including
its children. Each inner callback resolves the request only against its own
group. The application owns the hierarchy; there is no separate group state
object in the component.

For a view whose groups have `id`, `label` and `items` fields, the render
composition is:

```rust
Sortable::new("groups")
    .items(self.groups.iter().map(|group| {
        let group_id = group.id.clone();
        SortableItem::new(group_id.clone())
            .accessibility_label(group.label.clone())
            .child(
                Sortable::new("rows")
                    .items(group.items.iter().map(|(id, label)| {
                        SortableItem::new(id.clone())
                            .accessibility_label(label.clone())
                            .child(label.clone())
                    }))
                    .on_reorder(cx.listener(move |this, movement, window, cx| {
                        this.request_item_reorder(&group_id, movement, window, cx);
                    })),
            )
    }))
    .on_reorder(cx.listener(Self::request_group_reorder))
```

The two owner methods apply the same identity-based move shown above:
`request_group_reorder` searches the group collection, while
`request_item_reorder` first resolves `group_id` and then searches that
group's items. Moving a whole group preserves its children and their state.
The Story includes this composition with working row switches and buttons.

Dragging a group over a nested row or control still targets the outer group
order. A child drag remains within the inner list that started it; releasing
over another group does not request a transfer. Containers do not consume one
another's drags, even when their local row IDs repeat. Keyboard reordering
likewise applies only to the focused handle's list.

Keep this composition bounded. It does not provide tree reparenting,
cross-group transfers or virtualization. Each list explicitly chooses its
scroll owner as described below.

## Identity and dynamic changes

Keep the container ID stable and give every item a unique ID within that
container. Use domain IDs, not row indexes or translated labels. Changing a
label must not change the item's identity. Separate sibling containers can
reuse local item IDs; a drag remains in the container where it started.

An external change to the supplied ID order cancels a pending gesture. Removing
its source or target, changing an item's disabled state, disabling the container,
or removing the callback also cancels it. Duplicate IDs disable reordering rather than choosing an
arbitrary row. The owner should still resolve IDs against its current model
before applying a request.

## Pointer interaction

Drag the dedicated grip handle. A row's buttons, switches and other controls
retain their own pointer and keyboard behavior. Only the handle starts a drag;
the preview shows the item's name rather than cloning its interactive contents.
Clicking the handle also begins a staged reorder: use Up or Down to choose a
position, then click the handle again to commit.

The upper half of a target row requests insertion before it; the lower half
requests insertion after it. Adjacent edges share one insertion gap and one
indicator. Gaps that would leave the order unchanged do not request a move.
Hovering changes the proposed destination without changing the owner's order.

Release over a valid destination to request the move. Escape or release outside
the list cancels it. A cancelled or ignored move leaves no active insertion
indicator and the next gesture can begin normally.

## Scrolling

Keep a `gpui_kit::ScrollHandle` on the owning view and initialize it once with
`ScrollHandle::default()`. Attach it to the ancestor that owns the viewport,
then pass that same handle to `Sortable::scroll_handle`. The viewport needs a
constrained height and vertical scrolling:

```rust
use gpui_kit::{div, ScrollHandle};
use gpui_kit::base::ScrollBounce;
use gpui_kit::component::{scroll::ScrollableElement as _, v_flex};

v_flex()
    .relative()
    .h_64()
    .w_full()
    .min_h_0()
    .overflow_hidden()
    .child(ScrollBounce::new(
        "channel-scroll-bounce",
        &self.scroll_handle,
        div()
            .id("channel-viewport")
            .relative()
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll_handle)
            .child(
                Sortable::new("channel-order")
                    .scroll_handle(&self.scroll_handle)
                    .items(self.items.iter().map(|(id, label)| {
                        SortableItem::new(id.clone())
                            .accessibility_label(label.clone())
                            .child(label.clone())
                    }))
                    .on_reorder(cx.listener(Self::request_reorder)),
            ),
    ))
    .vertical_scrollbar(&self.scroll_handle)
```

The existing `ScrollBounce` coordinates mouse-wheel ownership with enclosing
Kit scroll areas. Keep the scrollbar outside its wrapper so it stays fixed
while the content moves. A raw `overflow_y_scroll` div alone does not join that
nested wheel routing.

This extends the controlled view above with a retained `scroll_handle` field.
`scroll_handle` connects to an existing ancestor; it does not create a second
viewport, attach `track_scroll`, or choose a scrollbar. Use the handle of the
actual ancestor containing this list, not an unrelated scroll area. Recreating
the handle during every render would lose that connection.

Hold a drag near the top or bottom of the visible viewport to scroll. The
pointer may stay still: as rows move beneath it, the insertion target updates
from their current positions. The viewport comes from the handle's measured
bounds, intersected with the list's current clipping region. The full height
of the list is not treated as the viewport.

Only the source list drives scrolling for its gesture. For grouped settings,
pass the same outer viewport handle to the outer Sortable and each inner
Sortable that should scroll that viewport. If an inner list instead has its
own scroll area, pass its own ancestor's handle. The component does not also
scroll another ancestor or transfer the row between lists.

Scrolling stops at the top and bottom limits, in the middle of the viewport,
or when the pointer leaves the visible source list. Returning to an edge can
resume it while the same drag is held. A completed or cancelled gesture stops
scrolling before the owner callback; source removal, disabling, unmounting,
window closure and external drag cancellation also stop it. Idle lists
schedule no recurring scroll work.

Continuous edge scrolling applies to pointer drags. With a configured scroll
handle, Up and Down also adjust the viewport once to reveal the chosen
insertion edge; they do not start a recurring scroll task. The keyboard's
begin, commit and cancel contract remains unchanged.

When a move ends, the configured viewport also reveals the source handle at
its current owner-supplied position if that handle still has focus. This applies
after accepted or ignored requests and cancellation. Tab and Shift-Tab continue
normal focus departure. If focus moves to a handle or row control within the
container, the nearest Sortable reveals that newly focused row through its
configured viewport. It preserves the actual focus target and leaves an
outside control's focus and the list's scroll offset alone. The component does
not scroll back to the departed handle.

This reveal uses measured row bounds. It does not guarantee visibility of an
arbitrary control inside a leaf row that is itself taller than the viewport.

This is a bounded settings list, not a virtualized collection; use List or
DataTable for collection-scale data.

## Keyboard and accessibility

Each handle is a semantic Button named `Reorder {item label}`. Set
`accessibility_label` to the item's meaningful name, even when its visible row
contains richer content. The fallback name is `Item` when the label is omitted.
The component uses a stable LiveRegion for reorder
status without moving accessibility focus to the message.

| Input | Result |
| --- | --- |
| Tab / Shift-Tab | Follow the normal control order |
| Click / native Press / Space / Enter on a handle | Begin reordering, or commit the pending destination |
| Up / Down while reordering | Move to the next allowed destination |
| Escape | Cancel without a move request |
| Tab / Shift-Tab while reordering | Cancel, then continue normal navigation |

The first and last positions are bounded; moving beyond them does not wrap.
Committing an unchanged position does not call `on_reorder`. After the owner
applies a move, keyboard focus stays with the same item's handle. If the active
item disappears, focus falls back to an eligible surviving handle or the
containing list.

Native accessibility Press follows the handle's begin/commit action. A semantic
Button and a LiveRegion provide that integration; actual screen-reader speech
and native action delivery still depend on the platform adapter.

Rows are not listbox options and reordering does not create a selection model.
Child controls keep their own roles, labels and tab stops.

## Disabled behavior

`Sortable::disabled(true)` disables reordering for the whole list.
`SortableItem::disabled(true)` prevents that item from initiating a move.
Neither setting disables the application's child controls.

A disabled item is **not a fixed anchor**: another item can move before or after
it, changing its ordinal position. Use `can_move` to enforce fixed positions
or other destination rules, and validate the request in its owner.

## Allowed moves

`Sortable::can_move` accepts a readonly predicate:

```rust
Fn(&SortableMove, &App) -> bool + 'static
```

Without a predicate, all otherwise valid moves within the source container are
allowed. A predicate cannot permit a cross-list transfer or bypass disabled
sources, duplicate IDs or no-op suppression.

The same rule filters the pointer insertion indicator, the keyboard's candidate
destinations, and the final commit. Up and Down skip forbidden destinations;
if no permitted destination remains in that direction, the candidate stays
where it is. A denied pointer destination has no insertion indicator and does
not call `on_reorder`.

Keep the predicate free of side effects: it can run more than once while
rendering or processing input. It may read current application state through
`&App`. Notify the owning view when that state changes so feedback is refreshed,
and validate the request against the current model before applying it.

For example, this rule keeps a `desktop` item at the beginning of a list
that initially places it there:

```rust
fn desktop_first(movement: &SortableMove) -> bool {
    movement.item() != &ElementId::from("desktop")
        && (movement.target() != &ElementId::from("desktop")
            || movement.placement() == SortablePlacement::After)
}
```

Add `.can_move(|movement, _| desktop_first(movement))` to the Sortable builder
and use the same rule in the owner callback. Set `.disabled(true)` on the
`desktop` item so its handle also communicates that it cannot move.
Disabling that handle alone would still let other items move before it.
A predicate filters destinations; it does not disable the source handle.

## API

| Item | Contract |
| --- | --- |
| `Sortable::new(id)` | Create a vertical container with stable identity |
| `.item(item)` / `.items(items)` | Supply the current ordered `SortableItem` values |
| `.disabled(bool)` | Set reorder availability; defaults to `false` |
| `.can_move(predicate)` | Filter destinations with `Fn(&SortableMove, &App) -> bool`; defaults to allowing valid moves |
| `.scroll_handle(&ScrollHandle)` | Opt into drag edge scrolling through an existing ancestor viewport; defaults to no auto-scroll |
| `.on_reorder(callback)` | Receive `Fn(&SortableMove, &mut Window, &mut App)` requests |
| `SortableItem::new(id)` | Create a row with stable identity |
| `.accessibility_label(label)` | Name the item for the handle, preview and announcements |
| `.child(content)` / `.children(content)` | Compose application-owned row content |
| `.disabled(bool)` | Prevent this item initiating a reorder |
| `SortableMove::item()` | Read the moved item's `&ElementId` |
| `SortableMove::target()` | Read the destination item's `&ElementId` |
| `SortableMove::placement()` | Read `SortablePlacement::Before` or `After` |

`Sortable` implements `Styled` for container presentation. Keep application
spacing and typography on the relative scale and use the active theme's colors.
The component owns its handle lane and insertion feedback.

## Gallery

The Sortable story contains twelve named notification channels in a bounded
scroll viewport, with working Enabled switches and Inspect buttons. Turn off **Apply moves** to observe an ignored
request without changing the order. **Enable reordering** and **Allow moving
Mobile push** demonstrate container and item availability. **Reverse order**
changes the owner's model directly; **Reset example** restores the initial
example and returns the viewport to the top. The current order and last
applied or ignored request stay visible.

The **Grouped channels** section has Personal, Team and Project groups, each
with six channels, Enabled switches and Inspect buttons. All groups share one
viewport. The outer handles move whole groups; inner handles reorder channels
within their group.
Desktop alerts remains first through a disabled source handle plus the
`can_move` policy. **Apply grouped moves** can ignore either kind of request,
and **Reset groups** restores the example and returns its viewport to the top.
Group and child order remain visible.

Hold a drag near an edge without moving the pointer to observe scrolling and
retargeting. The examples keep the data bounded; large collections still need
virtualization. Native Windows/macOS rendering, accessibility Press delivery
and screen-reader speech require separate platform qualification.
