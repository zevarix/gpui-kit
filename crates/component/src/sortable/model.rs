use gpui::{Bounds, ElementId, Pixels, Point};

use super::{SortableMove, SortablePlacement};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ItemIdentity {
    pub id: ElementId,
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Input {
    Pointer,
    Keyboard,
}

#[derive(Clone, Copy)]
pub(super) enum Direction {
    Previous,
    Next,
}

/// Only interaction intent is retained; the caller supplies the order.
#[derive(Clone)]
pub(super) struct Gesture {
    pub source: ElementId,
    pub input: Input,
    pub gap: Option<usize>,
}

impl Gesture {
    pub fn request(&self, items: &[ItemIdentity]) -> Option<SortableMove> {
        let source = items
            .iter()
            .position(|item| item.id == self.source && !item.disabled)?;
        let gap = self.gap.filter(|gap| *gap <= items.len())?;
        // The two edges of the source resolve to its unchanged position.
        if gap == source || gap == source + 1 {
            return None;
        }

        let (target, placement) = if gap < source {
            (&items[gap], SortablePlacement::Before)
        } else {
            (&items[gap - 1], SortablePlacement::After)
        };
        Some(SortableMove {
            item: self.source.clone(),
            target: target.id.clone(),
            placement,
        })
    }

    pub fn destination(&self, items: &[ItemIdentity]) -> Option<usize> {
        let source = items.iter().position(|item| item.id == self.source)?;
        let gap = self.gap.filter(|gap| *gap <= items.len())?;
        Some(gap - usize::from(gap > source))
    }

    pub fn step(&mut self, direction: Direction, items: &[ItemIdentity]) -> bool {
        let Some(source) = items.iter().position(|item| item.id == self.source) else {
            return false;
        };
        let current = self.destination(items).unwrap_or(source);
        let destination = match direction {
            Direction::Previous => current.saturating_sub(1),
            Direction::Next => (current + 1).min(items.len() - 1),
        };
        if destination == current {
            return false;
        }

        self.gap = Some(destination + usize::from(destination > source));
        true
    }
}

/// Resolve the pointer to a single gap, including space between rows.
/// The viewport is deliberately bounded in this first, non-scrolling version.
pub(super) fn pointer_gap(
    position: Point<Pixels>,
    bounds: Bounds<Pixels>,
    rows: impl IntoIterator<Item = Option<Bounds<Pixels>>>,
) -> Option<usize> {
    if !bounds.contains(&position) {
        return None;
    }

    let mut gap = 0;
    for row in rows {
        let row = row?;
        if position.y < row.center().y {
            return Some(gap);
        }
        gap += 1;
    }
    Some(gap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn identities() -> Vec<ItemIdentity> {
        ["a", "b", "c", "d"]
            .map(|id| ItemIdentity {
                id: id.into(),
                disabled: false,
            })
            .to_vec()
    }

    #[test]
    fn normalized_gaps_request_identity_moves_and_suppress_both_source_edges() {
        let items = identities();
        let cases = [
            ("before first", 0, Some(("a", SortablePlacement::Before))),
            ("own leading edge", 1, None),
            ("own trailing edge", 2, None),
            ("after next", 3, Some(("c", SortablePlacement::After))),
            ("after last", 4, Some(("d", SortablePlacement::After))),
            ("invalid gap", 5, None),
        ];
        for (name, gap, expected) in cases {
            let gesture = Gesture {
                source: "b".into(),
                input: Input::Pointer,
                gap: Some(gap),
            };
            let actual = gesture
                .request(&items)
                .map(|request| (request.target, request.placement));
            assert_eq!(
                actual,
                expected.map(|(id, placement)| (id.into(), placement)),
                "{name}",
            );
        }
        let mut gesture = Gesture {
            source: "missing".into(),
            input: Input::Pointer,
            gap: Some(0),
        };
        assert!(gesture.request(&items).is_none());
        gesture.source = "b".into();
        let mut disabled = items.clone();
        disabled[1].disabled = true;
        assert!(gesture.request(&disabled).is_none());
        disabled[1].disabled = false;
        disabled[0].disabled = true;
        assert!(
            gesture.request(&disabled).is_some(),
            "a disabled item may shift when a different item moves"
        );
    }

    #[test]
    fn keyboard_steps_one_destination_at_a_time_and_clamps_at_the_ends() {
        let items = identities();
        let mut gesture = Gesture {
            source: "b".into(),
            input: Input::Keyboard,
            gap: Some(1),
        };
        assert!(gesture.request(&items).is_none());
        assert!(gesture.step(Direction::Next, &items));
        assert_eq!(gesture.destination(&items), Some(2));
        assert_eq!(gesture.request(&items).unwrap().target(), &"c".into());
        assert!(gesture.step(Direction::Next, &items));
        assert_eq!(gesture.destination(&items), Some(3));
        assert!(!gesture.step(Direction::Next, &items));
        assert!(gesture.step(Direction::Previous, &items));
        assert!(gesture.step(Direction::Previous, &items));
        assert!(gesture.request(&items).is_none());
        assert!(gesture.step(Direction::Previous, &items));
        assert_eq!(gesture.destination(&items), Some(0));
        assert!(!gesture.step(Direction::Previous, &items));
    }

    #[test]
    fn pointer_uses_row_midpoints_and_handles_padding_gaps_and_outside_bounds() {
        let bounds = Bounds::new(point(px(10.), px(10.)), size(px(100.), px(160.)));
        let rows = [
            Some(Bounds::new(
                point(px(10.), px(20.)),
                size(px(100.), px(20.)),
            )),
            Some(Bounds::new(
                point(px(10.), px(60.)),
                size(px(100.), px(80.)),
            )),
        ];
        for (name, x, y, expected) in [
            ("top padding", 20., 12., Some(0)),
            ("before short midpoint", 20., 29., Some(0)),
            ("at short midpoint", 20., 30., Some(1)),
            ("row gap", 20., 50., Some(1)),
            ("before tall midpoint", 20., 99., Some(1)),
            ("after tall midpoint", 20., 101., Some(2)),
            ("bottom padding", 20., 165., Some(2)),
            ("outside horizontally", 0., 50., None),
            ("outside vertically", 20., 180., None),
        ] {
            assert_eq!(
                pointer_gap(point(px(x), px(y)), bounds, rows),
                expected,
                "{name}",
            );
        }
        assert_eq!(pointer_gap(point(px(20.), px(20.)), bounds, [None]), None);
    }
}
