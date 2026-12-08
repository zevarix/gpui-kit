use std::{
    collections::HashMap,
    rc::{Rc, Weak},
};

use gpui::{App, Context, ElementId, FocusHandle, SharedString, Subscription, Window};
use gpui_base::AutoScroll;

use super::{
    MovePredicate, SortableMove,
    model::{Direction, Gesture, Input, ItemIdentity},
    scroll::Geometry,
};

struct Handle {
    focus: FocusHandle,
    content_focus: FocusHandle,
    _blur: Subscription,
}

pub(super) struct Interaction {
    pub container_focus: FocusHandle,
    pub gesture: Option<Gesture>,
    pub announcement: SharedString,
    pub serial: u64,
    items: Vec<ItemIdentity>,
    handles: HashMap<ElementId, Handle>,
    enabled: bool,
    valid_ids: bool,
    source_label: SharedString,
    pointer_drag: Weak<()>,
    can_move: Option<MovePredicate>,
    geometry: Weak<Geometry>,
    auto_scroll: AutoScroll,
    reveal_focus: bool,
}

impl Interaction {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            container_focus: cx.focus_handle().tab_stop(false),
            gesture: None,
            announcement: SharedString::default(),
            serial: 0,
            items: Vec::new(),
            handles: HashMap::new(),
            enabled: false,
            valid_ids: true,
            source_label: SharedString::default(),
            pointer_drag: Weak::new(),
            can_move: None,
            geometry: Weak::new(),
            auto_scroll: AutoScroll::default(),
            reveal_focus: false,
        }
    }

    /// Reconcile only when controlled inputs change. Unchanged renders do not
    /// notify; focus recovery is deferred and the owner still controls order.
    pub fn reconcile(
        &mut self,
        items: Vec<ItemIdentity>,
        enabled: bool,
        valid_ids: bool,
        can_move: Option<MovePredicate>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.cancel_expired_drag(cx);
        self.can_move = can_move;
        if items == self.items && enabled == self.enabled && valid_ids == self.valid_ids {
            // The policy can change while order and availability remain the
            // same. Refresh its feedback without cancelling a valid gesture.
            if self.announce_position(cx) {
                cx.notify();
            }
            return;
        }

        let removed_focus = self.handles.iter().find_map(|(id, handle)| {
            let remains_focusable =
                enabled && valid_ids && items.iter().any(|item| &item.id == id && !item.disabled);
            (!remains_focusable && handle.focus.is_focused(window)).then(|| {
                let index = self
                    .items
                    .iter()
                    .position(|item| &item.id == id)
                    .unwrap_or(0);
                (handle.focus.clone(), index)
            })
        });

        // An order/identity/disabled transition invalidates the whole gesture,
        // rather than applying a stale visible index to a new occupant.
        self.auto_scroll.stop();
        if self.gesture.take().is_some() {
            self.reveal_focus = true;
            self.pointer_drag = Weak::new();
            self.serial = self.serial.wrapping_add(1);
            self.announcement = "Reordering cancelled.".into();
            // Invalidate a separately retained drag preview as well.
            cx.notify();
        }
        if !valid_ids && self.valid_ids {
            tracing::warn!("Sortable item IDs must be unique; reordering is disabled");
        }

        self.items = items;
        self.enabled = enabled;
        self.valid_ids = valid_ids;
        self.handles
            .retain(|id, _| valid_ids && self.items.iter().any(|item| &item.id == id));
        if valid_ids {
            for item in &self.items {
                if self.handles.contains_key(&item.id) {
                    continue;
                }
                let focus = cx.focus_handle();
                let id = item.id.clone();
                let blur = cx.on_blur(&focus, window, move |state, window, cx| {
                    if state
                        .gesture
                        .as_ref()
                        .is_some_and(|gesture| gesture.source == id)
                    {
                        // Tab may be handled by Root before a raw key
                        // listener. Actual focus departure is authoritative.
                        state.cancel(cx);
                        // Blur runs after painting, when notification cannot
                        // request a frame. Refresh after drawing so cancelled
                        // feedback and the pending focus reveal are rendered.
                        window.defer(cx, |window, _| window.refresh());
                    }
                });
                self.handles.insert(
                    item.id.clone(),
                    Handle {
                        focus,
                        content_focus: cx.focus_handle().tab_stop(false),
                        _blur: blur,
                    },
                );
            }
        }

        if let Some((previous, index)) = removed_focus {
            let next = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| enabled && valid_ids && !item.disabled)
                .min_by_key(|(candidate, _)| candidate.abs_diff(index))
                .and_then(|(_, item)| self.handles.get(&item.id))
                .map(|handle| handle.focus.clone())
                .unwrap_or_else(|| self.container_focus.clone());
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if owner.upgrade().is_some()
                    && (previous.is_focused(window) || window.focused(cx).is_none())
                {
                    next.focus(window, cx);
                }
            });
        }
    }

    pub fn focus(&self, item: &ElementId) -> Option<FocusHandle> {
        self.handles.get(item).map(|handle| handle.focus.clone())
    }

    pub fn content_focus(&self, item: &ElementId) -> Option<FocusHandle> {
        self.handles
            .get(item)
            .map(|handle| handle.content_focus.clone())
    }

    pub fn set_geometry(&mut self, geometry: &Rc<Geometry>) {
        self.geometry = Rc::downgrade(geometry);
        if geometry.scroll_handle.is_none() {
            self.auto_scroll.stop();
        }
    }

    pub fn take_focus_reveal(&mut self) -> Option<u64> {
        std::mem::take(&mut self.reveal_focus).then_some(self.serial)
    }

    pub fn focus_reveal_target(
        &self,
        serial: u64,
        window: &Window,
        cx: &App,
    ) -> Option<FocusHandle> {
        if self.serial != serial || self.gesture.is_some() {
            return None;
        }
        // Follow the actual focus target after Tab, instead of restoring the
        // departed source. Focus outside this container belongs to its owner.
        let focus = window.focused(cx)?;
        self.container_focus
            .contains(&focus, window)
            .then_some(focus)
    }

    pub fn reveal_focused_row(&self, window: &mut Window, cx: &App) {
        // A newer gesture owns its destination, even if an ancestor requested
        // this reveal while focus was entering the nested container.
        if self.gesture.is_some() {
            return;
        }
        let index = self.items.iter().position(|item| {
            self.handles.get(&item.id).is_some_and(|handle| {
                handle.focus.is_focused(window) || handle.content_focus.contains_focused(window, cx)
            })
        });
        if let Some(index) = index {
            if self
                .geometry
                .upgrade()
                .is_some_and(|geometry| geometry.reveal_row(index))
            {
                window.refresh();
            }
        }
    }

    /// Runs on pointer movement and after row measurement. Re-evaluating here
    /// also accounts for layout changes while the pointer is stationary.
    pub fn update_pointer(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.cancel_expired_drag(cx);
        if !self.owns_pointer_drag() {
            self.auto_scroll.stop();
            return;
        }
        if !window.is_window_active() {
            self.cancel(cx);
            return;
        }
        let Some(geometry) = self.geometry.upgrade() else {
            self.cancel(cx);
            return;
        };
        let position = window.mouse_position();
        self.pointer_target(geometry.gap(position), cx);
        let delta = geometry.scroll_delta(position);
        if delta.is_none() {
            self.auto_scroll.stop();
            return;
        }
        self.auto_scroll.last_drag_position = Some(position);
        let window = window.window_handle();
        self.auto_scroll.set(delta, cx, move |_, state, cx| {
            state.cancel_expired_drag(cx);
            if !state.owns_pointer_drag() {
                state.auto_scroll.stop();
                return;
            }
            let Some(geometry) = state.geometry.upgrade() else {
                state.cancel(cx);
                return;
            };
            // The callback already holds Interaction's entity lease. Read and
            // update the window here, then mutate Interaction after it returns.
            let result = window.update(cx, |_, window, _| {
                if !window.is_window_active() {
                    return None;
                }
                let position = window.mouse_position();
                let delta = geometry.scroll_delta(position);
                if let Some(delta) = delta {
                    if geometry.scroll_by(delta) {
                        window.refresh();
                    }
                }
                Some((geometry.gap(position), geometry.scroll_delta(position)))
            });
            match result {
                Ok(Some((gap, delta))) => {
                    state.pointer_target(gap, cx);
                    if delta.is_none() {
                        state.auto_scroll.stop();
                    }
                }
                Ok(None) | Err(_) => state.cancel(cx),
            }
        });
    }

    pub fn owns_pointer_drag(&self) -> bool {
        self.gesture
            .as_ref()
            .is_some_and(|gesture| gesture.input == Input::Pointer)
            && self.pointer_drag.strong_count() != 0
    }

    pub fn cancel_expired_drag(&mut self, cx: &mut Context<Self>) {
        if self
            .gesture
            .as_ref()
            .is_some_and(|gesture| gesture.input == Input::Pointer)
            && !self.owns_pointer_drag()
        {
            self.cancel(cx);
        }
    }

    pub fn begin_pointer(
        &mut self,
        source: &ElementId,
        label: SharedString,
        lifetime: &Rc<()>,
        cx: &mut Context<Self>,
    ) {
        if self.begin(source, label, Input::Pointer, cx) {
            self.pointer_drag = Rc::downgrade(lifetime);
        }
    }

    pub fn begin(
        &mut self,
        source: &ElementId,
        label: SharedString,
        input: Input,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.enabled || !self.valid_ids {
            return false;
        }
        let Some(index) = self
            .items
            .iter()
            .position(|item| &item.id == source && !item.disabled)
        else {
            return false;
        };

        self.serial = self.serial.wrapping_add(1);
        self.auto_scroll.stop();
        self.reveal_focus = false;
        self.pointer_drag = Weak::new();
        self.source_label = label;
        self.gesture = Some(Gesture {
            source: source.clone(),
            input,
            gap: (input == Input::Keyboard).then_some(index),
        });
        self.announce_position(cx);
        cx.notify();
        true
    }

    pub fn pointer_target(&mut self, gap: Option<usize>, cx: &mut Context<Self>) {
        let Some(gesture) = self
            .gesture
            .as_mut()
            .filter(|gesture| gesture.input == Input::Pointer)
        else {
            return;
        };
        if gesture.gap == gap {
            return;
        }
        gesture.gap = gap;
        self.announce_position(cx);
        cx.notify();
    }

    pub fn step(&mut self, direction: Direction, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self
            .gesture
            .as_ref()
            .filter(|gesture| gesture.input == Input::Keyboard)
            .cloned()
        else {
            return;
        };
        while candidate.step(direction, &self.items) {
            if candidate
                .request(&self.items)
                .is_none_or(|request| self.allowed(&request, cx))
            {
                self.gesture = Some(candidate);
                self.announce_position(cx);
                if let Some(gap) = self.gesture.as_ref().and_then(|gesture| gesture.gap) {
                    if self
                        .geometry
                        .upgrade()
                        .is_some_and(|geometry| geometry.reveal_gap(gap))
                    {
                        window.refresh();
                    }
                }
                cx.notify();
                break;
            }
        }
    }

    pub fn indicator_gap(&self, cx: &App) -> Option<usize> {
        let gesture = self.gesture.as_ref()?;
        let request = gesture.request(&self.items)?;
        self.allowed(&request, cx).then_some(gesture.gap).flatten()
    }

    pub fn finish(&mut self, cx: &mut Context<Self>) -> Option<SortableMove> {
        self.auto_scroll.stop();
        let gesture = self.gesture.take()?;
        self.reveal_focus = true;
        self.pointer_drag = Weak::new();
        self.serial = self.serial.wrapping_add(1);
        let request = (self.enabled && self.valid_ids)
            .then(|| gesture.request(&self.items))
            .flatten()
            .filter(|request| self.allowed(request, cx));
        self.announcement = if request.is_some() {
            format!("Reorder requested for {}.", self.source_label).into()
        } else {
            "Order unchanged.".into()
        };
        cx.notify();
        request
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.auto_scroll.stop();
        if self.gesture.take().is_some() {
            self.reveal_focus = true;
            self.pointer_drag = Weak::new();
            self.serial = self.serial.wrapping_add(1);
            self.announcement = "Reordering cancelled.".into();
            cx.notify();
        }
    }

    fn allowed(&self, request: &SortableMove, cx: &App) -> bool {
        self.can_move
            .as_ref()
            .is_none_or(|predicate| predicate(request, cx))
    }

    fn announce_position(&mut self, cx: &App) -> bool {
        let Some(gesture) = &self.gesture else {
            return false;
        };
        let denied = gesture
            .request(&self.items)
            .is_some_and(|request| !self.allowed(&request, cx));
        let announcement: SharedString = if denied {
            format!("Cannot move {} to this position.", self.source_label).into()
        } else {
            match gesture.destination(&self.items) {
                Some(index) => {
                    let instructions = match gesture.input {
                        Input::Keyboard => "Use Up and Down, Enter to commit, or Escape to cancel.",
                        Input::Pointer => "Release to request this position, or Escape to cancel.",
                    };
                    format!(
                        "Reordering {}, position {} of {}. {}",
                        self.source_label,
                        index + 1,
                        self.items.len(),
                        instructions
                    )
                    .into()
                }
                None => format!("Reordering {}. Choose a position.", self.source_label).into(),
            }
        };
        if self.announcement == announcement {
            return false;
        }
        self.announcement = announcement;
        true
    }
}
