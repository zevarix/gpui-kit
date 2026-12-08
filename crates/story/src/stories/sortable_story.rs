use gpui_kit::base::ScrollBounce;
use gpui_kit::component::{
    ActiveTheme, StyledExt,
    button::Button,
    h_flex,
    live_region::LiveRegion,
    scroll::ScrollableElement as _,
    sortable::{Sortable, SortableItem, SortableMove, SortablePlacement},
    switch::Switch,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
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
        ("calendar", "Calendar reminders"),
        ("mentions", "Mentions"),
        ("replies", "Replies"),
        ("reviews", "Review requests"),
        ("releases", "Release updates"),
        ("security", "Security notices"),
        ("billing", "Billing notices"),
        ("summary", "Weekly summary"),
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

struct ChannelGroup {
    id: &'static str,
    label: SharedString,
    channels: Vec<Channel>,
}

fn channel_groups() -> Vec<ChannelGroup> {
    [
        ("personal", "Personal"),
        ("team", "Team"),
        ("project", "Project"),
    ]
    .into_iter()
    .map(|(id, label)| ChannelGroup {
        id,
        label: label.into(),
        // Local row IDs deliberately repeat across the group scopes.
        channels: channels().into_iter().take(6).collect(),
    })
    .collect()
}

fn desktop_first(movement: &SortableMove) -> bool {
    movement.item() != &ElementId::from("desktop")
        && (movement.target() != &ElementId::from("desktop")
            || movement.placement() == SortablePlacement::After)
}

pub struct SortableStory {
    focus_handle: FocusHandle,
    channel_scroll: ScrollHandle,
    group_scroll: ScrollHandle,
    channels: Vec<Channel>,
    groups: Vec<ChannelGroup>,
    apply_group_moves: bool,
    group_requests: usize,
    group_order: SharedString,
    last_group_move: SharedString,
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
        "Reorder lists and groups with handles or a keyboard. Hold a drag near the viewport edge to scroll."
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
                channel_scroll: ScrollHandle::default(),
                group_scroll: ScrollHandle::default(),
                channels: channels(),
                groups: channel_groups(),
                apply_group_moves: true,
                group_requests: 0,
                group_order: SharedString::default(),
                last_group_move: "No grouped move requested".into(),
                apply_moves: true,
                reorder_enabled: true,
                mobile_movable: true,
                requests: 0,
                order: SharedString::default(),
                last_move: "No move requested".into(),
                inspected: "Use Inspect on any row".into(),
            };
            story.update_order();
            story.update_group_order();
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
    fn update_group_order(&mut self) {
        self.group_order = self
            .groups
            .iter()
            .map(|group| {
                format!(
                    "{}: {}",
                    group.label,
                    group
                        .channels
                        .iter()
                        .map(|channel| channel.label.as_ref())
                        .collect::<Vec<_>>()
                        .join(" → ")
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
            .into();
    }

    fn request_group_reorder(
        &mut self,
        movement: &SortableMove,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self
            .groups
            .iter()
            .position(|group| ElementId::from(group.id) == *movement.item());
        let target = self
            .groups
            .iter()
            .position(|group| ElementId::from(group.id) == *movement.target());
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        if source == target {
            return;
        }

        self.group_requests += 1;
        let decision = if self.apply_group_moves {
            "Applied"
        } else {
            "Ignored"
        };
        let placement = match movement.placement() {
            SortablePlacement::Before => "before",
            SortablePlacement::After => "after",
        };
        self.last_group_move = format!(
            "{decision}: {} group {placement} {} (request {})",
            self.groups[source].label, self.groups[target].label, self.group_requests
        )
        .into();
        if self.apply_group_moves {
            let gap = target + usize::from(movement.placement() == SortablePlacement::After);
            let insertion = gap - usize::from(source < gap);
            let group = self.groups.remove(source);
            self.groups.insert(insertion, group);
            self.update_group_order();
        }
        cx.notify();
    }

    fn request_channel_reorder(
        &mut self,
        group_id: &'static str,
        movement: &SortableMove,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !desktop_first(movement) {
            return;
        }
        let Some(group) = self.groups.iter_mut().find(|group| group.id == group_id) else {
            return;
        };
        let source = group
            .channels
            .iter()
            .position(|channel| ElementId::from(channel.id) == *movement.item());
        let target = group
            .channels
            .iter()
            .position(|channel| ElementId::from(channel.id) == *movement.target());
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        if source == target {
            return;
        }

        self.group_requests += 1;
        let decision = if self.apply_group_moves {
            "Applied"
        } else {
            "Ignored"
        };
        let placement = match movement.placement() {
            SortablePlacement::Before => "before",
            SortablePlacement::After => "after",
        };
        self.last_group_move = format!(
            "{decision} in {}: {} {placement} {} (request {})",
            group.label,
            group.channels[source].label,
            group.channels[target].label,
            self.group_requests
        )
        .into();
        if self.apply_group_moves {
            let gap = target + usize::from(movement.placement() == SortablePlacement::After);
            let insertion = gap - usize::from(source < gap);
            let channel = group.channels.remove(source);
            group.channels.insert(insertion, channel);
            self.update_group_order();
        }
        cx.notify();
    }

    fn render_groups(&self, cx: &mut Context<Self>) -> impl IntoElement {
        section("Grouped channels")
            .description("Move a whole group or a channel within its group. Hold near the viewport edge to scroll. Desktop alerts stays first.")
            .v_flex()
            .w_full()
            .gap_4()
            .child(
                Switch::new("apply-group-moves")
                    .label("Apply grouped moves")
                    .checked(self.apply_group_moves)
                    .on_change(cx.listener(|this, checked, _, cx| {
                        this.apply_group_moves = *checked;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("group-viewport")
                    .relative()
                    .size_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.group_scroll)
                    .child(
                        Sortable::new("channel-groups")
                            .scroll_handle(&self.group_scroll)
                            .gap_4()
                            .items(self.groups.iter().map(|group| {
                                let group_id = group.id;
                                SortableItem::new(group_id)
                                    .accessibility_label(format!("{} group", group.label))
                                    .child(
                                        v_flex()
                                            .w_full()
                                            .min_w_0()
                                            .gap_2()
                                            .child(div().font_semibold().child(group.label.clone()))
                                            .child(
                                                Sortable::new("channels")
                                                    .scroll_handle(&self.group_scroll)
                                                    .can_move(|movement, _| desktop_first(movement))
                                                    .items(group.channels.iter().map(|channel| {
                                                        let channel_id = channel.id;
                                                        let name: SharedString =
                                                            format!("{}: {}", group.label, channel.label).into();
                                                        SortableItem::new(channel_id)
                                                            .accessibility_label(name.clone())
                                                            .disabled(channel_id == "desktop")
                                                            .child(
                                                                h_flex()
                                                                    .w_full()
                                                                    .min_w_0()
                                                                    .gap_3()
                                                                    .child(div().flex_1().min_w_0().child(channel.label.clone()))
                                                                    .child(
                                                                        Switch::new("enabled")
                                                                            .label("Enabled")
                                                                            .accessibility_label(format!("Enable {name}"))
                                                                            .checked(channel.enabled)
                                                                            .on_change(cx.listener(move |this, checked, _, cx| {
                                                                                if let Some(channel) = this
                                                                                    .groups
                                                                                    .iter_mut()
                                                                                    .find(|group| group.id == group_id)
                                                                                    .and_then(|group| group.channels.iter_mut().find(|channel| channel.id == channel_id))
                                                                                {
                                                                                    channel.enabled = *checked;
                                                                                    cx.notify();
                                                                                }
                                                                            })),
                                                                    )
                                                                    .child(
                                                                        Button::new("inspect")
                                                                            .label("Inspect")
                                                                            .accessibility_label(format!("Inspect {name}"))
                                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                                if let Some(group) = this.groups.iter_mut().find(|group| group.id == group_id)
                                                                                    && let Some(channel) = group.channels.iter_mut().find(|channel| channel.id == channel_id)
                                                                                {
                                                                                    channel.inspections += 1;
                                                                                    this.last_group_move = format!(
                                                                                        "Inspected {}: {} ({})",
                                                                                        group.label, channel.label, channel.inspections
                                                                                    ).into();
                                                                                    cx.notify();
                                                                                }
                                                                            })),
                                                                    ),
                                                            )
                                                    }))
                                                    .on_reorder(cx.listener(move |this, movement, window, cx| {
                                                        this.request_channel_reorder(group_id, movement, window, cx);
                                                    })),
                                            ),
                                    )
                            }))
                            .on_reorder(cx.listener(Self::request_group_reorder)),
                    )
                    // Join the gallery's nested wheel routing with Sortable's own handle.
                    .map(|viewport| {
                        v_flex()
                            .relative()
                            .h_80()
                            .w_full()
                            .min_h_0()
                            .overflow_hidden()
                            .child(ScrollBounce::new(
                                "group-scroll-bounce",
                                &self.group_scroll,
                                viewport,
                            ))
                            .vertical_scrollbar(&self.group_scroll)
                    }),
            )
            .child(
                v_flex()
                    .gap_2()
                    .child(div().text_sm().child("Current group and channel order"))
                    .child(self.group_order.clone())
                    .child(LiveRegion::new("group-owner-result", self.last_group_move.clone()).text_sm()),
            )
            .child(
                Button::new("reset-groups")
                    .label("Reset groups")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.groups = channel_groups();
                        this.group_scroll.set_offset(point(px(0.), px(0.)));
                        this.apply_group_moves = true;
                        this.group_requests = 0;
                        this.update_group_order();
                        this.last_group_move = "No grouped move requested".into();
                        cx.notify();
                    })),
            )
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
                    .description("Drag a handle and hold near the top or bottom edge to scroll. Click, Space or Enter starts keyboard reordering; Up and Down choose a position. Escape cancels.")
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
                        div()
                            .id("channel-viewport")
                            .relative()
                            .size_full()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.channel_scroll)
                            .child(
                                Sortable::new("notification-channels")
                                    .scroll_handle(&self.channel_scroll)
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
                            .map(|viewport| {
                                v_flex()
                                    .relative()
                                    .h_64()
                                    .w_full()
                                    .min_h_0()
                                    .overflow_hidden()
                                    .child(ScrollBounce::new(
                                        "channel-scroll-bounce",
                                        &self.channel_scroll,
                                        viewport,
                                    ))
                                    .vertical_scrollbar(&self.channel_scroll)
                            }),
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
                                    this.channel_scroll.set_offset(point(px(0.), px(0.)));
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
            .child(self.render_groups(cx))
            .child(div().text_sm().text_color(cx.theme().muted_foreground)
                .child("Hold the pointer still near an edge while dragging to keep scrolling. Cross-list transfers and virtualization are not supported."))
    }
}
