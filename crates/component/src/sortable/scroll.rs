use std::cell::Cell;

use gpui::{Bounds, Pixels, Point, ScrollHandle, Window, point, px};
use gpui_base::AutoScroll;

use super::model::pointer_gap;

/// Measurements belong to the rendered element tree. Interaction keeps only
/// a Weak reference, so a retained drag cannot keep an unmounted list scrolling.
#[derive(Default)]
pub(super) struct Geometry {
    bounds: Cell<Option<Bounds<Pixels>>>,
    clip: Cell<Option<Bounds<Pixels>>>,
    measured_offset: Cell<Point<Pixels>>,
    pub rows: Vec<Cell<Option<Bounds<Pixels>>>>,
    pub scroll_handle: Option<ScrollHandle>,
}

impl Geometry {
    pub fn new(item_count: usize, scroll_handle: Option<ScrollHandle>) -> Self {
        Self {
            rows: (0..item_count).map(|_| Cell::new(None)).collect(),
            scroll_handle,
            ..Default::default()
        }
    }

    pub fn measure(&self, bounds: Bounds<Pixels>, window: &Window) {
        self.bounds.set(Some(bounds));
        self.clip.set(Some(window.content_mask().bounds));
        self.measured_offset.set(self.offset());
    }

    fn offset(&self) -> Point<Pixels> {
        self.scroll_handle
            .as_ref()
            .map(ScrollHandle::offset)
            .unwrap_or_default()
    }

    fn translated(&self, mut bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        // A timer can move the ancestor immediately before a mouse-up, without
        // a new layout. Correct that translation until prepaint measures again.
        bounds.origin += self.offset() - self.measured_offset.get();
        bounds
    }

    fn viewport(&self) -> Option<Bounds<Pixels>> {
        let clip = self.clip.get()?;
        let bounds = self
            .scroll_handle
            .as_ref()
            .map(|handle| handle.bounds().intersect(&clip))
            .unwrap_or(clip);
        (bounds.size.width > px(0.) && bounds.size.height > px(0.)).then_some(bounds)
    }

    fn visible_bounds(&self) -> Option<Bounds<Pixels>> {
        let bounds = self
            .translated(self.bounds.get()?)
            .intersect(&self.viewport()?);
        (bounds.size.width > px(0.) && bounds.size.height > px(0.)).then_some(bounds)
    }

    pub fn gap(&self, position: Point<Pixels>) -> Option<usize> {
        pointer_gap(
            position,
            self.visible_bounds()?,
            self.rows
                .iter()
                .map(|row| row.get().map(|bounds| self.translated(bounds))),
        )
    }

    pub fn scroll_delta(&self, position: Point<Pixels>) -> Option<Pixels> {
        if !self.visible_bounds()?.contains(&position) {
            return None;
        }
        let handle = self.scroll_handle.as_ref()?;
        let delta = AutoScroll::compute_delta(position.y, self.viewport()?)?;
        (self.next_offset(delta) != handle.offset()).then_some(delta)
    }

    fn next_offset(&self, delta: Pixels) -> Point<Pixels> {
        let Some(handle) = &self.scroll_handle else {
            return Point::default();
        };
        let offset = handle.offset();
        point(
            offset.x,
            (offset.y - delta).clamp(-handle.max_offset().y.max(px(0.)), px(0.)),
        )
    }

    pub fn scroll_by(&self, delta: Pixels) -> bool {
        let Some(handle) = &self.scroll_handle else {
            return false;
        };
        let offset = self.next_offset(delta);
        if offset == handle.offset() {
            return false;
        }
        handle.set_offset(offset);
        true
    }

    /// Reveal a keyboard destination using the same explicit scroll owner.
    /// This is a one-shot adjustment, not another auto-scroll task.
    pub fn reveal_gap(&self, gap: usize) -> bool {
        let Some(viewport) = self.viewport() else {
            return false;
        };
        let edge = if gap == self.rows.len() {
            self.rows
                .last()
                .and_then(Cell::get)
                .map(|bounds| self.translated(bounds).bottom())
        } else {
            self.rows
                .get(gap)
                .and_then(Cell::get)
                .map(|bounds| self.translated(bounds).top())
        };
        let Some(edge) = edge else {
            return false;
        };
        // Leave the insertion line inside the clip instead of exactly on it.
        let inset = px(2.).min(viewport.size.height / 2.);
        let delta = if edge < viewport.top() + inset {
            edge - viewport.top() - inset
        } else if edge > viewport.bottom() - inset {
            edge - viewport.bottom() + inset
        } else {
            return false;
        };
        self.scroll_by(delta)
    }

    pub fn reveal_row(&self, index: usize) -> bool {
        let Some(viewport) = self.viewport() else {
            return false;
        };
        let Some(bounds) = self.rows.get(index).and_then(Cell::get) else {
            return false;
        };
        let bounds = self.translated(bounds);
        if bounds.size.height > viewport.size.height {
            // A group's handle sits at its center, which is more useful than
            // the top of a row that cannot fit inside the viewport. Center it
            // instead of clipping half the grip against a viewport edge.
            return self.scroll_by(bounds.center().y - viewport.center().y);
        }
        let (top, bottom) = (bounds.top(), bounds.bottom());
        let delta = if top < viewport.top() {
            top - viewport.top()
        } else if bottom > viewport.bottom() {
            bottom - viewport.bottom()
        } else {
            return false;
        };
        self.scroll_by(delta)
    }
}
