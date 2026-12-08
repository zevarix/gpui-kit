use std::{
    collections::HashMap,
    rc::{Rc, Weak},
};

use gpui::{App, Context, ElementId, FocusHandle, SharedString, Subscription, Window};

use super::{
    MovePredicate, SortableMove,
    model::{Direction, Gesture, Input, ItemIdentity},
};

struct Handle {
    focus: FocusHandle,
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
        if self.gesture.take().is_some() {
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
                let blur = cx.on_blur(&focus, window, move |state, _, cx| {
                    if state
                        .gesture
                        .as_ref()
                        .is_some_and(|gesture| gesture.source == id)
                    {
                        // Tab may be handled by Root before a bubbling key
                        // listener. Actual focus departure is authoritative.
                        state.cancel(cx);
                    }
                });
                self.handles
                    .insert(item.id.clone(), Handle { focus, _blur: blur });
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

    pub fn step(&mut self, direction: Direction, cx: &mut Context<Self>) {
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
        let gesture = self.gesture.take()?;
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
        if self.gesture.take().is_some() {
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
