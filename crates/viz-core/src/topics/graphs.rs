use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use crate::engine::graph::{GraphEdge, GraphNode, GraphPacket, GraphScene, NodeTone};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphAlgorithm {
    NumberOfIslands,
    CourseSchedule,
    WordLadder,
    NetworkDelayTime,
    LowestCommonAncestor,
    RottingOranges,
    UnionFind,
}

impl GraphAlgorithm {
    pub const ALL: &'static [Self] = &[
        Self::NumberOfIslands,
        Self::CourseSchedule,
        Self::WordLadder,
        Self::NetworkDelayTime,
        Self::LowestCommonAncestor,
        Self::RottingOranges,
        Self::UnionFind,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NumberOfIslands => "Number of Islands (DFS)",
            Self::CourseSchedule => "Course Schedule (Kahn's Topological Sort)",
            Self::WordLadder => "Word Ladder (BFS Shortest Path)",
            Self::NetworkDelayTime => "Network Delay Time (Dijkstra)",
            Self::LowestCommonAncestor => "Lowest Common Ancestor (DFS Backtracking)",
            Self::RottingOranges => "Rotting Oranges (Multi-Source BFS)",
            Self::UnionFind => "Union-Find (Disjoint Set Union)",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::NumberOfIslands => "Number of Islands",
            Self::CourseSchedule => "Course Schedule",
            Self::WordLadder => "Word Ladder",
            Self::NetworkDelayTime => "Network Delay",
            Self::LowestCommonAncestor => "Lowest Common Ancestor",
            Self::RottingOranges => "Rotting Oranges",
            Self::UnionFind => "Union-Find",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::NumberOfIslands => "islands",
            Self::CourseSchedule => "course-schedule",
            Self::WordLadder => "word-ladder",
            Self::NetworkDelayTime => "network-delay",
            Self::LowestCommonAncestor => "lca",
            Self::RottingOranges => "rotting-oranges",
            Self::UnionFind => "union-find",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "islands" => Some(Self::NumberOfIslands),
            "course-schedule" => Some(Self::CourseSchedule),
            "word-ladder" => Some(Self::WordLadder),
            "network-delay" => Some(Self::NetworkDelayTime),
            "lca" => Some(Self::LowestCommonAncestor),
            "rotting-oranges" => Some(Self::RottingOranges),
            "union-find" => Some(Self::UnionFind),
            _ => None,
        }
    }

    #[must_use]
    pub const fn pattern(self) -> &'static str {
        match self {
            Self::NumberOfIslands => "Flood Fill · DFS + Stack",
            Self::CourseSchedule => "Topological Sort · Queue",
            Self::WordLadder => "Shortest Path · BFS Queue",
            Self::NetworkDelayTime => "Weighted Shortest Path · Min-Heap",
            Self::LowestCommonAncestor => "Tree DFS · Stack + Backtracking",
            Self::RottingOranges => "Multi-Source BFS · Queue",
            Self::UnionFind => "Connectivity · Path Compression + Rank",
        }
    }

    #[must_use]
    pub const fn frontier_kind(self) -> FrontierKind {
        match self {
            Self::NumberOfIslands | Self::LowestCommonAncestor => FrontierKind::Stack,
            Self::CourseSchedule | Self::WordLadder | Self::RottingOranges => FrontierKind::Queue,
            Self::NetworkDelayTime => FrontierKind::MinHeap,
            Self::UnionFind => FrontierKind::UnionFind,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::NumberOfIslands | Self::RottingOranges => "O(R × C)",
            Self::CourseSchedule | Self::WordLadder => "O(V + E)",
            Self::NetworkDelayTime => "O((V + E) log V)",
            Self::LowestCommonAncestor => "O(V)",
            Self::UnionFind => "O(E · α(V))",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::NumberOfIslands | Self::RottingOranges => "O(R × C)",
            Self::CourseSchedule | Self::WordLadder | Self::LowestCommonAncestor => "O(V)",
            Self::NetworkDelayTime => "O(V + E)",
            Self::UnionFind => "O(V)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::NumberOfIslands => {
                "Scan every cell; when an unvisited '1' appears, flood its whole island with a stack. Each land cell is pushed and popped once, so the grid is never re-scanned for the same island."
            }
            Self::CourseSchedule => {
                "A prerequisite edge points from course u to course v. Kahn's algorithm peels courses with in-degree 0 into a queue; removing their outgoing edges may unlock more courses. A remaining edge means a cycle."
            }
            Self::WordLadder => {
                "Treat one-letter-apart words as an unweighted graph. BFS explores level by level, so the first time the end word is reached its parent chain is already the shortest transformation sequence."
            }
            Self::NetworkDelayTime => {
                "Dijkstra settles the closest unfinalized node from a min-heap. Relaxing outgoing weighted edges can only improve tentative distances, and once a node is settled no shorter path can appear later."
            }
            Self::LowestCommonAncestor => {
                "Post-order DFS returns a target whenever it sees one. The first node where targets arrive from two different branches is the lowest common ancestor; branches with no target backtrack cleanly."
            }
            Self::RottingOranges => {
                "All rotten oranges start in the queue together—a multi-source BFS. Each level of the queue is one minute, infecting adjacent fresh oranges and tracking whether any fresh cells remain."
            }
            Self::UnionFind => {
                "Each component is a tree identified by its root. Union attaches one root under the other using rank, while path compression flattens find paths. An edge whose endpoints already share a root creates a cycle."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::NumberOfIslands => &[
                "islands = 0; visited = {}",
                "for every cell (r, c) in grid:",
                "  if cell is land and not visited:",
                "    islands += 1; stack.push((r, c))",
                "    while stack not empty: mark visited; push unvisited land neighbors",
                "return islands",
            ],
            Self::CourseSchedule => &[
                "indeg[v] = incoming edge count; queue = all nodes with indeg 0",
                "while queue is not empty:",
                "  u = queue.pop_front(); order.push(u)",
                "  for each edge u -> v:",
                "    indeg[v] -= 1; if indeg[v] == 0: queue.push(v)",
                "if order.len() < V: cycle -> impossible; else order is valid",
            ],
            Self::WordLadder => &[
                "queue = [begin]; visited = {begin}",
                "while queue is not empty:",
                "  word = queue.pop_front()",
                "  if word == end: reconstruct parents; return path",
                "  for next in neighbors(word):",
                "    if next not in visited: parent[next] = word; queue.push(next)",
            ],
            Self::NetworkDelayTime => &[
                "dist[source] = 0; min_heap.push((0, source))",
                "while min_heap is not empty:",
                "  (d, u) = pop min; if d > dist[u]: continue",
                "  for each edge u -> v with weight w:",
                "    if d + w < dist[v]: dist[v] = d + w; push (dist[v], v)",
                "return max(dist) or -1 if any node unreachable",
            ],
            Self::LowestCommonAncestor => &[
                "dfs(node):",
                "  if node is p or q: return node",
                "  left = dfs(node.left); right = dfs(node.right)",
                "  if left found and right found: return node  // split point = LCA",
                "  return left if left found else right",
                "  // unmatched branches return None and backtrack",
            ],
            Self::RottingOranges => &[
                "queue = all rotten cells; fresh = count of fresh cells; minutes = 0",
                "while queue not empty and fresh > 0:",
                "  process one minute: for each cell in current queue level",
                "    pop (r, c); for fresh neighbor n: n becomes rotten; queue.push(n)",
                "  if any newly rotten: minutes += 1",
                "return minutes if fresh == 0 else -1",
            ],
            Self::UnionFind => &[
                "parent[i] = i; rank[i] = 0",
                "find(x): while parent[x] != x: compress path; return root",
                "for each edge (a, b):",
                "  ra = find(a); rb = find(b)",
                "  if ra == rb: edge closes a cycle",
                "  else union by rank: attach lower rank root, increment components fix",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontierKind {
    Queue,
    Stack,
    MinHeap,
    UnionFind,
}

impl FrontierKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Queue => "Queue",
            Self::Stack => "Stack",
            Self::MinHeap => "Min-Heap",
            Self::UnionFind => "Union-Find",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontierEntry {
    pub label: String,
    pub value: String,
    pub active: bool,
}

impl FrontierEntry {
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>, active: bool) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            active,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphInfoEntry {
    pub label: &'static str,
    pub value: String,
}

impl GraphInfoEntry {
    #[must_use]
    pub fn new(label: &'static str, value: impl Into<String>) -> Self {
        Self {
            label,
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphState {
    pub scene: GraphScene,
    pub frontier_kind: FrontierKind,
    pub frontier: Vec<FrontierEntry>,
    pub info: Vec<GraphInfoEntry>,
    pub visited: usize,
    pub scans: usize,
    pub answer: String,
}

fn frontier_from_queue(queue: &VecDeque<usize>, labels: &[&'static str]) -> Vec<FrontierEntry> {
    queue
        .iter()
        .enumerate()
        .map(|(pos, &idx)| {
            let label = labels.get(idx).copied().unwrap_or("?");
            FrontierEntry::new(label, "", pos == 0)
        })
        .collect()
}

fn make_edge(
    id: &'static str,
    from: &'static str,
    to: &'static str,
    label: Option<String>,
    curve_offset: f64,
) -> GraphEdge {
    GraphEdge {
        id,
        from,
        to,
        label,
        curve_offset,
        active: false,
    }
}

fn focus_edge(
    scene: &mut GraphScene,
    edge_id: &'static str,
    packet_label: impl Into<String>,
    tone: NodeTone,
    progress: f64,
) {
    for edge in &mut scene.edges {
        edge.active = edge.id == edge_id;
    }
    scene.packets.clear();
    if scene.edges.iter().any(|edge| edge.id == edge_id) {
        scene.packets.push(GraphPacket {
            edge_id,
            label: packet_label.into(),
            progress,
            tone,
        });
    }
}

/// Validates graph geometry, unique IDs, edge endpoints, and packet references.
#[must_use]
pub fn graph_scene_is_valid(scene: &GraphScene) -> bool {
    if !scene.width.is_finite()
        || !scene.height.is_finite()
        || scene.width <= 0.0
        || scene.height <= 0.0
        || scene.nodes.is_empty()
    {
        return false;
    }
    let mut valid = true;
    for (idx, node) in scene.nodes.iter().enumerate() {
        if node.label.is_empty()
            || !node.x.is_finite()
            || !node.y.is_finite()
            || scene
                .nodes
                .iter()
                .take(idx)
                .any(|earlier| earlier.id == node.id)
        {
            valid = false;
        }
    }
    for (idx, edge) in scene.edges.iter().enumerate() {
        if scene
            .edges
            .iter()
            .take(idx)
            .any(|earlier| earlier.id == edge.id)
            || scene.find_node(edge.from).is_none()
            || scene.find_node(edge.to).is_none()
            || !edge.curve_offset.is_finite()
        {
            valid = false;
        }
    }
    for packet in &scene.packets {
        if scene.edges.iter().all(|edge| edge.id != packet.edge_id) || !packet.progress.is_finite()
        {
            valid = false;
        }
    }
    valid
}

const GRID_ROWS: usize = 4;
const GRID_COLS: usize = 5;
const GRID_LEN: usize = GRID_ROWS * GRID_COLS;

const GRID_NODE_IDS: [&str; GRID_LEN] = [
    "g00", "g01", "g02", "g03", "g04", "g05", "g06", "g07", "g08", "g09", "g10", "g11", "g12",
    "g13", "g14", "g15", "g16", "g17", "g18", "g19",
];

const GRID_EDGE_IDS: [&str; 31] = [
    "ge00", "ge01", "ge02", "ge03", "ge04", "ge05", "ge06", "ge07", "ge08", "ge09", "ge10", "ge11",
    "ge12", "ge13", "ge14", "ge15", "ge16", "ge17", "ge18", "ge19", "ge20", "ge21", "ge22", "ge23",
    "ge24", "ge25", "ge26", "ge27", "ge28", "ge29", "ge30",
];

fn grid_node_id(index: usize) -> Option<&'static str> {
    GRID_NODE_IDS.get(index).copied()
}

fn grid_sublabel(index: usize) -> String {
    let row = index / GRID_COLS;
    let col = index % GRID_COLS;
    format!("{row},{col}")
}

fn grid_position(index: usize) -> (f64, f64) {
    let row = index / GRID_COLS;
    let col = index % GRID_COLS;
    (95.0 + (col as f64) * 140.0, 72.0 + (row as f64) * 100.0)
}

fn grid_neighbors(index: usize) -> Vec<usize> {
    let row = (index / GRID_COLS) as isize;
    let col = (index % GRID_COLS) as isize;
    let mut out = Vec::new();
    for (dr, dc) in [(-1isize, 0isize), (0, -1), (0, 1), (1, 0)] {
        let nr = row + dr;
        let nc = col + dc;
        if nr >= 0 && nr < GRID_ROWS as isize && nc >= 0 && nc < GRID_COLS as isize {
            out.push((nr as usize) * GRID_COLS + nc as usize);
        }
    }
    out
}

fn grid_scene(
    labels: &[String],
    sublabels: &[String],
    tones: &[NodeTone],
    packet: Option<(usize, usize, &'static str, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(GRID_LEN);
    for idx in 0..GRID_LEN {
        let (x, y) = grid_position(idx);
        let Some(id) = grid_node_id(idx) else {
            continue;
        };
        let label = labels.get(idx).map_or("?", String::as_str);
        let sublabel = sublabels
            .get(idx)
            .cloned()
            .unwrap_or_else(|| grid_sublabel(idx));
        let tone = tones.get(idx).copied().unwrap_or(NodeTone::Neutral);
        nodes.push(GraphNode {
            id,
            label: label.to_string(),
            sublabel: Some(sublabel),
            x,
            y,
            tone,
        });
    }

    let mut edges = Vec::with_capacity(GRID_EDGE_IDS.len());
    let mut edge_idx = 0usize;
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let current = row * GRID_COLS + col;
            if col + 1 < GRID_COLS {
                if let (Some(id), Some(from), Some(to)) = (
                    GRID_EDGE_IDS.get(edge_idx),
                    grid_node_id(current),
                    grid_node_id(current + 1),
                ) {
                    edges.push(make_edge(id, from, to, None, 0.0));
                }
                edge_idx += 1;
            }
            if row + 1 < GRID_ROWS {
                if let (Some(id), Some(from), Some(to)) = (
                    GRID_EDGE_IDS.get(edge_idx),
                    grid_node_id(current),
                    grid_node_id(current + GRID_COLS),
                ) {
                    edges.push(make_edge(id, from, to, None, 0.0));
                }
                edge_idx += 1;
            }
        }
    }

    let mut scene = GraphScene {
        width: 700.0,
        height: 420.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((from_idx, to_idx, label, tone)) = packet
        && let (Some(from_id), Some(to_id)) = (grid_node_id(from_idx), grid_node_id(to_idx))
    {
        let edge_id = scene
            .edges
            .iter()
            .find(|edge| {
                (edge.from == from_id && edge.to == to_id)
                    || (edge.from == to_id && edge.to == from_id)
            })
            .map(|edge| edge.id);
        if let Some(id) = edge_id {
            focus_edge(&mut scene, id, label, tone, 0.55);
        }
    }
    scene
}

const ISLAND_CELLS: [u8; GRID_LEN] = [1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1];

const ORANGE_CELLS: [u8; GRID_LEN] = [2, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 1];

fn grid_frontier_stack(stack: &[usize]) -> Vec<FrontierEntry> {
    stack
        .iter()
        .enumerate()
        .map(|(pos, &idx)| FrontierEntry::new(grid_sublabel(idx), "", pos + 1 == stack.len()))
        .collect()
}

fn grid_frontier_queue(queue: &VecDeque<usize>) -> Vec<FrontierEntry> {
    queue
        .iter()
        .enumerate()
        .map(|(pos, &idx)| FrontierEntry::new(grid_sublabel(idx), "", pos == 0))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn islands_state(
    cells: &[u8; GRID_LEN],
    visited: &[bool; GRID_LEN],
    current: Option<usize>,
    stack: &[usize],
    packet: Option<(usize, usize)>,
    islands: usize,
    visited_count: usize,
    scans: usize,
) -> GraphState {
    let labels: Vec<String> = cells
        .iter()
        .map(|&cell| if cell == 1 { "1" } else { "0" }.to_string())
        .collect();
    let sublabels: Vec<String> = (0..GRID_LEN).map(grid_sublabel).collect();
    let tones: Vec<NodeTone> = (0..GRID_LEN)
        .map(|idx| {
            if current == Some(idx) {
                NodeTone::Active
            } else if cells.get(idx).copied().unwrap_or(0) == 0 {
                NodeTone::Neutral
            } else if visited.get(idx).copied().unwrap_or(false) {
                NodeTone::Success
            } else {
                NodeTone::Accent
            }
        })
        .collect();
    let grid_packet = packet.map(|(from, to)| (from, to, "DFS", NodeTone::Warn));
    let scene = grid_scene(&labels, &sublabels, &tones, grid_packet);
    let total_land = cells.iter().filter(|&&cell| cell == 1).count();
    GraphState {
        scene,
        frontier_kind: FrontierKind::Stack,
        frontier: grid_frontier_stack(stack),
        info: vec![
            GraphInfoEntry::new("Islands", islands.to_string()),
            GraphInfoEntry::new("Land visited", format!("{visited_count}/{total_land}")),
            GraphInfoEntry::new("Stack depth", stack.len().to_string()),
        ],
        visited: visited_count,
        scans,
        answer: islands.to_string(),
    }
}

/// Counts connected land components in a 4 × 5 binary grid.
#[must_use]
pub fn count_islands(cells: &[u8; GRID_LEN]) -> usize {
    let mut visited = [false; GRID_LEN];
    let mut islands = 0usize;
    for start in 0..GRID_LEN {
        if cells.get(start).copied().unwrap_or(0) != 1
            || visited.get(start).copied().unwrap_or(false)
        {
            continue;
        }
        islands += 1;
        let mut stack = vec![start];
        if let Some(slot) = visited.get_mut(start) {
            *slot = true;
        }
        while let Some(current) = stack.pop() {
            for neighbor in grid_neighbors(current) {
                if cells.get(neighbor).copied().unwrap_or(0) == 1
                    && !visited.get(neighbor).copied().unwrap_or(false)
                {
                    if let Some(slot) = visited.get_mut(neighbor) {
                        *slot = true;
                    }
                    stack.push(neighbor);
                }
            }
        }
    }
    islands
}

/// Builds the flood-fill DFS timeline for Number of Islands.
#[must_use]
pub fn build_islands_timeline(cells: &[u8; GRID_LEN]) -> Timeline<GraphState> {
    let mut timeline = Timeline::new();
    let mut visited = [false; GRID_LEN];
    let mut stack: Vec<usize> = Vec::new();
    let mut islands = 0usize;
    let mut visited_count = 0usize;
    let mut scans = 0usize;

    let initial = islands_state(
        cells,
        &visited,
        None,
        &stack,
        None,
        islands,
        visited_count,
        scans,
    );
    timeline.push(
        initial,
        "Initial",
        "Scan the grid row by row. Each unvisited land cell starts a new island and a DFS flood fill.",
        Some(0),
    );

    for start in 0..GRID_LEN {
        if cells.get(start).copied().unwrap_or(0) != 1
            || visited.get(start).copied().unwrap_or(false)
        {
            continue;
        }
        islands += 1;
        if let Some(slot) = visited.get_mut(start) {
            *slot = true;
        }
        visited_count += 1;
        stack.push(start);
        let start_scene = islands_state(
            cells,
            &visited,
            Some(start),
            &stack,
            None,
            islands,
            visited_count,
            scans,
        );
        timeline.push(
            start_scene,
            "Start",
            format!(
                "Found unvisited land at ({}). Start island #{islands} and push it on the stack.",
                grid_sublabel(start)
            ),
            Some(2),
        );

        while let Some(current) = stack.pop() {
            let pop_state = islands_state(
                cells,
                &visited,
                Some(current),
                &stack,
                None,
                islands,
                visited_count,
                scans,
            );
            timeline.push(
                pop_state,
                "Pop",
                format!(
                    "Pop ({}) from the stack and inspect its four neighbors.",
                    grid_sublabel(current)
                ),
                Some(4),
            );
            for neighbor in grid_neighbors(current) {
                scans += 1;
                if cells.get(neighbor).copied().unwrap_or(0) == 1
                    && !visited.get(neighbor).copied().unwrap_or(false)
                {
                    if let Some(slot) = visited.get_mut(neighbor) {
                        *slot = true;
                    }
                    visited_count += 1;
                    stack.push(neighbor);
                    let discover_state = islands_state(
                        cells,
                        &visited,
                        Some(current),
                        &stack,
                        Some((current, neighbor)),
                        islands,
                        visited_count,
                        scans,
                    );
                    timeline.push(
                        discover_state,
                        "Discover",
                        format!(
                            "Neighbor ({}) is unvisited land: mark it visited and push it onto the stack.",
                            grid_sublabel(neighbor)
                        ),
                        Some(4),
                    );
                }
            }
        }
        let complete_state = islands_state(
            cells,
            &visited,
            None,
            &stack,
            None,
            islands,
            visited_count,
            scans,
        );
        timeline.push(
            complete_state,
            "Island done",
            format!("Island #{islands} is fully flooded; continue scanning for unvisited land."),
            Some(5),
        );
    }

    let final_state = islands_state(
        cells,
        &visited,
        None,
        &stack,
        None,
        islands,
        visited_count,
        scans,
    );
    timeline.push(
        final_state,
        "Done",
        format!("All cells scanned in O(R × C) time; found {islands} island(s)."),
        None,
    );
    timeline
}

fn orange_scene(
    cells: &[u8; GRID_LEN],
    current: Option<usize>,
    packet: Option<(usize, usize)>,
) -> GraphScene {
    let labels: Vec<String> = cells
        .iter()
        .map(|&cell| {
            match cell {
                2 => "R",
                1 => "F",
                _ => ".",
            }
            .to_string()
        })
        .collect();
    let sublabels: Vec<String> = (0..GRID_LEN).map(grid_sublabel).collect();
    let tones: Vec<NodeTone> = cells
        .iter()
        .enumerate()
        .map(|(idx, &cell)| {
            if current == Some(idx) {
                NodeTone::Active
            } else {
                match cell {
                    2 => NodeTone::Danger,
                    1 => NodeTone::Warn,
                    _ => NodeTone::Neutral,
                }
            }
        })
        .collect();
    let grid_packet = packet.map(|(from, to)| (from, to, "rot", NodeTone::Danger));
    grid_scene(&labels, &sublabels, &tones, grid_packet)
}

#[allow(clippy::too_many_arguments)]
fn orange_state(
    cells: &[u8; GRID_LEN],
    current: Option<usize>,
    packet: Option<(usize, usize)>,
    queue: &VecDeque<usize>,
    minutes: u32,
    fresh: usize,
    processed: usize,
    scans: usize,
    answer: impl Into<String>,
) -> GraphState {
    GraphState {
        scene: orange_scene(cells, current, packet),
        frontier_kind: FrontierKind::Queue,
        frontier: grid_frontier_queue(queue),
        info: vec![
            GraphInfoEntry::new("Minutes", minutes.to_string()),
            GraphInfoEntry::new("Fresh left", fresh.to_string()),
            GraphInfoEntry::new("Queue", queue.len().to_string()),
        ],
        visited: processed,
        scans,
        answer: answer.into(),
    }
}

/// Multi-source BFS result: minutes needed, or `None` if fresh oranges remain unreachable.
#[must_use]
pub fn rotting_oranges_minutes(cells: &[u8; GRID_LEN]) -> Option<u32> {
    let mut grid = *cells;
    let mut queue = VecDeque::new();
    let mut fresh = 0usize;
    for (idx, &cell) in grid.iter().enumerate() {
        match cell {
            2 => queue.push_back(idx),
            1 => fresh += 1,
            _ => {}
        }
    }
    let mut minutes = 0u32;
    while !queue.is_empty() && fresh > 0 {
        let level = queue.len();
        let mut newly = 0usize;
        for _ in 0..level {
            let Some(current) = queue.pop_front() else {
                break;
            };
            for neighbor in grid_neighbors(current) {
                if grid.get(neighbor).copied().unwrap_or(0) == 1 {
                    if let Some(slot) = grid.get_mut(neighbor) {
                        *slot = 2;
                    }
                    fresh -= 1;
                    newly += 1;
                    queue.push_back(neighbor);
                }
            }
        }
        if newly == 0 {
            break;
        }
        minutes += 1;
    }
    (fresh == 0).then_some(minutes)
}

/// Builds the multi-source BFS timeline for Rotting Oranges.
#[must_use]
pub fn build_rotting_oranges_timeline(cells: &[u8; GRID_LEN]) -> Timeline<GraphState> {
    let mut timeline = Timeline::new();
    let mut grid = *cells;
    let mut queue = VecDeque::new();
    let mut fresh = 0usize;
    let mut rotten = 0usize;
    for (idx, &cell) in grid.iter().enumerate() {
        match cell {
            2 => {
                queue.push_back(idx);
                rotten += 1;
            }
            1 => fresh += 1,
            _ => {}
        }
    }
    let mut minutes = 0u32;
    let mut processed = 0usize;
    let mut scans = 0usize;

    let initial = orange_state(
        &grid,
        None,
        None,
        &queue,
        minutes,
        fresh,
        processed,
        scans,
        if fresh == 0 { "0" } else { "—" },
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Enqueue all {rotten} rotten orange(s) at once; {fresh} fresh orange(s) remain. Each BFS level is one minute."
        ),
        Some(0),
    );

    while !queue.is_empty() && fresh > 0 {
        let level = queue.len();
        let mut newly = 0usize;
        for _ in 0..level {
            let Some(current) = queue.pop_front() else {
                break;
            };
            processed += 1;
            let pop_state = orange_state(
                &grid,
                Some(current),
                None,
                &queue,
                minutes,
                fresh,
                processed,
                scans,
                "—",
            );
            timeline.push(
                pop_state,
                "Pop",
                format!(
                    "Minute {}: pop ({}); check its four neighbors for fresh oranges.",
                    minutes + 1,
                    grid_sublabel(current)
                ),
                Some(3),
            );
            for neighbor in grid_neighbors(current) {
                scans += 1;
                if grid.get(neighbor).copied().unwrap_or(0) == 1 {
                    if let Some(slot) = grid.get_mut(neighbor) {
                        *slot = 2;
                    }
                    fresh -= 1;
                    newly += 1;
                    queue.push_back(neighbor);
                    let infect_state = orange_state(
                        &grid,
                        Some(current),
                        Some((current, neighbor)),
                        &queue,
                        minutes,
                        fresh,
                        processed,
                        scans,
                        "—",
                    );
                    timeline.push(
                        infect_state,
                        "Infect",
                        format!(
                            "Rot spreads from ({}) to fresh neighbor ({}); enqueue it. Fresh left: {fresh}.",
                            grid_sublabel(current),
                            grid_sublabel(neighbor)
                        ),
                        Some(4),
                    );
                }
            }
        }
        if newly > 0 {
            minutes += 1;
            let minute_state = orange_state(
                &grid,
                None,
                None,
                &queue,
                minutes,
                fresh,
                processed,
                scans,
                if fresh == 0 {
                    minutes.to_string()
                } else {
                    "—".to_string()
                },
            );
            timeline.push(
                minute_state,
                "Minute",
                format!(
                    "Minute {minutes} complete: {newly} orange(s) rotted, {fresh} fresh orange(s) remain."
                ),
                Some(5),
            );
        }
    }

    let answer = if fresh == 0 {
        minutes.to_string()
    } else {
        "-1".to_string()
    };
    let final_state = orange_state(
        &grid,
        None,
        None,
        &queue,
        0,
        fresh,
        processed,
        scans,
        minutes.to_string(),
    );
    let mut final_state = final_state;
    final_state.answer = answer.clone();
    final_state.info = vec![
        GraphInfoEntry::new("Minutes", minutes.to_string()),
        GraphInfoEntry::new("Fresh left", fresh.to_string()),
        GraphInfoEntry::new("Elapsed", minutes.to_string()),
    ];
    timeline.push(
        final_state,
        "Done",
        if fresh == 0 {
            format!("Every orange has rotted; the process took {minutes} minute(s).")
        } else {
            format!("{fresh} fresh orange(s) are unreachable behind empty cells; return -1.")
        },
        None,
    );
    timeline
}

const COURSE_IDS: [&str; 6] = ["c0", "c1", "c2", "c3", "c4", "c5"];
const COURSE_LABELS: [&str; 6] = ["0", "1", "2", "3", "4", "5"];
const COURSE_EDGES: [(usize, usize); 5] = [(0, 1), (0, 2), (1, 3), (2, 3), (4, 5)];
const COURSE_EDGE_IDS: [&str; 5] = ["ce0", "ce1", "ce2", "ce3", "ce4"];
const COURSE_POSITIONS: [(f64, f64); 6] = [
    (95.0, 105.0),
    (290.0, 75.0),
    (290.0, 225.0),
    (500.0, 150.0),
    (95.0, 330.0),
    (330.0, 350.0),
];
const COURSE_OFFSETS: [f64; 5] = [-18.0, 18.0, -16.0, 16.0, 20.0];

fn course_scene(
    order: &[usize],
    current: Option<usize>,
    indeg: &[usize; 6],
    queue: &VecDeque<usize>,
    packet: Option<(usize, &'static str, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(6);
    for (idx, &id) in COURSE_IDS.iter().enumerate() {
        let (x, y) = COURSE_POSITIONS.get(idx).copied().unwrap_or((0.0, 0.0));
        let degree = indeg.get(idx).copied().unwrap_or(0);
        let tone = if current == Some(idx) {
            NodeTone::Active
        } else if order.contains(&idx) {
            NodeTone::Success
        } else if queue.contains(&idx) || degree == 0 {
            NodeTone::Accent
        } else {
            NodeTone::Neutral
        };
        nodes.push(GraphNode {
            id,
            label: format!("Course {}", COURSE_LABELS.get(idx).copied().unwrap_or("?")),
            sublabel: Some(format!("indeg {degree}")),
            x,
            y,
            tone,
        });
    }
    let mut edges = Vec::with_capacity(COURSE_EDGES.len());
    for (idx, &(from_idx, to_idx)) in COURSE_EDGES.iter().enumerate() {
        if let (Some(id), Some(from), Some(to)) = (
            COURSE_EDGE_IDS.get(idx),
            COURSE_IDS.get(from_idx),
            COURSE_IDS.get(to_idx),
        ) {
            edges.push(make_edge(
                id,
                from,
                to,
                None,
                COURSE_OFFSETS.get(idx).copied().unwrap_or(0.0),
            ));
        }
    }
    let mut scene = GraphScene {
        width: 700.0,
        height: 440.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((edge_idx, label, tone)) = packet
        && let Some(id) = COURSE_EDGE_IDS.get(edge_idx).copied()
    {
        focus_edge(&mut scene, id, label, tone, 0.55);
    }
    scene
}

fn course_order_text(order: &[usize]) -> String {
    if order.is_empty() {
        return "—".to_string();
    }
    order
        .iter()
        .filter_map(|&idx| COURSE_LABELS.get(idx).copied())
        .collect::<Vec<_>>()
        .join(" → ")
}

#[allow(clippy::too_many_arguments)]
fn course_state(
    order: &[usize],
    current: Option<usize>,
    indeg: &[usize; 6],
    queue: &VecDeque<usize>,
    packet: Option<(usize, &'static str, NodeTone)>,
    scans: usize,
    answer: impl Into<String>,
) -> GraphState {
    GraphState {
        scene: course_scene(order, current, indeg, queue, packet),
        frontier_kind: FrontierKind::Queue,
        frontier: frontier_from_queue(queue, &COURSE_LABELS),
        info: vec![
            GraphInfoEntry::new("Processed", format!("{}/{}", order.len(), COURSE_IDS.len())),
            GraphInfoEntry::new("Order", course_order_text(order)),
            GraphInfoEntry::new("Queue", queue.len().to_string()),
        ],
        visited: order.len(),
        scans,
        answer: answer.into(),
    }
}

/// Builds Kahn's topological-sort timeline for Course Schedule.
#[must_use]
pub fn build_course_schedule_timeline() -> Timeline<GraphState> {
    let mut timeline = Timeline::new();
    let mut indeg = [0usize; 6];
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); 6];
    for (edge_idx, &(from, to)) in COURSE_EDGES.iter().enumerate() {
        if let Some(slot) = indeg.get_mut(to) {
            *slot += 1;
        }
        if let Some(list) = adj.get_mut(from) {
            list.push((to, edge_idx));
        }
    }
    let mut queue = VecDeque::new();
    for (idx, &degree) in indeg.iter().enumerate() {
        if degree == 0 {
            queue.push_back(idx);
        }
    }
    let mut order: Vec<usize> = Vec::new();
    let mut scans = 0usize;

    let initial = course_state(&order, None, &indeg, &queue, None, scans, "—");
    timeline.push(
        initial,
        "Initial",
        "Compute in-degrees from prerequisite edges, then enqueue every course with in-degree 0.",
        Some(0),
    );

    while let Some(u) = queue.pop_front() {
        let pop_state = course_state(&order, Some(u), &indeg, &queue, None, scans, "—");
        timeline.push(
            pop_state,
            "Pop",
            format!(
                "Dequeue course {}; its incoming prerequisites are all satisfied.",
                COURSE_LABELS.get(u).copied().unwrap_or("?")
            ),
            Some(2),
        );

        let outgoing = adj.get(u).cloned().unwrap_or_default();
        for (v, edge_idx) in outgoing {
            scans += 1;
            if let Some(slot) = indeg.get_mut(v) {
                *slot = slot.saturating_sub(1);
            }
            let unlocked = indeg.get(v).copied().unwrap_or(0) == 0;
            if unlocked {
                queue.push_back(v);
            }
            let packet = Some((edge_idx, "cut", NodeTone::Warn));
            let remove_state = course_state(&order, Some(u), &indeg, &queue, packet, scans, "—");
            timeline.push(
                remove_state,
                if unlocked { "Unlock" } else { "Remove edge" },
                format!(
                    "Remove edge {} → {}: in-degree drops to {}{}.",
                    COURSE_LABELS.get(u).copied().unwrap_or("?"),
                    COURSE_LABELS.get(v).copied().unwrap_or("?"),
                    indeg.get(v).copied().unwrap_or(0),
                    if unlocked {
                        "; now 0, so enqueue it"
                    } else {
                        ""
                    }
                ),
                Some(4),
            );
        }
        order.push(u);
        let processed_state = course_state(&order, None, &indeg, &queue, None, scans, "—");
        timeline.push(
            processed_state,
            "Output",
            format!(
                "Append course {} to the topological order at position {}.",
                COURSE_LABELS.get(u).copied().unwrap_or("?"),
                order.len()
            ),
            Some(2),
        );
    }

    let answer = if order.len() == COURSE_IDS.len() {
        course_order_text(&order)
    } else {
        "Impossible (cycle)".to_string()
    };
    let mut final_state = course_state(&order, None, &indeg, &queue, None, scans, answer.clone());
    final_state.info = vec![
        GraphInfoEntry::new("Processed", format!("{}/{}", order.len(), COURSE_IDS.len())),
        GraphInfoEntry::new("Order", answer.clone()),
        GraphInfoEntry::new("Queue", "0"),
    ];
    let acyclic = order.len() == COURSE_IDS.len();
    timeline.push(
        final_state,
        "Done",
        if acyclic {
            format!("All courses processed; one valid prerequisite order is {answer}.")
        } else {
            "Some courses still have positive in-degree, so a cycle makes the schedule impossible."
                .to_string()
        },
        None,
    );
    timeline
}

const WORD_IDS: [&str; 7] = ["w0", "w1", "w2", "w3", "w4", "w5", "w6"];
const WORD_LABELS: [&str; 7] = ["hit", "hot", "dot", "lot", "dog", "log", "cog"];
const WORD_LINKS: [(usize, usize); 9] = [
    (0, 1),
    (1, 2),
    (1, 3),
    (2, 4),
    (2, 3),
    (3, 5),
    (4, 5),
    (4, 6),
    (5, 6),
];
const WORD_EDGE_IDS: [&str; 9] = [
    "we0", "we1", "we2", "we3", "we4", "we5", "we6", "we7", "we8",
];
const WORD_POSITIONS: [(f64, f64); 7] = [
    (85.0, 215.0),
    (205.0, 215.0),
    (330.0, 105.0),
    (330.0, 325.0),
    (470.0, 105.0),
    (470.0, 325.0),
    (620.0, 215.0),
];

fn word_depth_text(depth: Option<u32>) -> String {
    depth.map_or_else(|| "—".to_string(), |d| format!("d={d}"))
}

fn word_scene(
    processed: &[usize],
    queue: &VecDeque<usize>,
    current: Option<usize>,
    depth: &[Option<u32>; 7],
    packet: Option<(usize, &'static str, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(7);
    for (idx, &id) in WORD_IDS.iter().enumerate() {
        let (x, y) = WORD_POSITIONS.get(idx).copied().unwrap_or((0.0, 0.0));
        let tone = if current == Some(idx) {
            NodeTone::Active
        } else if processed.contains(&idx) {
            NodeTone::Success
        } else if queue.contains(&idx) {
            NodeTone::Accent
        } else if idx == 6 {
            NodeTone::Warn
        } else {
            NodeTone::Neutral
        };
        nodes.push(GraphNode {
            id,
            label: WORD_LABELS.get(idx).copied().unwrap_or("?").to_string(),
            sublabel: Some(word_depth_text(depth.get(idx).copied().flatten())),
            x,
            y,
            tone,
        });
    }
    let mut edges = Vec::with_capacity(WORD_LINKS.len());
    for (idx, &(from_idx, to_idx)) in WORD_LINKS.iter().enumerate() {
        if let (Some(id), Some(from), Some(to)) = (
            WORD_EDGE_IDS.get(idx),
            WORD_IDS.get(from_idx),
            WORD_IDS.get(to_idx),
        ) {
            let offset = if idx % 2 == 0 { -16.0 } else { 16.0 };
            edges.push(make_edge(id, from, to, None, offset));
        }
    }
    let mut scene = GraphScene {
        width: 700.0,
        height: 440.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((edge_idx, label, tone)) = packet
        && let Some(id) = WORD_EDGE_IDS.get(edge_idx).copied()
    {
        focus_edge(&mut scene, id, label, tone, 0.55);
    }
    scene
}

fn word_frontier(queue: &VecDeque<usize>, depth: &[Option<u32>; 7]) -> Vec<FrontierEntry> {
    queue
        .iter()
        .enumerate()
        .map(|(pos, &idx)| {
            FrontierEntry::new(
                WORD_LABELS.get(idx).copied().unwrap_or("?"),
                word_depth_text(depth.get(idx).copied().flatten()),
                pos == 0,
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn word_state(
    processed: &[usize],
    queue: &VecDeque<usize>,
    current: Option<usize>,
    depth: &[Option<u32>; 7],
    packet: Option<(usize, &'static str, NodeTone)>,
    scans: usize,
    answer: impl Into<String>,
) -> GraphState {
    let current_depth = current
        .and_then(|idx| depth.get(idx).copied().flatten())
        .map_or_else(|| "—".to_string(), |d| d.to_string());
    GraphState {
        scene: word_scene(processed, queue, current, depth, packet),
        frontier_kind: FrontierKind::Queue,
        frontier: word_frontier(queue, depth),
        info: vec![
            GraphInfoEntry::new(
                "Explored",
                format!("{}/{}", processed.len(), WORD_IDS.len()),
            ),
            GraphInfoEntry::new("Queue", queue.len().to_string()),
            GraphInfoEntry::new("Current depth", current_depth),
        ],
        visited: processed.len(),
        scans,
        answer: answer.into(),
    }
}

/// Builds the BFS shortest-transformation timeline for Word Ladder.
#[must_use]
pub fn build_word_ladder_timeline() -> Timeline<GraphState> {
    let mut timeline = Timeline::new();
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); WORD_LABELS.len()];
    for (edge_idx, &(from, to)) in WORD_LINKS.iter().enumerate() {
        if let Some(list) = adj.get_mut(from) {
            list.push((to, edge_idx));
        }
        if let Some(list) = adj.get_mut(to) {
            list.push((from, edge_idx));
        }
    }
    let mut visited = [false; 7];
    visited[0] = true;
    let mut depth: [Option<u32>; 7] = [None; 7];
    depth[0] = Some(0);
    let mut parent: [Option<usize>; 7] = [None; 7];
    let mut queue = VecDeque::new();
    queue.push_back(0);
    let mut processed: Vec<usize> = Vec::new();
    let mut scans = 0usize;
    let mut found = false;

    let initial = word_state(&processed, &queue, None, &depth, None, scans, "—");
    timeline.push(
        initial,
        "Initial",
        "Begin at \"hit\"; each edge changes exactly one letter. BFS guarantees the first path to \"cog\" is shortest.",
        Some(0),
    );

    while let Some(u) = queue.pop_front() {
        processed.push(u);
        let word = WORD_LABELS.get(u).copied().unwrap_or("?");
        let d = depth.get(u).copied().flatten().unwrap_or(0);
        let pop_state = word_state(&processed, &queue, Some(u), &depth, None, scans, "—");
        timeline.push(
            pop_state,
            "Pop",
            format!("Dequeue \"{word}\" at depth {d}; explore one-letter neighbors."),
            Some(2),
        );
        if u == 6 {
            found = true;
            timeline.push(
                word_state(&processed, &queue, Some(u), &depth, None, scans, "cog"),
                "Target",
                "Dequeued \"cog\": its parent chain is the shortest transformation sequence.",
                Some(3),
            );
            break;
        }
        let neighbors = adj.get(u).cloned().unwrap_or_default();
        for (v, edge_idx) in neighbors {
            scans += 1;
            if visited.get(v).copied().unwrap_or(false) {
                continue;
            }
            if let Some(slot) = visited.get_mut(v) {
                *slot = true;
            }
            parent[v] = Some(u);
            let next_depth = d.saturating_add(1);
            depth[v] = Some(next_depth);
            queue.push_back(v);
            let next_word = WORD_LABELS.get(v).copied().unwrap_or("?");
            let packet = Some((edge_idx, "BFS", NodeTone::Warn));
            let discover_state =
                word_state(&processed, &queue, Some(u), &depth, packet, scans, "—");
            timeline.push(
                discover_state,
                "Discover",
                format!(
                    "\"{word}\" → \"{next_word}\" changes one letter; enqueue at depth {next_depth}."
                ),
                Some(5),
            );
        }
    }

    let path = if found {
        let mut reversed = Vec::new();
        let mut cursor = Some(6usize);
        while let Some(node) = cursor {
            reversed.push(node);
            if reversed.len() > WORD_LABELS.len() {
                break;
            }
            cursor = parent.get(node).copied().flatten();
        }
        reversed.reverse();
        reversed
    } else {
        Vec::new()
    };
    let answer = if path.is_empty() {
        "0".to_string()
    } else {
        path.iter()
            .filter_map(|&idx| WORD_LABELS.get(idx).copied())
            .collect::<Vec<_>>()
            .join(" → ")
    };
    let mut final_state = word_state(
        &processed,
        &queue,
        None,
        &depth,
        None,
        scans,
        answer.clone(),
    );
    final_state.info = vec![
        GraphInfoEntry::new(
            "Explored",
            format!("{}/{}", processed.len(), WORD_LABELS.len()),
        ),
        GraphInfoEntry::new("Shortest path", answer.clone()),
        GraphInfoEntry::new("Transformations", path.len().saturating_sub(1).to_string()),
    ];
    timeline.push(
        final_state,
        "Done",
        if path.is_empty() {
            "\"cog\" is unreachable from \"hit\"; BFS exhausts the component and returns 0."
                .to_string()
        } else {
            format!(
                "Shortest ladder uses {} transformation(s): {answer}.",
                path.len().saturating_sub(1)
            )
        },
        None,
    );
    timeline
}

const NET_IDS: [&str; 5] = ["n0", "n1", "n2", "n3", "n4"];
const NET_LABELS: [&str; 5] = ["1", "2", "3", "4", "5"];
const NET_EDGES: [(usize, usize, u32); 7] = [
    (0, 1, 4),
    (0, 2, 2),
    (2, 1, 1),
    (1, 3, 5),
    (2, 3, 8),
    (3, 4, 2),
    (1, 4, 10),
];
const NET_EDGE_IDS: [&str; 7] = ["ne0", "ne1", "ne2", "ne3", "ne4", "ne5", "ne6"];
const NET_POSITIONS: [(f64, f64); 5] = [
    (90.0, 215.0),
    (280.0, 90.0),
    (280.0, 340.0),
    (485.0, 150.0),
    (620.0, 325.0),
];
const NET_OFFSETS: [f64; 7] = [-20.0, 20.0, 15.0, -15.0, 15.0, -20.0, 30.0];

fn net_scene(
    dist: &[Option<u32>; 5],
    settled: &[bool; 5],
    current: Option<usize>,
    packet: Option<(usize, String, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(5);
    for (idx, &id) in NET_IDS.iter().enumerate() {
        let (x, y) = NET_POSITIONS.get(idx).copied().unwrap_or((0.0, 0.0));
        let distance = dist.get(idx).copied().flatten();
        let tone = if current == Some(idx) {
            NodeTone::Active
        } else if settled.get(idx).copied().unwrap_or(false) {
            NodeTone::Success
        } else if distance.is_some() {
            NodeTone::Warn
        } else {
            NodeTone::Neutral
        };
        nodes.push(GraphNode {
            id,
            label: NET_LABELS.get(idx).copied().unwrap_or("?").to_string(),
            sublabel: Some(match distance {
                Some(value) => format!("d={value}"),
                None => "d=∞".to_string(),
            }),
            x,
            y,
            tone,
        });
    }
    let mut edges = Vec::with_capacity(NET_EDGES.len());
    for (idx, &(from_idx, to_idx, weight)) in NET_EDGES.iter().enumerate() {
        if let (Some(id), Some(from), Some(to)) = (
            NET_EDGE_IDS.get(idx),
            NET_IDS.get(from_idx),
            NET_IDS.get(to_idx),
        ) {
            edges.push(make_edge(
                id,
                from,
                to,
                Some(weight.to_string()),
                NET_OFFSETS.get(idx).copied().unwrap_or(0.0),
            ));
        }
    }
    let mut scene = GraphScene {
        width: 700.0,
        height: 440.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((edge_idx, label, tone)) = packet
        && let Some(id) = NET_EDGE_IDS.get(edge_idx).copied()
    {
        focus_edge(&mut scene, id, label, tone, 0.55);
    }
    scene
}

fn net_frontier(
    dist: &[Option<u32>; 5],
    settled: &[bool; 5],
    heap: &BinaryHeap<Reverse<(u32, usize)>>,
) -> Vec<FrontierEntry> {
    let mut entries: Vec<(u32, usize)> = heap
        .iter()
        .filter_map(|Reverse((distance, node))| {
            let current = dist.get(*node).copied().flatten();
            if settled.get(*node).copied().unwrap_or(false) || current != Some(*distance) {
                None
            } else {
                Some((*distance, *node))
            }
        })
        .collect();
    entries.sort_unstable();
    entries
        .iter()
        .enumerate()
        .map(|(pos, &(distance, node))| {
            FrontierEntry::new(
                NET_LABELS.get(node).copied().unwrap_or("?"),
                format!("d={distance}"),
                pos == 0,
            )
        })
        .collect()
}

fn net_state(
    dist: &[Option<u32>; 5],
    settled: &[bool; 5],
    current: Option<usize>,
    heap: &BinaryHeap<Reverse<(u32, usize)>>,
    packet: Option<(usize, String, NodeTone)>,
    scans: usize,
    answer: impl Into<String>,
) -> GraphState {
    let settled_count = settled.iter().filter(|&&done| done).count();
    let max_distance = dist
        .iter()
        .enumerate()
        .filter(|(idx, _)| settled.get(*idx).copied().unwrap_or(false))
        .filter_map(|(_, value)| *value)
        .max()
        .unwrap_or(0);
    GraphState {
        scene: net_scene(dist, settled, current, packet),
        frontier_kind: FrontierKind::MinHeap,
        frontier: net_frontier(dist, settled, heap),
        info: vec![
            GraphInfoEntry::new("Settled", format!("{settled_count}/{}", NET_IDS.len())),
            GraphInfoEntry::new("Max settled d", max_distance.to_string()),
            GraphInfoEntry::new(
                "Heap entries",
                net_frontier(dist, settled, heap).len().to_string(),
            ),
        ],
        visited: settled_count,
        scans,
        answer: answer.into(),
    }
}

/// Builds Dijkstra's shortest-path timeline for Network Delay Time.
#[must_use]
pub fn build_network_delay_timeline() -> Timeline<GraphState> {
    let mut timeline = Timeline::new();
    let mut dist: [Option<u32>; 5] = [None; 5];
    dist[0] = Some(0);
    let mut settled = [false; 5];
    let mut heap: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
    heap.push(Reverse((0, 0)));
    let mut scans = 0usize;
    let mut adjacency: Vec<Vec<(usize, usize, u32)>> = vec![Vec::new(); 5];
    for (edge_idx, &(from, to, weight)) in NET_EDGES.iter().enumerate() {
        if let Some(list) = adjacency.get_mut(from) {
            list.push((to, edge_idx, weight));
        }
    }

    let initial = net_state(&dist, &settled, None, &heap, None, scans, "—");
    timeline.push(
        initial,
        "Initial",
        "Source is node 1 at distance 0. The min-heap always pops the closest unsettled node next.",
        Some(0),
    );

    while let Some(Reverse((d, u))) = heap.pop() {
        if settled.get(u).copied().unwrap_or(false) || dist.get(u).copied().flatten() != Some(d) {
            continue;
        }
        if let Some(slot) = settled.get_mut(u) {
            *slot = true;
        }
        let u_label = NET_LABELS.get(u).copied().unwrap_or("?");
        let settle_state = net_state(&dist, &settled, Some(u), &heap, None, scans, "—");
        timeline.push(
            settle_state,
            "Settle",
            format!("Pop node {u_label} at distance {d}; no future path can beat it."),
            Some(2),
        );

        let outgoing = adjacency.get(u).cloned().unwrap_or_default();
        for (v, edge_idx, weight) in outgoing {
            scans += 1;
            let nd = d.saturating_add(weight);
            let old = dist.get(v).copied().flatten();
            let improved = old.is_none_or(|existing| nd < existing);
            let old_text = old.map_or_else(|| "∞".to_string(), |value| value.to_string());
            if improved {
                if let Some(slot) = dist.get_mut(v) {
                    *slot = Some(nd);
                }
                heap.push(Reverse((nd, v)));
            }
            let packet = Some((edge_idx, format!("+{weight}"), NodeTone::Warn));
            let relax_state = net_state(&dist, &settled, Some(u), &heap, packet, scans, "—");
            let v_label = NET_LABELS.get(v).copied().unwrap_or("?");
            timeline.push(
                relax_state,
                if improved { "Relax" } else { "Keep" },
                if improved {
                    format!(
                        "Relax {u_label} → {v_label}: {d} + {weight} = {nd} < {old_text}; update distance and push into the min-heap."
                    )
                } else {
                    format!(
                        "Check {u_label} → {v_label}: {d} + {weight} = {nd} ≥ {old_text}; keep the existing distance."
                    )
                },
                Some(4),
            );
        }
    }

    let all_reached = dist.iter().all(Option::is_some);
    let max_delay = dist.iter().flatten().max().copied().unwrap_or(0);
    let answer = if all_reached {
        max_delay.to_string()
    } else {
        "-1".to_string()
    };
    let mut final_state = net_state(&dist, &settled, None, &heap, None, scans, answer.clone());
    final_state.info = vec![
        GraphInfoEntry::new(
            "Settled",
            format!(
                "{}/{}",
                settled.iter().filter(|&&done| done).count(),
                NET_IDS.len()
            ),
        ),
        GraphInfoEntry::new("Max delay", answer.clone()),
        GraphInfoEntry::new("Source", "1"),
    ];
    timeline.push(
        final_state,
        "Done",
        if all_reached {
            format!(
                "All {0} nodes received the signal; the maximum shortest-path delay is {answer}.",
                NET_IDS.len()
            )
        } else {
            "At least one node is unreachable from node 1; return -1.".to_string()
        },
        None,
    );
    timeline
}

const TREE_IDS: [&str; 7] = ["t0", "t1", "t2", "t3", "t4", "t5", "t6"];
const TREE_LABELS: [&str; 7] = ["6", "2", "8", "0", "4", "7", "9"];
const TREE_LINKS: [(usize, usize); 6] = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)];
const TREE_EDGE_IDS: [&str; 6] = ["te0", "te1", "te2", "te3", "te4", "te5"];
const TREE_CHILDREN: [[Option<usize>; 2]; 7] = [
    [Some(1), Some(2)],
    [Some(3), Some(4)],
    [Some(5), Some(6)],
    [None, None],
    [None, None],
    [None, None],
    [None, None],
];
const TREE_POSITIONS: [(f64, f64); 7] = [
    (350.0, 70.0),
    (180.0, 200.0),
    (520.0, 200.0),
    (75.0, 335.0),
    (285.0, 335.0),
    (435.0, 335.0),
    (625.0, 335.0),
];
const TREE_OFFSETS: [f64; 6] = [-18.0, 18.0, -14.0, 14.0, -14.0, 14.0];
const LCA_P: usize = 3;
const LCA_Q: usize = 4;

/// Returns the representative lowest-common-ancestor node index for values 0 and 4.
#[must_use]
pub const fn lowest_common_ancestor_index() -> usize {
    1
}

fn tree_edge_idx(from: usize, to: usize) -> Option<usize> {
    TREE_LINKS
        .iter()
        .position(|&(a, b)| (a == from && b == to) || (a == to && b == from))
}

fn lca_scene(
    entered: &[usize],
    stack: &[usize],
    current: Option<usize>,
    p_found: bool,
    q_found: bool,
    lca: Option<usize>,
    packet: Option<(usize, &'static str, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(7);
    for (idx, &id) in TREE_IDS.iter().enumerate() {
        let (x, y) = TREE_POSITIONS.get(idx).copied().unwrap_or((0.0, 0.0));
        let sublabel = match idx {
            0 => "root",
            1 => "left",
            2 => "right",
            3 => "p",
            4 => "q",
            5 => "left",
            _ => "right",
        };
        let tone = if lca == Some(idx) {
            NodeTone::Success
        } else if current == Some(idx) {
            NodeTone::Active
        } else if (idx == LCA_P && p_found) || (idx == LCA_Q && q_found) {
            NodeTone::Success
        } else if stack.contains(&idx) {
            NodeTone::Accent
        } else if entered.contains(&idx) {
            NodeTone::Warn
        } else {
            NodeTone::Neutral
        };
        nodes.push(GraphNode {
            id,
            label: TREE_LABELS.get(idx).copied().unwrap_or("?").to_string(),
            sublabel: Some(sublabel.to_string()),
            x,
            y,
            tone,
        });
    }
    let mut edges = Vec::with_capacity(TREE_LINKS.len());
    for (idx, &(from_idx, to_idx)) in TREE_LINKS.iter().enumerate() {
        if let (Some(id), Some(from), Some(to)) = (
            TREE_EDGE_IDS.get(idx),
            TREE_IDS.get(from_idx),
            TREE_IDS.get(to_idx),
        ) {
            edges.push(make_edge(
                id,
                from,
                to,
                None,
                TREE_OFFSETS.get(idx).copied().unwrap_or(0.0),
            ));
        }
    }
    let mut scene = GraphScene {
        width: 700.0,
        height: 420.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((edge_idx, label, tone)) = packet
        && let Some(id) = TREE_EDGE_IDS.get(edge_idx).copied()
    {
        focus_edge(&mut scene, id, label, tone, 0.55);
    }
    scene
}

fn lca_found_text(p_found: bool, q_found: bool) -> &'static str {
    match (p_found, q_found) {
        (false, false) => "none",
        (true, false) => "p",
        (false, true) => "q",
        (true, true) => "p + q",
    }
}

#[allow(clippy::too_many_arguments)]
fn lca_state(
    entered: &[usize],
    stack: &[usize],
    current: Option<usize>,
    p_found: bool,
    q_found: bool,
    lca: Option<usize>,
    packet: Option<(usize, &'static str, NodeTone)>,
    scans: usize,
    answer: impl Into<String>,
) -> GraphState {
    let stack_text = if stack.is_empty() {
        "—".to_string()
    } else {
        stack
            .iter()
            .filter_map(|&idx| TREE_LABELS.get(idx).copied())
            .collect::<Vec<_>>()
            .join(" → ")
    };
    GraphState {
        scene: lca_scene(entered, stack, current, p_found, q_found, lca, packet),
        frontier_kind: FrontierKind::Stack,
        frontier: stack
            .iter()
            .enumerate()
            .map(|(pos, &idx)| {
                FrontierEntry::new(
                    TREE_LABELS.get(idx).copied().unwrap_or("?"),
                    "",
                    pos + 1 == stack.len(),
                )
            })
            .collect(),
        info: vec![
            GraphInfoEntry::new("Stack", stack_text),
            GraphInfoEntry::new("Found", lca_found_text(p_found, q_found)),
            GraphInfoEntry::new("Visited", format!("{}/{}", entered.len(), TREE_IDS.len())),
        ],
        visited: entered.len(),
        scans,
        answer: answer.into(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DfsOutcome {
    None,
    Found(usize),
    Lca(usize),
}

struct LcaRunner {
    timeline: Timeline<GraphState>,
    entered: Vec<usize>,
    stack: Vec<usize>,
    scans: usize,
    p_found: bool,
    q_found: bool,
    lca: Option<usize>,
}

impl LcaRunner {
    fn push_snapshot(
        &mut self,
        phase: &'static str,
        narration: String,
        pseudocode_line: Option<usize>,
        current: Option<usize>,
        packet: Option<(usize, &'static str, NodeTone)>,
    ) {
        let answer = self
            .lca
            .and_then(|idx| TREE_LABELS.get(idx).copied())
            .unwrap_or("—");
        let state = lca_state(
            &self.entered,
            &self.stack,
            current,
            self.p_found,
            self.q_found,
            self.lca,
            packet,
            self.scans,
            answer,
        );
        self.timeline.push(state, phase, narration, pseudocode_line);
    }

    fn dfs(&mut self, node: usize, parent: Option<usize>) -> DfsOutcome {
        self.entered.push(node);
        self.stack.push(node);
        self.scans += 1;
        let packet = parent
            .and_then(|p| tree_edge_idx(p, node))
            .map(|edge_idx| (edge_idx, "DFS", NodeTone::Warn));
        let label = TREE_LABELS.get(node).copied().unwrap_or("?");
        self.push_snapshot(
            "Enter",
            format!("Enter node {label}; push it on the recursion stack."),
            Some(0),
            Some(node),
            packet,
        );

        if node == LCA_P || node == LCA_Q {
            let target_name = if node == LCA_P { "p" } else { "q" };
            if node == LCA_P {
                self.p_found = true;
            } else {
                self.q_found = true;
            }
            self.push_snapshot(
                "Found",
                format!("Node {label} is target {target_name}; return it to the caller."),
                Some(1),
                Some(node),
                packet,
            );
            self.stack.pop();
            self.scans += 1;
            self.push_snapshot(
                "Return",
                format!("Unwind from target {target_name} ({label}) back to its parent."),
                Some(5),
                Some(node),
                None,
            );
            return DfsOutcome::Found(node);
        }

        let children = TREE_CHILDREN.get(node).copied().unwrap_or([None, None]);
        let mut found: Vec<usize> = Vec::new();
        for child in children.iter().copied().flatten() {
            if self.stack.len() > TREE_IDS.len() {
                break;
            }
            match self.dfs(child, Some(node)) {
                DfsOutcome::Found(target) => found.push(target),
                DfsOutcome::Lca(lca) => {
                    self.stack.pop();
                    self.scans += 1;
                    self.push_snapshot(
                        "Backtrack",
                        format!(
                            "LCA {} already found below; unwind node {label} without exploring its other subtree.",
                            TREE_LABELS.get(lca).copied().unwrap_or("?")
                        ),
                        Some(5),
                        Some(node),
                        None,
                    );
                    return DfsOutcome::Lca(lca);
                }
                DfsOutcome::None => {}
            }
            if found.len() >= 2 {
                break;
            }
        }

        if found.len() >= 2 {
            self.lca = Some(node);
            let left_edge = children
                .first()
                .copied()
                .flatten()
                .and_then(|child| tree_edge_idx(node, child))
                .map(|edge_idx| (edge_idx, "both", NodeTone::Success));
            self.push_snapshot(
                "LCA",
                format!(
                    "Targets arrived from different branches at node {label}; this split point is the lowest common ancestor."
                ),
                Some(3),
                Some(node),
                left_edge,
            );
            self.stack.pop();
            self.scans += 1;
            self.push_snapshot(
                "Return LCA",
                format!("Return LCA {label} upward and stop exploring new branches."),
                Some(4),
                Some(node),
                None,
            );
            return DfsOutcome::Lca(node);
        }

        self.stack.pop();
        self.scans += 1;
        if let Some(&target) = found.first() {
            let target_label = TREE_LABELS.get(target).copied().unwrap_or("?");
            self.push_snapshot(
                "Propagate",
                format!(
                    "Only target {target_label} was found below node {label}; propagate it upward."
                ),
                Some(5),
                Some(node),
                None,
            );
            DfsOutcome::Found(target)
        } else {
            self.push_snapshot(
                "Backtrack",
                format!("No target below node {label}; backtrack to its parent."),
                Some(5),
                Some(node),
                None,
            );
            DfsOutcome::None
        }
    }
}

/// Builds the backtracking DFS timeline for Lowest Common Ancestor of values 0 and 4.
#[must_use]
pub fn build_lca_timeline() -> Timeline<GraphState> {
    let mut runner = LcaRunner {
        timeline: Timeline::new(),
        entered: Vec::new(),
        stack: Vec::new(),
        scans: 0,
        p_found: false,
        q_found: false,
        lca: None,
    };
    runner.push_snapshot(
        "Initial",
        "Find the lowest common ancestor of p = 0 and q = 4. Post-order DFS returns a target as soon as it is found.".to_string(),
        Some(0),
        None,
        None,
    );
    let _ = runner.dfs(0, None);

    let lca_label = runner
        .lca
        .and_then(|idx| TREE_LABELS.get(idx).copied())
        .unwrap_or("?");
    let visited_count = runner.entered.len();
    let state = lca_state(
        &runner.entered,
        &runner.stack,
        runner.lca,
        runner.p_found,
        runner.q_found,
        runner.lca,
        None,
        runner.scans,
        lca_label,
    );
    runner.timeline.push(
        state,
        "Done",
        format!(
            "Targets split at node {lca_label}; the search stops after {visited_count} of {} nodes instead of scanning the whole tree.",
            TREE_IDS.len()
        ),
        None,
    );
    runner.timeline
}

const UF_IDS: [&str; 5] = ["uf0", "uf1", "uf2", "uf3", "uf4"];
const UF_LABELS: [&str; 5] = ["A", "B", "C", "D", "E"];
const UF_EDGES: [(usize, usize); 5] = [(0, 1), (1, 2), (3, 4), (2, 3), (0, 4)];
const UF_EDGE_IDS: [&str; 5] = ["ufe0", "ufe1", "ufe2", "ufe3", "ufe4"];
const UF_OFFSETS: [f64; 5] = [-25.0, 25.0, -25.0, 30.0, -65.0];
const UF_POSITIONS: [(f64, f64); 5] = [
    (80.0, 230.0),
    (230.0, 230.0),
    (380.0, 230.0),
    (530.0, 230.0),
    (645.0, 230.0),
];

fn uf_root(parent: &[usize; 5], mut node: usize) -> usize {
    for _ in 0..UF_LABELS.len() {
        let next = parent.get(node).copied().unwrap_or(node);
        if next == node {
            break;
        }
        node = next;
    }
    node
}

fn uf_find_path(parent: &[usize; 5], start: usize) -> (usize, Vec<usize>) {
    let mut path = vec![start];
    let mut current = start;
    for _ in 0..UF_LABELS.len() {
        let next = parent.get(current).copied().unwrap_or(current);
        if next == current {
            break;
        }
        path.push(next);
        current = next;
    }
    (current, path)
}

fn uf_compress(parent: &mut [usize; 5], path: &[usize], root: usize) {
    for &node in path {
        if let Some(slot) = parent.get_mut(node)
            && node != root
        {
            *slot = root;
        }
    }
}

fn uf_scene(
    parent: &[usize; 5],
    rank: &[usize; 5],
    current: Option<(usize, usize)>,
    roots: Option<(usize, usize)>,
    path: &[usize],
    packet: Option<(usize, &'static str, NodeTone)>,
) -> GraphScene {
    let mut nodes = Vec::with_capacity(5);
    for (idx, &id) in UF_IDS.iter().enumerate() {
        let (x, y) = UF_POSITIONS.get(idx).copied().unwrap_or((0.0, 0.0));
        let root = uf_root(parent, idx);
        let root_label = UF_LABELS.get(root).copied().unwrap_or("?");
        let root_rank = rank.get(root).copied().unwrap_or(0);
        let tone = if current.is_some_and(|(a, b)| idx == a || idx == b)
            && roots.is_some_and(|(ra, rb)| idx == ra || idx == rb)
            && ra_is_root(roots, idx)
        {
            NodeTone::Active
        } else if roots.is_some_and(|(ra, rb)| idx == ra || idx == rb) {
            NodeTone::Accent
        } else if path.contains(&idx) {
            NodeTone::Warn
        } else if current.is_some_and(|(a, b)| idx == a || idx == b) {
            NodeTone::Active
        } else {
            NodeTone::Neutral
        };
        nodes.push(GraphNode {
            id,
            label: UF_LABELS.get(idx).copied().unwrap_or("?").to_string(),
            sublabel: Some(format!("root {root_label} · rank {root_rank}")),
            x,
            y,
            tone,
        });
    }
    let mut edges = Vec::with_capacity(UF_EDGES.len());
    for (idx, &(from_idx, to_idx)) in UF_EDGES.iter().enumerate() {
        if let (Some(id), Some(from), Some(to)) = (
            UF_EDGE_IDS.get(idx),
            UF_IDS.get(from_idx),
            UF_IDS.get(to_idx),
        ) {
            edges.push(make_edge(
                id,
                from,
                to,
                None,
                UF_OFFSETS.get(idx).copied().unwrap_or(0.0),
            ));
        }
    }
    let mut scene = GraphScene {
        width: 700.0,
        height: 440.0,
        nodes,
        edges,
        packets: Vec::new(),
    };
    if let Some((edge_idx, label, tone)) = packet
        && let Some(id) = UF_EDGE_IDS.get(edge_idx).copied()
    {
        focus_edge(&mut scene, id, label, tone, 0.55);
    }
    scene
}

fn ra_is_root(roots: Option<(usize, usize)>, idx: usize) -> bool {
    roots.is_some_and(|(ra, rb)| idx == ra || idx == rb)
}

#[allow(clippy::too_many_arguments)]
fn uf_state(
    parent: &[usize; 5],
    rank: &[usize; 5],
    current: Option<(usize, usize)>,
    roots: Option<(usize, usize)>,
    path: &[usize],
    packet: Option<(usize, &'static str, NodeTone)>,
    components: usize,
    cycles: usize,
    scans: usize,
    edge_text: impl Into<String>,
    answer: impl Into<String>,
) -> GraphState {
    let edge_text = edge_text.into();
    let frontier = (0..UF_LABELS.len())
        .map(|idx| {
            let root = uf_root(parent, idx);
            let active = current.is_some_and(|(a, b)| idx == a || idx == b)
                || roots.is_some_and(|(ra, rb)| idx == ra || idx == rb);
            FrontierEntry::new(
                UF_LABELS.get(idx).copied().unwrap_or("?"),
                format!(
                    "→ {} · rank {}",
                    UF_LABELS.get(root).copied().unwrap_or("?"),
                    rank.get(idx).copied().unwrap_or(0)
                ),
                active,
            )
        })
        .collect();
    GraphState {
        scene: uf_scene(parent, rank, current, roots, path, packet),
        frontier_kind: FrontierKind::UnionFind,
        frontier,
        info: vec![
            GraphInfoEntry::new("Components", components.to_string()),
            GraphInfoEntry::new("Cycles", cycles.to_string()),
            GraphInfoEntry::new("Edge", edge_text),
        ],
        visited: scans,
        scans,
        answer: answer.into(),
    }
}

/// Builds the Union-Find timeline showing find, union by rank, path compression, and cycle detection.
#[must_use]
pub fn build_union_find_timeline() -> Timeline<GraphState> {
    let mut parent = [0usize, 1, 2, 3, 4];
    let mut rank = [0usize; 5];
    let mut components = UF_LABELS.len();
    let mut cycles = 0usize;
    let mut scans = 0usize;
    let mut timeline = Timeline::new();

    let initial = uf_state(
        &parent,
        &rank,
        None,
        None,
        &[],
        None,
        components,
        cycles,
        scans,
        "—",
        "—",
    );
    timeline.push(
        initial,
        "Initial",
        "Every vertex starts as its own parent and rank 0, so there are five components.",
        Some(0),
    );

    for (edge_idx, &(a, b)) in UF_EDGES.iter().enumerate() {
        scans += 1;
        let a_label = UF_LABELS.get(a).copied().unwrap_or("?");
        let b_label = UF_LABELS.get(b).copied().unwrap_or("?");
        let packet = Some((edge_idx, "find", NodeTone::Warn));
        let (ra_before, path_a) = uf_find_path(&parent, a);
        let find_a = uf_state(
            &parent,
            &rank,
            Some((a, b)),
            Some((ra_before, ra_before)),
            &path_a,
            packet,
            components,
            cycles,
            scans,
            format!("{a_label}–{b_label}"),
            "—",
        );
        timeline.push(
            find_a,
            "Find A",
            format!(
                "Find({a_label}) follows parent links {} to root {}.",
                path_text(&path_a),
                UF_LABELS.get(ra_before).copied().unwrap_or("?")
            ),
            Some(1),
        );
        if path_a.len() > 1 {
            uf_compress(&mut parent, &path_a, ra_before);
            let compressed_a = uf_state(
                &parent,
                &rank,
                Some((a, b)),
                Some((ra_before, ra_before)),
                &path_a,
                packet,
                components,
                cycles,
                scans,
                format!("{a_label}–{b_label}"),
                "—",
            );
            timeline.push(
                compressed_a,
                "Compress",
                format!(
                    "Path compression points every node on {} directly at root {}.",
                    path_text(&path_a),
                    UF_LABELS.get(ra_before).copied().unwrap_or("?")
                ),
                Some(1),
            );
        }

        let (rb_before, path_b) = uf_find_path(&parent, b);
        let find_b = uf_state(
            &parent,
            &rank,
            Some((a, b)),
            Some((ra_before, rb_before)),
            &path_b,
            packet,
            components,
            cycles,
            scans,
            format!("{a_label}–{b_label}"),
            "—",
        );
        timeline.push(
            find_b,
            "Find B",
            format!(
                "Find({b_label}) follows {} to root {}.",
                path_text(&path_b),
                UF_LABELS.get(rb_before).copied().unwrap_or("?")
            ),
            Some(1),
        );
        if path_b.len() > 1 {
            uf_compress(&mut parent, &path_b, rb_before);
            let compressed_b = uf_state(
                &parent,
                &rank,
                Some((a, b)),
                Some((ra_before, rb_before)),
                &path_b,
                packet,
                components,
                cycles,
                scans,
                format!("{a_label}–{b_label}"),
                "—",
            );
            timeline.push(
                compressed_b,
                "Compress",
                format!(
                    "Flatten the search path {} directly under root {}.",
                    path_text(&path_b),
                    UF_LABELS.get(rb_before).copied().unwrap_or("?")
                ),
                Some(1),
            );
        }

        let ra_label = UF_LABELS.get(ra_before).copied().unwrap_or("?");
        let rb_label = UF_LABELS.get(rb_before).copied().unwrap_or("?");
        if ra_before == rb_before {
            cycles += 1;
            let cycle_packet = Some((edge_idx, "cycle", NodeTone::Danger));
            let cycle_state = uf_state(
                &parent,
                &rank,
                Some((a, b)),
                Some((ra_before, rb_before)),
                &[],
                cycle_packet,
                components,
                cycles,
                scans,
                format!("{a_label}–{b_label}"),
                "cycle",
            );
            timeline.push(
                cycle_state,
                "Cycle",
                format!(
                    "Both endpoints already resolve to root {ra_label}; edge {a_label}–{b_label} closes a cycle, so no union is needed."
                ),
                Some(4),
            );
            continue;
        }

        let compare_state = uf_state(
            &parent,
            &rank,
            Some((a, b)),
            Some((ra_before, rb_before)),
            &[],
            packet,
            components,
            cycles,
            scans,
            format!("{a_label}–{b_label}"),
            "—",
        );
        timeline.push(
            compare_state,
            "Compare roots",
            format!(
                "Roots {ra_label} (rank {}) and {rb_label} (rank {}) differ, so union them into one component.",
                rank.get(ra_before).copied().unwrap_or(0),
                rank.get(rb_before).copied().unwrap_or(0)
            ),
            Some(1),
        );

        let (new_root, attached) = if rank.get(ra_before).copied().unwrap_or(0)
            >= rank.get(rb_before).copied().unwrap_or(0)
        {
            (ra_before, rb_before)
        } else {
            (rb_before, ra_before)
        };
        if let Some(slot) = parent.get_mut(attached) {
            *slot = new_root;
        }
        if rank.get(ra_before).copied().unwrap_or(0) == rank.get(rb_before).copied().unwrap_or(0)
            && let Some(slot) = rank.get_mut(new_root)
        {
            *slot += 1;
        }
        components = components.saturating_sub(1);
        let union_packet = Some((edge_idx, "union", NodeTone::Success));
        let union_state = uf_state(
            &parent,
            &rank,
            Some((a, b)),
            Some((ra_before, rb_before)),
            &[],
            union_packet,
            components,
            cycles,
            scans,
            format!("{a_label}–{b_label}"),
            components.to_string(),
        );
        timeline.push(
            union_state,
            "Union",
            format!(
                "Attach root {} under root {} by rank; components drop to {components}.",
                UF_LABELS.get(attached).copied().unwrap_or("?"),
                UF_LABELS.get(new_root).copied().unwrap_or("?")
            ),
            Some(5),
        );
    }

    let answer = format!("{components} component; A–E cycle");
    let final_state = uf_state(
        &parent,
        &rank,
        Some((0, 4)),
        Some((0, 0)),
        &[],
        Some((4, "cycle", NodeTone::Danger)),
        components,
        cycles,
        scans,
        "A–E",
        answer.clone(),
    );
    timeline.push(
        final_state,
        "Done",
        format!(
            "All vertices now share root A; the last edge A–E was redundant, proving a cycle after {scans} edge scans."
        ),
        None,
    );
    timeline
}

fn path_text(path: &[usize]) -> String {
    if path.is_empty() {
        return "—".to_string();
    }
    path.iter()
        .filter_map(|&idx| UF_LABELS.get(idx).copied())
        .collect::<Vec<_>>()
        .join(" → ")
}

/// Builds the representative timeline for the selected graph algorithm.
#[must_use]
pub fn build_graphs_timeline(algorithm: GraphAlgorithm) -> Timeline<GraphState> {
    match algorithm {
        GraphAlgorithm::NumberOfIslands => build_islands_timeline(&ISLAND_CELLS),
        GraphAlgorithm::CourseSchedule => build_course_schedule_timeline(),
        GraphAlgorithm::WordLadder => build_word_ladder_timeline(),
        GraphAlgorithm::NetworkDelayTime => build_network_delay_timeline(),
        GraphAlgorithm::LowestCommonAncestor => build_lca_timeline(),
        GraphAlgorithm::RottingOranges => build_rotting_oranges_timeline(&ORANGE_CELLS),
        GraphAlgorithm::UnionFind => build_union_find_timeline(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn assert_timeline_invariants(algorithm: GraphAlgorithm, timeline: &Timeline<GraphState>) {
        assert!(
            !timeline.is_empty(),
            "{} timeline is empty",
            algorithm.name()
        );
        assert!(
            timeline.len() <= 1_200,
            "{} produced {} frames",
            algorithm.name(),
            timeline.len()
        );
        let pseudo_len = algorithm.pseudocode().len();
        let mut last_visited = 0usize;
        let mut last_scans = 0usize;
        for frame in timeline.frames() {
            let state = &frame.state;
            assert!(
                graph_scene_is_valid(&state.scene),
                "{} produced an invalid graph scene",
                algorithm.name()
            );
            assert!(
                !frame.narration.trim().is_empty(),
                "{} produced an empty narration",
                algorithm.name()
            );
            if let Some(line) = frame.pseudocode_line {
                assert!(
                    line < pseudo_len,
                    "{} pseudocode line {line} out of bounds",
                    algorithm.name()
                );
            }
            assert!(
                state.visited >= last_visited,
                "{} visited decreased",
                algorithm.name()
            );
            assert!(
                state.scans >= last_scans,
                "{} scans decreased",
                algorithm.name()
            );
            last_visited = state.visited;
            last_scans = state.scans;
            assert!(!state.info.is_empty());
            assert!(!state.answer.trim().is_empty());
            assert!(
                state.frontier.iter().all(|entry| !entry.label.is_empty()),
                "{} frontier has an empty label",
                algorithm.name()
            );
            assert_eq!(state.frontier_kind, algorithm.frontier_kind());
        }
        assert_eq!(
            timeline.frames().last().map(|frame| frame.phase),
            Some("Done")
        );
    }

    #[test]
    fn representative_graph_timelines_reach_expected_answers() {
        let expected = [
            (GraphAlgorithm::NumberOfIslands, "5"),
            (GraphAlgorithm::CourseSchedule, "0 → 4 → 1 → 2 → 5 → 3"),
            (GraphAlgorithm::WordLadder, "hit → hot → dot → dog → cog"),
            (GraphAlgorithm::NetworkDelayTime, "10"),
            (GraphAlgorithm::LowestCommonAncestor, "2"),
            (GraphAlgorithm::RottingOranges, "7"),
            (GraphAlgorithm::UnionFind, "1 component; A–E cycle"),
        ];
        for (algorithm, answer) in expected {
            let timeline = build_graphs_timeline(algorithm);
            assert_timeline_invariants(algorithm, &timeline);
            assert_eq!(
                timeline
                    .frames()
                    .last()
                    .map(|frame| frame.state.answer.as_str()),
                Some(answer),
                "{} answer mismatch",
                algorithm.name()
            );
        }
        assert_eq!(lowest_common_ancestor_index(), 1);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]

        #[test]
        fn proptest_grid_timelines_match_reference_results(
            values in prop::collection::vec(0u8..=2, GRID_LEN)
        ) {
            let mut cells = [0u8; GRID_LEN];
            for (slot, &value) in cells.iter_mut().zip(values.iter()) {
                *slot = value;
            }

            let island_timeline = build_islands_timeline(&cells);
            assert_timeline_invariants(
                GraphAlgorithm::NumberOfIslands,
                &island_timeline,
            );
            prop_assert_eq!(
                island_timeline
                    .frames()
                    .last()
                    .map(|frame| frame.state.answer.clone())
                    .unwrap_or_default(),
                count_islands(&cells).to_string()
            );

            let orange_timeline = build_rotting_oranges_timeline(&cells);
            assert_timeline_invariants(
                GraphAlgorithm::RottingOranges,
                &orange_timeline,
            );
            prop_assert_eq!(
                orange_timeline
                    .frames()
                    .last()
                    .map(|frame| frame.state.answer.clone())
                    .unwrap_or_default(),
                rotting_oranges_minutes(&cells)
                    .map_or_else(|| "-1".to_string(), |minutes| minutes.to_string())
            );
        }

        #[test]
        fn proptest_representative_scenes_stay_valid(seed in any::<u8>()) {
            let _ = seed;
            for &algorithm in GraphAlgorithm::ALL {
                let timeline = build_graphs_timeline(algorithm);
                assert_timeline_invariants(algorithm, &timeline);
                for frame in timeline.frames() {
                    prop_assert!(graph_scene_is_valid(&frame.state.scene));
                    prop_assert!(frame.state.scene.width > 0.0);
                    prop_assert!(frame.state.scene.height > 0.0);
                }
            }
        }
    }
}
