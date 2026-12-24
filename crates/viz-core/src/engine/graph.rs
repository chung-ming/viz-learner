use crate::engine::easing::clamp01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTone {
    Neutral,
    Active,
    Accent,
    Success,
    Warn,
    Danger,
}

impl NodeTone {
    #[must_use]
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Neutral => "graph-node-neutral",
            Self::Active => "graph-node-active",
            Self::Accent => "graph-node-accent",
            Self::Success => "graph-node-success",
            Self::Warn => "graph-node-warn",
            Self::Danger => "graph-node-danger",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    pub id: &'static str,
    pub label: String,
    pub sublabel: Option<String>,
    pub x: f64,
    pub y: f64,
    pub tone: NodeTone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphEdge {
    pub id: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub label: Option<String>,
    pub curve_offset: f64,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphPacket {
    pub edge_id: &'static str,
    pub label: String,
    pub progress: f64,
    pub tone: NodeTone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphScene {
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub packets: Vec<GraphPacket>,
}

/// Computes the perpendicular control point for a quadratic Bezier edge.
#[must_use]
pub fn quadratic_control_point(from: Point, to: Point, offset: f64) -> Point {
    let mid_x = (from.x + to.x) * 0.5;
    let mid_y = (from.y + to.y) * 0.5;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f64::EPSILON {
        return Point::new(mid_x, mid_y);
    }
    let nx = -dy / len;
    let ny = dx / len;
    Point::new(mid_x + nx * offset, mid_y + ny * offset)
}

/// Evaluates a quadratic Bezier curve at `t` clamped to `[0.0, 1.0]`.
#[must_use]
pub fn bezier_point(p0: Point, p1: Point, p2: Point, t: f64) -> Point {
    let u = clamp01(t);
    let inv = 1.0 - u;
    let x = inv * inv * p0.x + 2.0 * inv * u * p1.x + u * u * p2.x;
    let y = inv * inv * p0.y + 2.0 * inv * u * p1.y + u * u * p2.y;
    Point::new(x, y)
}

impl GraphScene {
    #[must_use]
    pub fn find_node(&self, id: &str) -> Option<&GraphNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    #[must_use]
    pub fn edge_endpoints(&self, edge: &GraphEdge) -> Option<(Point, Point, Point)> {
        let from = self.find_node(edge.from)?;
        let to = self.find_node(edge.to)?;
        let p0 = Point::new(from.x, from.y);
        let p2 = Point::new(to.x, to.y);
        let p1 = quadratic_control_point(p0, p2, edge.curve_offset);
        Some((p0, p1, p2))
    }

    #[must_use]
    pub fn packet_position(&self, packet: &GraphPacket) -> Option<Point> {
        let edge = self.edges.iter().find(|e| e.id == packet.edge_id)?;
        let (p0, p1, p2) = self.edge_endpoints(edge)?;
        Some(bezier_point(p0, p1, p2, packet.progress))
    }

    /// Computes a `viewBox` `(min_x, min_y, width, height)` guaranteed to enclose
    /// every node rectangle, curved edge control point, and the scene's nominal bounds.
    #[must_use]
    pub fn padded_viewbox(
        &self,
        node_half_w: f64,
        node_half_h: f64,
        pad: f64,
    ) -> (f64, f64, f64, f64) {
        let mut min_x = 0.0f64;
        let mut min_y = 0.0f64;
        let mut max_x = self.width.max(1.0);
        let mut max_y = self.height.max(1.0);

        for node in &self.nodes {
            min_x = min_x.min(node.x - node_half_w - pad);
            min_y = min_y.min(node.y - node_half_h - pad);
            max_x = max_x.max(node.x + node_half_w + pad);
            max_y = max_y.max(node.y + node_half_h + pad);
        }

        for edge in &self.edges {
            if let Some((_, p1, _)) = self.edge_endpoints(edge) {
                min_x = min_x.min(p1.x - pad);
                min_y = min_y.min(p1.y - 24.0 - pad);
                max_x = max_x.max(p1.x + pad);
                max_y = max_y.max(p1.y + 24.0 + pad);
            }
        }

        (
            min_x,
            min_y,
            (max_x - min_x).max(1.0),
            (max_y - min_y).max(1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn bezier_endpoints_match_control_extremes() {
        let p0 = Point::new(10.0, 20.0);
        let p2 = Point::new(110.0, 60.0);
        let p1 = quadratic_control_point(p0, p2, 24.0);
        let start = bezier_point(p0, p1, p2, 0.0);
        let end = bezier_point(p0, p1, p2, 1.0);
        assert!((start.x - p0.x).abs() < 1e-9);
        assert!((start.y - p0.y).abs() < 1e-9);
        assert!((end.x - p2.x).abs() < 1e-9);
        assert!((end.y - p2.y).abs() < 1e-9);
    }

    #[test]
    fn scene_packet_position_resolves() {
        let scene = GraphScene {
            width: 400.0,
            height: 200.0,
            nodes: vec![
                GraphNode {
                    id: "a",
                    label: "A".to_string(),
                    sublabel: None,
                    x: 50.0,
                    y: 100.0,
                    tone: NodeTone::Neutral,
                },
                GraphNode {
                    id: "b",
                    label: "B".to_string(),
                    sublabel: None,
                    x: 250.0,
                    y: 100.0,
                    tone: NodeTone::Accent,
                },
            ],
            edges: vec![GraphEdge {
                id: "e1",
                from: "a",
                to: "b",
                label: None,
                curve_offset: 0.0,
                active: true,
            }],
            packets: vec![GraphPacket {
                edge_id: "e1",
                label: "msg".to_string(),
                progress: 0.5,
                tone: NodeTone::Active,
            }],
        };
        let pos = scene.packet_position(&scene.packets[0]);
        assert_eq!(pos, Some(Point::new(150.0, 100.0)));
    }

    #[test]
    fn padded_viewbox_encloses_overflowing_nodes() {
        let scene = GraphScene {
            width: 700.0,
            height: 420.0,
            nodes: vec![
                GraphNode {
                    id: "left",
                    label: "L".to_string(),
                    sublabel: None,
                    x: 20.0,
                    y: 72.0,
                    tone: NodeTone::Neutral,
                },
                GraphNode {
                    id: "right",
                    label: "R".to_string(),
                    sublabel: None,
                    x: 655.0,
                    y: 372.0,
                    tone: NodeTone::Active,
                },
            ],
            edges: Vec::new(),
            packets: Vec::new(),
        };
        let (min_x, min_y, width, height) = scene.padded_viewbox(54.0, 26.0, 12.0);
        assert!(min_x <= 20.0 - 54.0);
        assert!(min_y <= 0.0);
        assert!(min_x + width >= 655.0 + 54.0);
        assert!(min_y + height >= 372.0 + 26.0);
    }

    proptest! {
        #[test]
        fn proptest_bezier_stays_finite(
            x0 in -1000.0f64..1000.0,
            y0 in -1000.0f64..1000.0,
            x2 in -1000.0f64..1000.0,
            y2 in -1000.0f64..1000.0,
            offset in -200.0f64..200.0,
            t in -0.5f64..1.5,
        ) {
            let p0 = Point::new(x0, y0);
            let p2 = Point::new(x2, y2);
            let p1 = quadratic_control_point(p0, p2, offset);
            let out = bezier_point(p0, p1, p2, t);
            prop_assert!(out.x.is_finite() && out.y.is_finite());
        }
    }
}
