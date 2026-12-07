---
title: Sortable
description: Controlled reordering for short vertical lists, with dedicated handles and keyboard access.
maturity: [experimental]
---

# Sortable

`Sortable` requests changes to the order supplied by its owner. It provides a
dedicated handle, drag preview, insertion indicator and keyboard interaction;
the application owns the collection, its stable IDs and any persistence.
`SortableItem` keeps normal row content, including buttons and switches,
separate from the reorder handle.

**Prototype scope:** short, flat vertical lists that fit in their viewport.
Nested Sortable containers, cross-list transfers, edge auto-scroll,
virtualization and application-specific move predicates are not supported.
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
| Up / Down while reordering | Move the proposed destination one position |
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
it, changing its ordinal position. If the application requires fixed positions
or other domain rules, validate the request in its owner. This prototype does
not expose a predicate that also filters preview destinations.

## API

| Item | Contract |
| --- | --- |
| `Sortable::new(id)` | Create a vertical container with stable identity |
| `.item(item)` / `.items(items)` | Supply the current ordered `SortableItem` values |
| `.disabled(bool)` | Set reorder availability; defaults to `false` |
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

The Sortable story contains a four-row notification list with working Enabled
switches and Inspect buttons. Turn off **Apply moves** to observe an ignored
request without changing the order. **Enable reordering** and **Allow moving
Mobile push** demonstrate container and item availability. **Reverse order**
changes the owner's model directly; **Reset example** restores the initial
example. The current order and last applied or ignored request stay visible.

The story demonstrates the bounded prototype. It does not qualify nested
settings groups, large collections or ancestor scrolling.
