use super::{Node, Property, Tree, Value};
use cosmic::widget::pane_grid::{Axis, Configuration, State};
use cosmic_protocol::RectangleBounds;
use std::{cell::Cell, rc::Rc};

pub(super) struct PaneLayout {
    state: State<usize>,
    horizontal: bool,
    ratio: f32,
}

impl Default for PaneLayout {
    fn default() -> Self {
        Self::new(true, 0.5)
    }
}

impl PaneLayout {
    fn new(horizontal: bool, ratio: f32) -> Self {
        let axis = if horizontal {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        let state = State::with_configuration(Configuration::Split {
            axis,
            ratio,
            a: Box::new(Configuration::Pane(0)),
            b: Box::new(Configuration::Pane(1)),
        });
        Self {
            state,
            horizontal,
            ratio,
        }
    }
}

#[derive(Default)]
pub(super) struct RectangleReport {
    latest: Cell<Option<RectangleBounds>>,
    sent: Cell<Option<RectangleBounds>>,
}

impl Node {
    pub(super) fn sync_panes(&mut self) {
        let Some(layout) = &self.pane_grid else {
            return;
        };
        let horizontal = self.horizontal_or(true);
        let ratio = self.number(Property::PaneRatio).unwrap_or(0.5);
        if layout.horizontal != horizontal || layout.ratio != ratio {
            self.pane_grid = Some(Rc::new(PaneLayout::new(horizontal, ratio)));
        }
    }

    pub(crate) fn pane_state(&self) -> Option<&State<usize>> {
        self.pane_grid.as_ref().map(|layout| &layout.state)
    }

    pub(crate) fn report_bounds(&self, bounds: RectangleBounds) -> bool {
        if let Some(report) = &self.rectangle
            && bounds.is_valid()
        {
            return report.latest.replace(Some(bounds)) != Some(bounds);
        }
        false
    }
}

impl Tree {
    pub(crate) fn resize_panes(&mut self, id: u64, ratio: f32) -> bool {
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        let Some(layout) = &node.pane_grid else {
            return false;
        };
        if !(0.0..=1.0).contains(&ratio) || layout.ratio == ratio {
            return false;
        }
        node.store_property(Property::PaneRatio, Value::Float32(ratio));
        node.sync_panes();
        true
    }

    pub(crate) fn collect_rectangles(
        &self,
        after: u64,
        limit: usize,
    ) -> Vec<(u64, RectangleBounds)> {
        // One pending observation per tracker. Round-robin by ID when several trackers
        // are changing on every frame, so the per-tick notification budget stays fair.
        let mut pending: Vec<_> = self
            .nodes
            .iter()
            .filter_map(|(&id, node)| {
                let report = node.rectangle.as_ref()?;
                let latest = report.latest.get()?;
                (report.sent.get() != Some(latest)).then_some((id, report, latest))
            })
            .collect();
        pending.sort_unstable_by_key(|(id, _, _)| (*id <= after, *id));
        pending
            .into_iter()
            .take(limit)
            .map(|(id, report, bounds)| {
                report.sent.set(Some(bounds));
                (id, bounds)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_protocol::WidgetKind;

    #[test]
    fn rectangle_budget_delivers_the_latest_values_in_round_robin_order() {
        let mut tree = Tree::default();
        let mut bounds = RectangleBounds {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        for id in 1..=3 {
            let node = Node::new(WidgetKind::RectangleTrackingContainer);
            assert!(node.report_bounds(bounds));
            tree.nodes.insert(id, node);
        }
        assert_eq!(tree.collect_rectangles(0, 1), [(1, bounds)]);
        bounds.x = 10.0;
        assert!(tree.node(1).unwrap().report_bounds(bounds));
        bounds.x = 20.0;
        assert!(tree.node(1).unwrap().report_bounds(bounds));

        let next = tree.collect_rectangles(1, 3);
        assert_eq!(
            next.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [2, 3, 1]
        );
        assert_eq!(next[2].1, bounds);
        assert!(tree.collect_rectangles(1, 3).is_empty());
    }
}
