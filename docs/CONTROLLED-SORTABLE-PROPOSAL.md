# Controlled sortable lists

Status: controlled flat-list prototype candidate. Grouped behavior and edge
auto-scroll remain planned work. Native platform and visual qualification are
outstanding.

Baseline: GPUI Kit `c9fbc41e6511c38f98579d2b9f778d3b6896142f`
(v0.13.0). This proposal follows the [Design Guides](../website/docs/design-guides.md)
and [Coding Guides](../website/docs/coding-guides.md).

## Problem and intended outcome

Applications need to reorder settings, sources, and other small collections while
keeping their existing row controls usable. Today, GPUI provides drag events and
GPUI Component provides draggable ListItem rows, but each application still
coordinates drag identity, insertion feedback, cancellation, keyboard commands,
group boundaries, and scrolling.

The intended outcome is a reusable, controlled vertical sortable list. It must
support both ordinary lists and the grouped settings pattern that motivated it:
move a group as one object, or reorder children within their group, without
accidentally transferring a child into a different group. Long lists must remain
usable through an explicit scroll owner and edge auto-scroll. The application
continues to own ordering, grouping rules, persistence, and domain operations.

A useful first prototype is smaller than that complete outcome. Flat-list
interaction can be implemented and reviewed first, but grouped behavior and
auto-scroll remain explicit integration requirements below. A flat-list prototype
alone is not completion of this proposal.

## Existing groundwork

Reuse current implementation rather than replace it:

- [ListItem](../crates/component/src/list/list_item.rs) implements GPUI's
  `InteractiveElement` and `StatefulInteractiveElement`. Its native drag APIs
  became available through [PR #2639](https://github.com/longbridge/gpui-kit/pull/2639).
- The [List story](../crates/story/src/stories/list_story.rs) already
  demonstrates a drag preview, pointer-based before/after targeting, a normalized
  insertion gap, and owner-side collection updates. The new contribution is a
  reusable interaction contract, not the invention of these individual effects.
- [AutoScroll](../crates/base/src/auto_scroll.rs) provides an existing
  edge-zone calculation, timer-driven scrolling, and cancellation.
- [Button](../crates/component/src/button/button.rs) supplies semantic
  activation, focus and disabled behavior.
  [LiveRegion](../crates/component/src/live_region.rs) supplies status
  announcements.
- [Stepper](../crates/component/src/stepper/stepper.rs) demonstrates a
  controlled `RenderOnce` container with typed child parts.

Earlier [PR #2167](https://github.com/longbridge/gpui-kit/pull/2167) proposed
`Sortable<T>` and `SortableState<T>` but was closed without merging after
inactivity. The [maintainer review](https://github.com/longbridge/gpui-kit/pull/2167#pullrequestreview-3973027849)
asked for a `Sortable` container, `SortableItem` parts, and a stateless public
composition like Stepper, without a collection-owning `SortableState`.
That review is useful design precedent, not present approval of a new change.

## Ownership and boundaries

The first implementation belongs entirely in `crates/component`, composing
existing GPUI and Base facilities. It does not modify `gpui-base`, add a crate,
or introduce a dependency.

| Owner | Responsibility |
| --- | --- |
| Application | Authoritative item order, domain IDs, group membership, allowed moves, saving and error recovery |
| Sortable | Drag and keyboard interaction, target calculation, focus continuity, insertion feedback, cancellation and scoped move requests |
| Existing primitives | Pointer dispatch, semantic buttons, focus, theme tokens and auto-scroll timing |

There is no public collection-owning state object, persistence format, or global
reorder registry. Public components use `RenderOnce`. A private element-keyed
interaction entity may retain the active gesture, focus handles and bounded
geometry; it must not become a second copy of the application's data model.

The container supplies a vertical composition and an explicit handle lane. Row
content stays application-supplied. Source names, catalog providers, network
operations, and saving preferences remain outside the component.

## Prototype public contract

The flat-list candidate implements the following API. The
[Sortable guide](../website/component/sortable.md) documents its current behavior
and includes a complete controlled consumer. These signatures are a contribution
candidate; upstream acceptance is not assumed.

| Prototype item | Contract |
| --- | --- |
| `Sortable::new(id)` | Creates a vertical container with a stable element identity |
| `Sortable::item(item)` / `items(items)` | Supplies the currently ordered `SortableItem` values |
| `Sortable::disabled(bool)` | Disables reordering and cancels an active gesture when it becomes disabled |
| `Sortable::on_reorder(callback)` | Requests one move; the application decides whether and how to update its model |
| `SortableItem::new(id)` | Identifies an item independently of its current visible position |
| `SortableItem::accessibility_label(label)` | Names the item for its handle, preview and status announcements |
| `SortableItem::child(content)` / `children(content)` | Supplies row presentation and interactive content |
| `SortableItem::disabled(bool)` | Prevents this item initiating a move; it does not promise a fixed ordinal position |
| `SortableMove` | A value with private fields and readers for `item()`, `target()` and `placement()` |
| `SortablePlacement` | Before or after the target item |

Use `Styled` for presentation customization and the existing semantic control
size conventions where the handle needs them. A container without a move
callback must not advertise an active reorder affordance.

The move callback receives `&SortableMove`, `&mut Window`, and `&mut App`.
It is a semantic request, not an invented click event. The callback runs once
after the component has cleared the pending gesture, so it may synchronously
replace or remove the container. The owner updates its model and notifies its
view; ignored requests leave the supplied order unchanged. A future scrolling
integration must also stop its scrolling before invoking the callback.

### Identity and reconciliation

Item IDs must be unique within their container and stable across reorder,
insertion, and label changes. Never derive them from a mutable row index or
translated name. The container also has stable identity, and different
containers have separate interaction scopes.

`SortableMove` names the moved item and a target item, with before/after
placement. It does not expose a captured array index as the authority for the
operation. The owner resolves those IDs against its current collection.

The prototype cancels a pending gesture when the supplied ID order, item
availability, container availability, or callback availability changes. It never
redirects a stale index to a new occupant. Duplicate IDs make reordering inert
and produce a diagnostic; the rows still render. The owner must resolve the
request's IDs against its current model before applying it. A future generic
allowed-move policy must govern both preview and commit.

A disabled source may shift position when another item moves past it. An
application requiring fixed anchors or additional group rules needs an explicit
move predicate, not an implied interpretation of disabled state. The precise
generic predicate name and signature should be settled during integration;
both its preview and commit paths must use the same policy.

## Pointer interaction

1. Start dragging from the dedicated grip handle. Row switches, text inputs,
   buttons and links retain their normal interaction.
2. Draw a preview using the item name or a deliberate presentation callback.
   Do not reparent an interactive row into the preview or clone its behavior.
3. Determine before or after from the pointer position relative to the target
   row's midpoint. The source's original direction alone is not sufficient.
4. Normalize adjacent edges into one insertion gap so there is one indicator.
   Suppress no-op gaps adjacent to the source and invalid targets.
5. On a valid drop, clear transient state and request exactly one move.
   Hovering never commits an order change.
6. Escape, an outside drop, removal, or disabling cancels the gesture without a
   move callback. Stale indicators and scrolling stop immediately.

Use a themed insertion line, a visible handle, and clear focus treatment.
No product-specific colors or default reorder animation are needed. The default
medium control density must remain usable with larger rem sizes and long labels.

## Keyboard, focus and accessibility

The handle is a named semantic Button, including native accessibility Press.
Do not replace it with a clickable div merely to attach dragging.

- Tab and Shift-Tab follow normal control order.
- Clicking or activating a handle with Space, Enter, or native accessibility
  Press begins reordering without dragging.
- Up and Down move the candidate insertion position within the current scope.
- Clicking or activating the handle again commits a valid candidate; Escape
  cancels.
- Tab or Shift-Tab cancels the pending reorder and continues normal navigation,
  without trapping focus.
- A commit retains focus on the same item's handle after the owner reorders.
  If the item disappears, restore a valid nearby or containing focus target.
- Disabled state, invalid destinations and no-op moves behave the same for
  keyboard and pointer.
- Use LiveRegion to announce the active item and candidate position without
  moving screen-reader focus or repeating announcements every frame.

The row is not a selectable listbox option merely because it can move. Child
controls retain their own semantics, labels and tab stops. The handle's label
must name its item; visually repeated names are not a substitute for stable IDs.

## Grouped lists and drop scopes

The grouped integration must cover two independent operations:

- Reorder whole groups as atomic items, keeping their children attached.
- Reorder children within one group.

The framework supplies scope isolation and a generic allowed-move seam; the
application supplies hierarchy and domain policy. It must not automatically
permit cross-list movement because two lists share a Rust payload type. Cross-
group transfers, tree reparenting and arbitrary nesting are not first-prototype
features.

For the full grouped outcome, an outer group's drag must continue to work when
the pointer crosses the group's nested child list. A child reorder must remain
inside its own scope. Unrelated sibling lists must not consume or change each
other's gestures. Test these relationships with generic group/item names.

### Current GPUI dependency

At Zed revision `278361180c07efbbe137a99321888c3c5a014aa4`, the MouseUp
drop handler in [GPUI div.rs](https://github.com/zed-industries/zed/blob/278361180c07efbbe137a99321888c3c5a014aa4/crates/gpui/src/elements/div.rs)
takes the active drag before evaluating a matching target's `can_drop`
predicate. A rejected drop does not restore that drag for a parent target.
A [separate GPUI candidate](https://github.com/zevarix/zed/commit/40d2d7a866f103532af080851331d114fdce2b7d)
restores rejected drags and adds dispatch-level regression tests. That candidate
is not an accepted upstream contract or a released dependency. This Component
prototype keeps GPUI Kit's locked dependencies and does not rely on the separate
fix.

Separate runtime scope IDs with one shared payload type are therefore not, by
themselves, a sufficient nested-drop solution. Before claiming grouped support,
either prove a composition that avoids registering an incompatible receiver,
or qualify a GPUI change that preserves a rejected drag for the intended parent.
Keep that core fix separate from this Component proposal. Do not patch Base or
silently rely on a local renderer fork.

Until that condition is met, the prototype must state that nested sortable
containers are unsupported. Grouped acceptance remains outstanding.

## Scrolling and lifecycle

Long sortable lists need a known viewport and exactly one scroll owner.
Reuse `gpui_base::AutoScroll`; do not add another timer or velocity algorithm.

The integration should expose a deliberate scroll-owning composition or a
validated connection to an existing scroll owner. Merely accepting a
`ScrollHandle` is insufficient if the component cannot identify its viewport.
The full content bounds of an unconstrained list are not the viewport bounds.

While a valid drag is held near a viewport edge, scroll the owning list and
recompute the candidate from current geometry, including when the pointer is
stationary. Clamp at the collection boundaries. An inner list and its ancestor
must not both auto-scroll the same gesture.

Stop scrolling on drop, Escape, outside cancellation, loss of the source,
disabling, window close, and unmount. Retain the task on its interaction owner;
do not detach a recurring task. An idle list must schedule no recurring work.

The first prototype may use a short bounded list to isolate its controlled
contract. It must not advertise long-list completion until this scrolling
behavior is implemented and verified. Virtualization is a later design:
do not render collection-scale datasets through an unbounded `items` builder
or imply that this settings-list component replaces List or DataTable.

## Implementation sequence

### 1. Controlled interaction prototype

The candidate adds the Component module and an owner-controlled Story example.
It implements flat vertical ordering, stable IDs, handles, midpoint targeting,
one insertion line, keyboard commit/cancel, disabled state and focus retention.
The example includes working switches and buttons and can deliberately ignore
move requests. External interaction tests exercise the actual component and
owner-visible outcomes.

At this boundary, expose its actual limits: no nested sortable containers,
cross-list transfers, virtualization or unqualified ancestor auto-scroll.

### 2. Grouping and scrolling qualification

Resolve the nested-drop dependency or prove a safe composition. Add generic
nested and sibling scope stories, the allowed-move seam, and explicit scrolling
integration using AutoScroll. Exercise a long list and groups while the pointer
crosses child controls and scroll edges.

This completes the intended reusable settings interaction. It still leaves
application-specific hierarchy policy and persistence with the owner.

### 3. Downstream integration

Use the component in the motivating application's settings view, after its
current dependency and native acceptance state are reconciled. Replace generic
interaction plumbing while retaining domain ordering rules. Qualify group and
child moves, invalid moves, saving/disabled transitions and persisted order
through the actual application on Windows and macOS.

Do not remove existing application workarounds solely because a prototype
compiles or an upstream PR merges.

## Prototype implementation files

- `crates/component/src/sortable/mod.rs`: public API, semantic handle composition,
  pointer dispatch, geometry observation and preview.
- `crates/component/src/sortable/interaction.rs`: private keyed gesture, focus
  and lifecycle state.
- `crates/component/src/sortable/model.rs`: placement and geometry logic with
  focused behavior tests.
- `crates/component/src/lib.rs`: module export. Existing Button activation and
  contextual event handling require no new global action registration.
- `crates/story/src/stories/sortable_story.rs`,
  `crates/story/src/stories/mod.rs`, and `crates/story/src/gallery.rs`: gallery
  example and registration.
- `crates/kit/tests/integration/sortable.rs` and its `main.rs` registration:
  external-style interaction coverage.
- `website/component/sortable.md` and
  `website/zh-CN/component/sortable.md`: paired public documentation of the
  implemented candidate and its limits.

This internal proposal is single-language by the repository's documentation
convention. It does not change canonical guides, Base, Shell or the consuming
applications.

## Validation and acceptance

Validate behavior through real component interactions and owner-visible
outcomes, not only by calling private reorder functions.

| Boundary | Required evidence |
| --- | --- |
| Controlled prototype | Pointer moves up/down and to first/last position; adjacent no-op gaps; one callback; owner accepts or ignores the request; keyboard commit/cancel/Tab; focus follows stable identity; disabled behavior; working child controls |
| Dynamic inputs | Source/target removal and external ordering changes during a gesture cancel or reconcile safely; duplicate identity is diagnosed; no stale callback acts on an unrelated item |
| Grouping | Whole-group and child moves remain distinct; a parent's drag works over nested child content; denied cross-scope moves have no indicator or callback; sibling scope isolation; exactly one successful owner callback |
| Scrolling | Stationary edge drag advances and retargets; top/bottom limits clamp; only the intended viewport scrolls; cancellation and unmount stop recurring work |
| Presentation | One correctly placed insertion line; handle and preview remain legible; child controls stay usable; light/dark themes, long labels, larger rem size and narrow windows |
| Native integration | Windows and macOS real-window pointer/keyboard behavior; accessibility Press, labels, focus and status; inspect screenshots of meaningful drag, indicator, keyboard and grouped states |

Use a combined builder-contract test and focused pure geometry/placement tests.
Add Kit UI integration tests for the interactions above, including an owner that
intentionally ignores a request. Native checks supplement automated tests for
platform input/accessibility and visual behavior; neither substitutes for the
other.

For an implementation candidate, run formatting, affected Component/Kit tests,
Clippy and the relevant Story. Qualify both default GPUI and GPUI Fast builds
using the repository's existing commands and feature combinations. Identify
baseline failures separately; do not claim a failure was resolved by an unrelated
component change. The checked-in tests cover the bounded prototype; grouped
behavior and auto-scroll need their own subsequent coverage. Native Windows and
macOS visual, accessibility-action and screen-reader qualification remain
outstanding. Headless interaction tests do not establish those native outcomes.

The eventual PR must list every public API addition and its purpose, credit the
earlier proposal, include representative evidence, and state its completed scope
and remaining limits. Maintainer acceptance is not assumed.

## Decisions to settle in the prototype

1. Qualify the controlled API through the Story consumer and current maintainer
   feedback, using the prior review as precedent.
2. Choose the smallest generic move-validation and scope contract that supports
   grouped settings without turning Sortable into a tree model.
3. Choose the explicit scroll owner/viewport API; prove stationary-pointer
   retargeting and cleanup before exposing long-list support.
4. Resolve or avoid the current nested-drop behavior before claiming nested
   sortable containers work.
