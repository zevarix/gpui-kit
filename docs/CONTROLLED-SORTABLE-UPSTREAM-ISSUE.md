# sortable: Add a controlled component for vertical reordering

## Problem

Settings and other small collections often need reordering while their rows
contain working switches, buttons or inputs. Applications currently assemble
drag handling, insertion feedback, keyboard commands, cancellation and scroll
coordination around those controls.

I would like to contribute a reusable `Sortable` component for this bounded
vertical-list interaction. The application supplies the current order and
decides whether to apply each move request.

## Proposed contract

This follows the [API direction requested in #2167](https://github.com/longbridge/gpui-kit/pull/2167#pullrequestreview-3973027849):
a stateless public `Sortable` / `SortableItem` composition, like Stepper, with
application-owned order. `Sortable` uses `RenderOnce`; private keyed state
retains the active interaction. There is no public collection-owning
`SortableState`.

Example render-method excerpt from the [complete prototype consumer](https://github.com/zevarix/gpui-kit/blob/4c0c3269c40626be283f8c1a053d2c2325621484/website/component/sortable.md#controlled-ordering):
the owning view stores `items: Vec<(ElementId, SharedString)>` and implements
the `request_reorder` method.

```rust
use gpui_kit::{prelude::*, *};
use gpui_kit::component::sortable::{Sortable, SortableItem};

Sortable::new("channel-order")
    .items(self.items.iter().map(|(id, label)| {
        SortableItem::new(id.clone())
            .accessibility_label(label.clone())
            .child(label.clone())
    }))
    .on_reorder(cx.listener(Self::request_reorder))
```

`on_reorder` takes `Fn(&SortableMove, &mut Window, &mut App) + 'static`.
`SortableMove` has private fields and readers `item()`, `target()` and
`placement()`; `SortablePlacement` is `Before` or `After` the target. The owner
resolves these stable IDs against its current collection, applies an accepted
request, and notifies its view. Ignoring a request leaves the supplied order
unchanged. The component clears its gesture before invoking the callback.

## Bounded scope

- **Flat lists and grouped composition.** Nest a `Sortable` inside an outer
  `SortableItem`. The outer callback moves a complete group with its children;
  each inner callback reorders only that group's children. Each container has
  an isolated interaction scope. The application owns group membership.
- **Handles and feedback.** Dedicated semantic Button handles start pointer
  dragging, with a preview showing the item name and one insertion indicator.
  Row controls retain their normal interaction.
- **Keyboard and focus.** Space/Enter begins or commits, Up/Down chooses an
  allowed destination, Escape cancels, and Tab/Shift-Tab cancels while continuing
  normal navigation. Focus follows the moved item.
- **Move policy.** A side-effect-free `can_move(Fn(&SortableMove, &App) -> bool)`
  controls pointer feedback, keyboard destinations and final commit.
  Disabling an item's handle prevents it starting a move; fixed-position rules
  belong in the move policy.
- **Scrolling.** `scroll_handle(&ScrollHandle)` binds one existing ancestor
  viewport for pointer edge auto-scroll and keyboard/focus reveal. The owner
  supplies the constrained scrolling region and `track_scroll` handle.

Cross-list transfers, horizontal/grid layouts, virtualization, arbitrary tree
reparenting and general ancestor-scroll chaining are outside this proposal.
Persistence and domain operations remain application responsibilities.

## Implementation and evidence

An AI-assisted [fork prototype](https://github.com/zevarix/gpui-kit/tree/4c0c3269c40626be283f8c1a053d2c2325621484/crates/component/src/sortable)
implements this contract by composing existing GPUI and Base facilities in
Component. The separate nested-wheel correction found during qualification is
now merged in [#4479](https://github.com/longbridge/gpui-kit/pull/4479).
The proposed Sortable contribution adds no GPUI engine changes or dependency
updates.

The [recorded qualification](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md)
belongs to combined Story candidate `4c0c3269`, using GPUI Pre 0.3.16 and Fast
0.1.22. On both Intel macOS and Windows, each backend passed 28 Sortable
integration tests, integration-target Clippy, Story builds and the documented
native checks. Native Sortable coverage includes flat/grouped handle dragging,
edge auto-scroll, keyboard commit/cancellation, nested focus navigation and
compact dark presentation with Large text.

Those results do not establish validation of a new branch on current upstream.
Audible screen-reader behavior, native Linux UI, other display scales, physical
trackpad wheel-phase behavior, performance profiling, minimum-supported-Rust
qualification and downstream application acceptance remain unverified. The
report preserves broader Base baseline failures; no whole-workspace pass is
claimed.

The focused PR would contain the Component implementation, regression tests,
Story and English/Chinese component documentation. Qualification notes and
evidence stay on the fork's separate documentation branch. The extracted branch
will receive its own checks, and the PR will list every public API addition.

Would this controlled API and bounded grouped-list scope be welcome as a
focused Sortable contribution?
