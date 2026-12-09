# sortable: Add controlled vertical reordering

Closes #4508

## Description

Applications need to reorder rows and groups while retaining control of their collections and persistence. This adds `Sortable`, a controlled vertical reordering component with dedicated handles, pointer feedback, keyboard interaction, move policies, and edge scrolling through an explicitly supplied ancestor scroll handle.

The application supplies stable identities and the current order, then accepts or ignores `SortableMove` requests. Nested containers support whole-group moves and child reordering within a group. Cross-list transfers, virtualization, and arbitrary tree reparenting are outside this change.

Includes focused tests, a working Story, and English/Chinese component documentation. The implementation composes existing GPUI/Base facilities in Component. Existing public APIs, Base, Shell, and dependencies are unchanged.

This is an AI-assisted contribution.

Candidate: `4be8bc324007e579ed6d8f8aac2b151cbd951110`  
Base: `67b36e114e8c0a9b84f30719ade0d307207598a5`

## Screenshot

These are historical Intel Mac Story captures from tested source `4c0c3269`, archived with the [Mac and Windows native qualification](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md). The Sortable implementation and Story are byte-identical in the clean candidate; these images are not new captures of `4be8bc32`.

| Flat edge drag | Whole-group edge drag |
| --- | --- |
| ![Flat Sortable edge drag](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/mac-native/pre-024-flat-held-at-bottom-window.png?raw=true) | ![Whole-group Sortable edge drag](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/qa/base-wheel/20261208/mac-native/pre-039-group-held-at-bottom-window.png?raw=true) |

## Public API

### `gpui-component`

Adds `pub mod sortable`, containing the following public types. All struct fields are private.

| Signature | Purpose |
| --- | --- |
| `pub struct Sortable` | Controlled vertical container with dedicated reorder handles. |
| `pub struct SortableItem` | Row content with stable identity, a reorder label, and handle availability. |
| `pub struct SortableMove` | Requested move expressed using stable source and target identities. |
| `pub enum SortablePlacement` | Placement relative to the target. |
| `SortablePlacement::Before` | Places the moved item immediately before its target. |
| `SortablePlacement::After` | Places the moved item immediately after its target. |

**`Sortable` constructors and builders**

| Signature | Purpose |
| --- | --- |
| `Sortable::new(id: impl Into<ElementId>) -> Self` | Creates a container with stable identity. |
| `Sortable::item(self, item: SortableItem) -> Self` | Appends one row in its application-supplied position. |
| `Sortable::items(self, items: impl IntoIterator<Item = SortableItem>) -> Self` | Appends rows in their application-supplied order. |
| `Sortable::disabled(self, disabled: bool) -> Self` | Disables reorder handles while preserving row controls. |
| `Sortable::can_move(self, predicate: impl Fn(&SortableMove, &App) -> bool + 'static) -> Self` | Filters destinations using a side-effect-free policy, checked again before committing a request. |
| `Sortable::scroll_handle(self, handle: &ScrollHandle) -> Self` | Binds an existing ancestor for edge scrolling and focus/destination reveal. |
| `Sortable::on_reorder(self, callback: impl Fn(&SortableMove, &mut Window, &mut App) + 'static) -> Self` | Receives committed non-no-op requests after the pending gesture is cleared; the application may apply or ignore them. |

**`SortableItem` constructors and builders**

| Signature | Purpose |
| --- | --- |
| `SortableItem::new(id: impl Into<ElementId>) -> Self` | Creates a row whose identity remains stable through reordering. |
| `SortableItem::accessibility_label(self, label: impl Into<SharedString>) -> Self` | Names the item for its handle, preview, and announcements. |
| `SortableItem::disabled(self, disabled: bool) -> Self` | Prevents this row from starting a move; other rows may still move past it. |

**`SortableMove` readers**

| Signature | Purpose |
| --- | --- |
| `SortableMove::item(&self) -> &ElementId` | Returns the item being moved. |
| `SortableMove::target(&self) -> &ElementId` | Returns the target beside which it should be placed. |
| `SortableMove::placement(&self) -> SortablePlacement` | Returns the requested side of the target. |

**Trait implementations**

| Implementation | Purpose |
| --- | --- |
| `impl RenderOnce for Sortable` — `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` | Renders current properties while retaining only private interaction state. |
| `impl IntoElement for Sortable` — derived; `fn into_element(self) -> Self::Element` | Makes the container usable in a GPUI element tree. |
| `impl Styled for Sortable` — `fn style(&mut self) -> &mut StyleRefinement` | Enables standard fluent container styling. |
| `impl ParentElement for SortableItem` — `fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>)` | Enables `.child(...)` and `.children(...)` row-content composition. |
| `SortableMove: Clone + Debug + Eq + PartialEq` | Supports retaining, inspecting, and comparing requests. |
| `SortablePlacement: Clone + Copy + Debug + Eq + PartialEq` | Provides a comparable, copyable placement value. |

### `gpui-kit`

The component is reachable through the existing `component` re-export:

```rust
use gpui_kit::component::sortable::{
    Sortable, SortableItem, SortableMove, SortablePlacement,
};
```

No new Kit facade declaration or feature is added.

### `gpui-component-story` — unpublished example crate

Adds the public `SortableStory` export through `pub use sortable_story::SortableStory` and the crate's existing Story re-exports.

| Signature | Purpose |
| --- | --- |
| `pub struct SortableStory` | Demonstrates flat/grouped moves, policies, accepted/ignored requests, scrolling, and independent row controls. |
| `SortableStory::view(_: &mut Window, cx: &mut App) -> Entity<Self>` | Creates the example and its application-owned collections. |
| `impl Story for SortableStory` — `fn title() -> &'static str` | Supplies the gallery title. |
| `impl Story for SortableStory` — `fn description() -> &'static str` | Describes the demonstrated interactions. |
| `impl Story for SortableStory` — `fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render>` | Constructs the example through the gallery interface. |
| `impl Focusable for SortableStory` — `fn focus_handle(&self, _: &App) -> FocusHandle` | Supplies the retained Story focus handle. |
| `impl Render for SortableStory` — `fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement` | Renders the example and application-owned result feedback. |

## How to Test

### Exact clean candidate

Run from `4be8bc324007e579ed6d8f8aac2b151cbd951110`. Repeat the focused commands with `gpui-fast` in place of `gpui-pre`:

```sh
cargo test -p gpui-component --lib \
  --no-default-features --features gpui-pre,test-support \
  --locked sortable:: -- --test-threads=1

cargo test -p gpui-kit --test integration \
  --no-default-features --features gpui-pre,component,assets,test-support \
  --locked sortable -- --test-threads=1

cargo clippy -p gpui-kit --test integration \
  --no-default-features --features gpui-pre,component,assets,test-support \
  --locked -- -D warnings

cargo clippy -p gpui-component --lib \
  --no-default-features --features gpui-pre,test-support \
  --locked -- -D warnings
```

Build the native Story configurations:

```sh
cargo build -p gpui-component-story -p gpui-kit-assets \
  --no-default-features --features rust-embed/debug-embed --locked

cargo build -p gpui-component-story -p gpui-kit-assets \
  --no-default-features \
  --features rust-embed/debug-embed,gpui-component-story/gpui-fast --locked
```

Exact-candidate results on Intel macOS 15.8.3 (Rust 1.100.1) and Windows x86_64 (Rust 1.100.0), using GPUI Pre 0.3.16 and GPUI Fast 0.1.22:

| Check | Mac Pre | Mac Fast | Windows Pre | Windows Fast |
| --- | --- | --- | --- | --- |
| Component library Sortable tests | 4 passed | 4 passed | 4 passed | 4 passed |
| Kit integration Sortable tests | 28 passed | 28 passed | 28 passed | 28 passed |
| Integration and production Component Clippy, warnings denied | Passed | Passed | Passed | Passed |
| Native Story build | Passed | Passed | Passed | Passed |

Scoped Rust formatting and exact-range whitespace checks passed. These are filtered tests, not a whole-workspace run. Actual commands used the platform's toolchain above, `--locked`, `-j 2`, and `--nocapture` for the tests. Each worktree used a unique pass-through `RUSTC_WORKSPACE_WRAPPER` to isolate workspace artifacts while reusing dependency caches. Mac also used `CARGO_INCREMENTAL=0` and zero debug-info overrides for the dev/test profiles; Windows retained its repository profile.

The build commands above embed SVG assets; repository themes were copied alongside each retained executable. Mac builds emitted nonfatal `rust-objcopy`/LLVM loading warnings and an unused optional dependency warning in the unchanged assets manifest. All listed commands exited 0; warning-free build logs are not claimed.

Independent source/scope review found no actionable findings at this exact commit. Fresh native work on `4be8bc32` is limited to builds; running and interacting with its Story remains unchecked below.

### Historical native evidence and limits

The native report linked above binds both Mac and Windows runs to combined source `4c0c3269c40626be283f8c1a053d2c2325621484`, with both pinned backends. Its Sortable observations cover flat/group edge drags, keyboard commit and cancellation, nested focus and row reveal, compact dark presentation with Large text, and normal application close. Its earlier evidence retains its separate source identity.

The clean extraction copies the Component implementation, Story, focused test bodies, and public documentation unchanged from that source ref. These historical observations do not establish native execution of the new clean candidate.

No current performance check or audible screen-reader verification is claimed. The public documentation distinguishes semantic Button/LiveRegion support from platform-dependent accessibility action delivery and speech.

## Checklist

- [x] I have read the [CONTRIBUTING](../CONTRIBUTING.md) document.
- [ ] Reviewed the changes in this PR and confirmed AI generated code (If any) is accurate.
- [ ] Passed `cargo run` for story tests related to the changes.
- [ ] Tested macOS, Windows and Linux platforms performance (if the change is platform-specific)

