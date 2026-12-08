# Controlled sortable lists

Status: controlled flat and grouped lists with move policies and opt-in edge
scrolling. The scoped Sortable behavior passes through both pinned GPUI backends
on Windows and Intel macOS. The
[Windows report](CONTROLLED-SORTABLE-NATIVE-QUALIFICATION.md) and
[frozen macOS report](CONTROLLED-SORTABLE-MACOS-QUALIFICATION.md) preserve the
earlier qualification at their exact source and binary identities. The Mac report
retains an initial unexplained posted-input anomaly and successful instrumented
repeats.

The later upstream merge at `9be8874a` has now received its own bounded
[merge qualification](CONTROLLED-SORTABLE-MERGE-QUALIFICATION.md). Its focused
Sortable tests, Clippy, builds, and scoped reorder/focus checks pass on both
platforms and backends. Native macOS and explicit-frame public-API diagnostics
also reproduce an open nested Base bounce lifecycle defect. That finding prevents
an unqualified pass for the merged candidate. The separate
[Base correction proposal](CONTROLLED-SORTABLE-BASE-CORRECTION.md) defines the
private correction and regression scope; no Base production change has been made.

Qualification snapshot: the previously tested `3e853367` implementation and
its macOS evidence remain preserved on
`qualification/sortable-macos-20261208`. The newer merge results do not rewrite
those earlier observations. Select a downstream revision using its own report
and the disposition of the reproduced Base defect.

Audible screen-reader testing, other native/display configurations, and actual
downstream integration remain outstanding. The updated
[Fetcher migration plan](CONTROLLED-SORTABLE-FETCHER-INTEGRATION.md) reconciles
its merged layout design and the planned native-layout workstream. It prepares
dependency and Settings adoption without claiming that implementation has begun.

Implementation baseline: GPUI Kit `baa7c52a22c7cf3ce31496bae27c13132e581c55`
(v0.13.0 workspace), including the upstream canonical-test compatibility fix.
The proposal began at `c9fbc41e6511c38f98579d2b9f778d3b6896142f`. It follows
the [Design Guides](../website/docs/design-guides.md) and
[Coding Guides](../website/docs/coding-guides.md).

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

The candidate covers bounded flat lists and the grouped composition. The
scrolling step adds an explicit connection to an existing ancestor viewport.
Its qualification requirements are below; headless scrolling evidence alone
does not complete the native or downstream application outcome.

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

The implementation belongs entirely in `crates/component`, composing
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

The list, grouped-list and scrolling candidate implements the following API. The
[Sortable guide](../website/component/sortable.md) documents its current behavior
and includes a complete controlled consumer. These signatures are a contribution
candidate; upstream acceptance is not assumed.

| Prototype item | Contract |
| --- | --- |
| `Sortable::new(id)` | Creates a vertical container with a stable element identity |
| `Sortable::item(item)` / `items(items)` | Supplies the currently ordered `SortableItem` values |
| `Sortable::disabled(bool)` | Disables reordering and cancels an active gesture when it becomes disabled |
| `Sortable::can_move(predicate)` | Filters pointer/keyboard destinations and commit with `Fn(&SortableMove, &App) -> bool + 'static` |
| `Sortable::scroll_handle(&ScrollHandle)` | Opts into pointer edge scrolling through the measured viewport of an existing ancestor |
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
view; ignored requests leave the supplied order unchanged. Any active scrolling
must stop before invoking the callback.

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
request's IDs against its current model before applying it.

A disabled source may shift position when another item moves past it.
`Sortable::can_move` supplies the explicit rule for fixed anchors or other
application restrictions. Its readonly predicate defaults to allowing valid
same-scope moves and governs pointer feedback, keyboard destinations and commit.
Up and Down skip forbidden destinations; a denied pointer destination has no
indicator or callback. No-op, disabled-source and cross-scope restrictions
remain in force regardless of the predicate.

The predicate must be free of side effects because it may run more than once
during input or rendering. It can read current application state through
`&App`; owners notify their view when relevant state changes and still validate
the request before applying it. A predicate constrains destinations rather than
automatically disabling the source handle.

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
- Up and Down move to the next allowed candidate position within the current scope.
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

The grouped candidate composes ordinary Sortable containers for two independent
operations:

- Reorder whole groups as atomic items, keeping their children attached.
- Reorder children within one group.

The framework supplies scope isolation and a generic allowed-move seam; the
application supplies hierarchy and domain policy. It must not automatically
permit cross-list movement because two lists share a Rust payload type. Cross-
group transfers, tree reparenting and arbitrary-depth tree behavior are outside
this bounded grouped candidate.

The outer container treats each group as one item; the application callback
moves the complete group value, keeping its children attached. An inner
container has its own identity and callback, which resolves row IDs only within
its group. Local row IDs may repeat in different groups without sharing
interaction state.

An outer group's drag continues to target group order when the pointer crosses
a nested child list. A child reorder remains inside its source scope.
Unrelated sibling lists do not consume or change each other's gestures.
The Story demonstrates this with generic Personal, Team and Project channel
groups, working row controls, ignored requests, and a fixed-first-item policy.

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

The locked default GPUI and GPUI Fast dependencies have this consuming-drop
behavior as well. Merely adding a scope check to `can_drop` is insufficient.

The grouped candidate avoids installing typed `on_drop` receivers. Each
container instead handles the ordinary bubbling left-button release only when
it owns the live pointer gesture. A private marker belongs to the actual drag
payload; interaction state keeps a weak marker reference, and the preview does
not retain the payload. Retiring the payload invalidates ownership even if a
preview survives temporarily. A foreign or nested container returns without
consuming the drag, allowing the source container to handle it.

The release listener already exists before a gesture begins, so a drag does
not need an intervening repaint to install its receiver. An accepted release
clears the gesture and retires its owned drag before calling the application.
Existing capture/deferred cleanup handles outside or interrupted releases,
with the gesture serial preventing cleanup from cancelling a later gesture.

This is Component composition over the published APIs. It changes neither Base
nor the locked GPUI dependencies, and it does not make the separate GPUI fix an
assumed contract. Dispatch tests must prove nested targets, repeated local IDs,
immediate start/release without a repaint, and externally retired drag payloads.

## Scrolling and lifecycle

Long sortable lists need a known viewport and exactly one scroll owner.
The candidate composes `gpui_base::AutoScroll`; it does not add another timer
or velocity algorithm.

`Sortable::scroll_handle(&ScrollHandle)` binds an existing scrollable ancestor.
The application retains the handle and attaches it with `track_scroll` to a
constrained, vertically scrolling viewport. Sortable does not create a new
scroll area. The handle's measured `bounds()`, intersected with the list's
current content mask, supplies the viewport; full list content bounds are not
used as the viewport. The handle must belong to an actual ancestor of that
Sortable, rather than an unrelated scroll area.

When the surrounding page uses ScrollBounce, the Story composes the inner
viewport with the existing public ScrollBounce as well. It shares the same
explicit handle across ScrollBounce, track_scroll, Sortable, and the scrollbar,
so the inner viewport can claim its own wheel input. The paired public guides
show this composition.

After keyboard cancellation, a one-shot reveal follows the actual focused row
inside the nearest Sortable owner. Focus moving outside leaves the viewport
alone. The owning handle's blur callback cancels immediately and defers one
window refresh so nested cancellation is painted after GPUI's focus-listener
phase; that deferred callback does not mutate any gesture.

Each source list explicitly selects one owner. Outer and inner Sortables can
share an ancestor handle, or an inner list can choose its own viewport.
Only the list owning the live source gesture drives scrolling. A child and
its ancestor must not both auto-scroll the same gesture.

While a valid drag is held near a visible viewport edge, scroll the selected
owner and recompute the candidate from current row geometry, including when
the pointer is stationary. Clamp at the collection boundaries and stop the
task once the selected edge cannot scroll farther. Moving into the middle or
outside the visible source list stops scrolling; returning to an edge can
restart it during the same held drag.

Drop, Escape, outside cancellation, loss of the source, disabling, window
close, unmount and external payload retirement stop scrolling. Retain the
task on the interaction owner; do not detach recurring work. The task must
not keep an unmounted element or closed window alive. An idle list schedules
no recurring work.

The Story uses twelve notification rows and three groups of six rows in
separate constrained viewports, with working row controls and explicit
handles. With a configured handle, keyboard Up/Down reveals the chosen
insertion edge through a one-shot viewport adjustment; it starts no recurring
task. Continuous edge auto-scroll is a pointer interaction. Virtualization is
a later design: do not render
collection-scale datasets through an unbounded `items` builder or imply that
this settings-list component replaces List or DataTable.

## Implementation sequence

### 1. Controlled interaction prototype

The candidate adds the Component module and an owner-controlled Story example.
It implements flat vertical ordering, stable IDs, handles, midpoint targeting,
one insertion line, keyboard commit/cancel, disabled state and focus retention.
The example includes working switches and buttons and can deliberately ignore
move requests. External interaction tests exercise the actual component and
owner-visible outcomes.

This flat-list foundation was qualified through the canonical Component and
Kit integration targets before extending the behavior.

### 2. Grouped composition

The candidate adds scoped release handling, the shared `can_move` predicate,
a grouped Story and grouped UI integration regressions. Qualify whole-group and
within-group moves, sibling isolation, keyboard/focus behavior, policy changes,
ignored requests and payload retirement through both GPUI backends.

The grouping boundary excludes cross-list transfers, virtualization and
unqualified arbitrary-depth trees. The next step adds explicit scrolling.

### 3. Scrolling qualification

The candidate adds explicit scrolling integration using AutoScroll and the
ancestor's measured viewport. Qualify a bounded long list and groups while the
pointer crosses child controls and scroll edges, including a stationary
pointer, clipped viewports, scroll limits and cancellation/unmount paths.

Grouping plus scrolling completes the intended reusable settings interaction.
Application-specific hierarchy policy and persistence remain with the owner.

### 4. Downstream integration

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
  and lifecycle state, including the owned auto-scroll task.
- `crates/component/src/sortable/model.rs`: placement and geometry logic with
  focused behavior tests.
- `crates/component/src/sortable/scroll.rs`: clipped viewport measurements,
  live offset correction, scroll limits and keyboard/focus reveal.
- `crates/component/src/lib.rs`: module export. Existing Button activation and
  contextual event handling require no new global action registration.
- `crates/story/src/stories/sortable_story.rs`,
  `crates/story/src/stories/mod.rs`, and `crates/story/src/gallery.rs`: gallery
  example and registration.
- `crates/kit/tests/integration/sortable.rs`,
  `crates/kit/tests/integration/sortable_grouped.rs`,
  `crates/kit/tests/integration/sortable_scroll.rs` and their `main.rs`
  registration: external-style flat, grouped, policy and scrolling interaction
  coverage.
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
| Grouping | Whole-group and child moves remain distinct; a parent's drag works over nested child content; denied cross-scope moves have no indicator or callback; repeated local IDs stay isolated; immediate start/release needs no repaint; retired payloads cannot commit; exactly one successful owner callback |
| Move policy | Pointer feedback and keyboard destinations follow the same predicate; denied moves do not commit; current policy is rechecked at commit; allowed moves remain reachable |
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
component change. The candidate's flat, grouped, policy and scrolling behavior
is covered by headless tests through both pinned backends. Scrolling coverage
includes stationary-pointer targeting, clipped viewports, one scroll owner,
an offset change before release, cancellation and focus recovery.
The Windows Story checks at code revision `10760e6` additionally cover real
pointer/wheel/keyboard interaction, native Invoke/Toggle, focus and status
inspection, grouped moves, compact Large-text layout, and light/dark feedback
through both backends. The linked native report binds those observations to
binary hashes and records 28 focused Sortable tests per backend.

The Intel macOS Story checks at source revision `3e853367` use the same
implementation. Both pinned backends passed 28 focused tests, integration-target
Clippy, native builds, and the scoped real-window cases recorded in the Mac
report. Those cases cover flat and grouped pointer moves, pixel wheel input,
stationary edge scrolling, accepted/ignored requests, policy rejection,
keyboard and native Press activation, focus reveal and cancellation, and
compact Large-text light/dark presentation. The report distinguishes a
non-reproduced posted-release anomaly from successful later observations and
records normal exit for all three isolated Story runs.

VoiceOver was started and restored off, but its spoken output could not be
verified through the available export interfaces. Accessibility-tree inspection
does not establish live announcement timing or complete accessibility support.
Native Linux, Apple Silicon, other display scales, and actual Fetcher acceptance
remain separate qualification work.

The eventual PR must list every public API addition and its purpose, credit the
earlier proposal, include representative evidence, and state its completed scope
and remaining limits. Maintainer acceptance is not assumed.

## Decisions to settle in the prototype

1. Qualify the controlled API through the Story consumer and current maintainer
   feedback, using the prior review as precedent.
2. Review the `can_move` predicate and nested composition through ordinary
   consumers without adding a collection-owning tree model.
3. Qualify the explicit ancestor scroll-handle connection, stationary-pointer
   retargeting, clipping and cleanup through both GPUI backends.
4. Complete native grouped interaction and accessibility qualification before
   replacing application-specific interaction code.
