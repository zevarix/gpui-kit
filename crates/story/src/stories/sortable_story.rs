use gpui_kit::component::{
    ActiveTheme, StyledExt,
    button::Button,
    h_flex,
    live_region::LiveRegion,
    sortable::{Sortable, SortableItem, SortableMove, SortablePlacement},
    switch::Switch,
    v_flex,
};
use gpui_kit::*;

use crate::section;

struct Channel {
    id: &'static str,
    label: SharedString,
    enabled: bool,
    inspections: usize,
}

fn channels() -> Vec<Channel> {
    [
        ("desktop", "Desktop alerts"),
        ("email", "Email digest"),
        ("mobile", "Mobile push"),
        ("feed", "Activity feed"),
    ]
    .into_iter()
    .map(|(id, label)| Channel {
        id,
        label: label.into(),
        enabled: true,
        inspections: 0,
    })
    .collect()
}

pub struct SortableStory {
    focus_handle: FocusHandle,
    channels: Vec<Channel>,
    apply_moves: bool,
    reorder_enabled: bool,
    mobile_movable: bool,
    requests: usize,
    order: SharedString,
    last_move: SharedString,
    inspected: SharedString,
}

impl super::Story for SortableStory {
    fn title() -> &'static str {
        "Sortable"
    }

    fn description() -> &'static str {
        "Reorder a short list with a handle or keyboard while keeping row controls usable."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl SortableStory {
    pub fn view(_: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let mut story = Self {
                focus_handle: cx.focus_handle(),
                channels: channels(),
                apply_moves: true,
                reorder_enabled: true,
                mobile_movable: true,
                requests: 0,
                order: SharedString::default(),
                last_move: "No move requested".into(),
                inspected: "Use Inspect on any row".into(),
            };
            story.update_order();
            story
        })
    }

    fn update_order(&mut self) {
        self.order = self
            .channels
            .iter()
            .map(|channel| channel.label.as_ref())
            .collect::<Vec<_>>()
            .join(" → ")
            .into();
    }

    fn request_reorder(&mut self, movement: &SortableMove, _: &mut Window, cx: &mut Context<Self>) {
        let source = self
            .channels
            .iter()
            .position(|channel| ElementId::from(channel.id) == *movement.item());
        let target = self
            .channels
            .iter()
            .position(|channel| ElementId::from(channel.id) == *movement.target());
        let (Some(source), Some(target)) = (source, target) else {
            self.last_move = "The requested item is no longer available".into();
            cx.notify();
            return;
        };
        if source == target {
            return;
        }
        self.requests += 1;
        let placement = match movement.placement() {
            SortablePlacement::Before => "before",
            SortablePlacement::After => "after",
        };
        let decision = if self.apply_moves {
            "Applied"
        } else {
            "Ignored"
        };
        self.last_move = format!(
            "{decision}: {} {placement} {} (request {})",
            self.channels[source].label, self.channels[target].label, self.requests
        )
        .into();
        if self.apply_moves {
            let gap = target + usize::from(movement.placement() == SortablePlacement::After);
            let insertion = gap - usize::from(source < gap);
            let channel = self.channels.remove(source);
            self.channels.insert(insertion, channel);
            self.update_order();
        }
        cx.notify();
    }
}

impl Focusable for SortableStory {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SortableStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_4()
            .child(
                section("Notification channels")
                    .description("Drag a handle, or activate it with a click, Space or Enter. Use Up or Down, then activate again to move. Escape cancels; Tab continues.")
                    .v_flex()
                    .w_full()
                    .gap_4()
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_4()
                            .child(Switch::new("apply-moves").label("Apply moves").checked(self.apply_moves)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.apply_moves = *checked;
                                    cx.notify();
                                })))
                            .child(Switch::new("enable-reordering").label("Enable reordering").checked(self.reorder_enabled)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.reorder_enabled = *checked;
                                    cx.notify();
                                })))
                            .child(Switch::new("move-mobile").label("Allow moving Mobile push").checked(self.mobile_movable)
                                .on_change(cx.listener(|this, checked, _, cx| {
                                    this.mobile_movable = *checked;
                                    cx.notify();
                                }))),
                    )
                    .child(
                        Sortable::new("notification-channels")
                            .w_full()
                            .disabled(!self.reorder_enabled)
                            .items(self.channels.iter().map(|channel| {
                                let id = channel.id;
                                SortableItem::new(id)
                                    .accessibility_label(channel.label.clone())
                                    .disabled(id == "mobile" && !self.mobile_movable)
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap_3()
                                            .child(div().flex_1().min_w_0().child(channel.label.clone()))
                                            .child(Switch::new("enabled").label("Enabled")
                                                .accessibility_label(format!("Enable {}", channel.label))
                                                .checked(channel.enabled)
                                                .on_change(cx.listener(move |this, checked, _, cx| {
                                                    if let Some(channel) = this.channels.iter_mut().find(|channel| channel.id == id) {
                                                        channel.enabled = *checked;
                                                        cx.notify();
                                                    }
                                                })))
                                            .child(Button::new("inspect").label("Inspect")
                                                .accessibility_label(format!("Inspect {}", channel.label))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if let Some(channel) = this.channels.iter_mut().find(|channel| channel.id == id) {
                                                        channel.inspections += 1;
                                                        this.inspected = format!("Inspected {} ({})", channel.label, channel.inspections).into();
                                                        cx.notify();
                                                    }
                                                }))),
                                    )
                            }))
                            .on_reorder(cx.listener(Self::request_reorder)),
                    )
                    .child(
                        v_flex()
                            .gap_2()
                            .child(div().text_sm().child("Current order"))
                            .child(self.order.clone())
                            .child(LiveRegion::new("owner-result", self.last_move.clone()).text_sm())
                            .child(div().text_sm().text_color(cx.theme().muted_foreground).child(self.inspected.clone())),
                    )
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_2()
                            .child(Button::new("reverse-order").label("Reverse order")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.channels.reverse();
                                    this.update_order();
                                    this.last_move = "Order reversed".into();
                                    cx.notify();
                                })))
                            .child(Button::new("reset-example").label("Reset example")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.channels = channels();
                                    this.apply_moves = true;
                                    this.reorder_enabled = true;
                                    this.mobile_movable = true;
                                    this.requests = 0;
                                    this.update_order();
                                    this.last_move = "No move requested".into();
                                    this.inspected = "Use Inspect on any row".into();
                                    cx.notify();
                                }))),
                    )
                    .child(div().text_sm().text_color(cx.theme().muted_foreground)
                        .child("Turn off Apply moves to keep the current order after a request. Disabling a handle still allows other rows to move past it.")),
            )
            .child(div().text_sm().text_color(cx.theme().muted_foreground)
                .child("Prototype for short, flat vertical lists. Nested lists, cross-list transfers, edge auto-scroll and virtualization are not supported."))
    }
}
