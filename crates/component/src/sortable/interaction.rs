use std::collections::HashMap;

use gpui::{Context, ElementId, FocusHandle, SharedString, Subscription, Window};

use super::{
    SortableMove,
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
        }
    }

    /// Reconcile only when controlled inputs change. Unchanged renders do not
    /// notify; focus recovery is deferred and the owner still controls order.
    pub fn reconcile(
        &mut self,
        items: Vec<ItemIdentity>,
        enabled: bool,
        valid_ids: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if items == self.items && enabled == self.enabled && valid_ids == self.valid_ids {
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

    pub fn begin(
        &mut self,
        source: &ElementId,
        label: SharedString,
        input: Input,
        cx: &mut Context<Self>,
    ) {
        if !self.enabled || !self.valid_ids {
            return;
        }
        let Some(index) = self
            .items
            .iter()
            .position(|item| &item.id == source && !item.disabled)
        else {
            return;
        };

        self.serial = self.serial.wrapping_add(1);
        self.source_label = label;
        self.gesture = Some(Gesture {
            source: source.clone(),
            input,
            gap: (input == Input::Keyboard).then_some(index),
        });
        self.announce_position();
        cx.notify();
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
        self.announce_position();
        cx.notify();
    }

    pub fn step(&mut self, direction: Direction, cx: &mut Context<Self>) {
        let changed = self
            .gesture
            .as_mut()
            .filter(|gesture| gesture.input == Input::Keyboard)
            .is_some_and(|gesture| gesture.step(direction, &self.items));
        if changed {
            self.announce_position();
            cx.notify();
        }
    }

    pub fn indicator_gap(&self) -> Option<usize> {
        let gesture = self.gesture.as_ref()?;
        gesture.request(&self.items)?;
        gesture.gap
    }

    pub fn finish(&mut self, cx: &mut Context<Self>) -> Option<SortableMove> {
        let gesture = self.gesture.take()?;
        self.serial = self.serial.wrapping_add(1);
        let request = (self.enabled && self.valid_ids)
            .then(|| gesture.request(&self.items))
            .flatten();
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
            self.serial = self.serial.wrapping_add(1);
            self.announcement = "Reordering cancelled.".into();
            cx.notify();
        }
    }

    fn announce_position(&mut self) {
        let Some(gesture) = &self.gesture else {
            return;
        };
        self.announcement = match gesture.destination(&self.items) {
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
        };
    }
}
