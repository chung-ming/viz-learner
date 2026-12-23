use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinarySearchAlgorithm {
    Classic,
    LowerBound,
    Rotated,
    SearchOnAnswer,
}

impl BinarySearchAlgorithm {
    pub const ALL: &'static [Self] = &[
        Self::Classic,
        Self::LowerBound,
        Self::Rotated,
        Self::SearchOnAnswer,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Classic => "Binary Search",
            Self::LowerBound => "Lower Bound",
            Self::Rotated => "Rotated Array Search",
            Self::SearchOnAnswer => "Search on the Answer",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::LowerBound => "Lower Bound",
            Self::Rotated => "Rotated",
            Self::SearchOnAnswer => "Answer Space",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::LowerBound => "lower-bound",
            Self::Rotated => "rotated",
            Self::SearchOnAnswer => "answer-space",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "classic" => Some(Self::Classic),
            "lower-bound" => Some(Self::LowerBound),
            "rotated" => Some(Self::Rotated),
            "answer-space" => Some(Self::SearchOnAnswer),
            _ => None,
        }
    }

    #[must_use]
    pub const fn pattern(self) -> &'static str {
        match self {
            Self::Classic => "Exact match",
            Self::LowerBound => "First index ≥ target",
            Self::Rotated => "Half-sorted invariant",
            Self::SearchOnAnswer => "Monotonic predicate",
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::Classic | Self::LowerBound | Self::Rotated => "O(log n)",
            Self::SearchOnAnswer => "O(n log M)",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        "O(1)"
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::Classic => {
                "Each comparison at mid discards half of the sorted range until the target is found or L crosses R."
            }
            Self::LowerBound => {
                "Finds the first index where a[i] >= target by keeping valid candidates on the left side of the window."
            }
            Self::Rotated => {
                "At least one half of a rotated sorted array is always ordered; test whether the target falls inside that half."
            }
            Self::SearchOnAnswer => {
                "Binary searches the minimum eating speed k (1..=max(piles)) using a monotonic can_finish(k, h) predicate."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::Classic => &[
                "lo = 0; hi = n - 1",
                "while lo <= hi:",
                "  mid = lo + (hi - lo) / 2",
                "  if a[mid] == target: return mid",
                "  if a[mid] < target: lo = mid + 1",
                "  else: hi = mid - 1",
            ],
            Self::LowerBound => &[
                "lo = 0; hi = n",
                "while lo < hi:",
                "  mid = lo + (hi - lo) / 2",
                "  if a[mid] < target: lo = mid + 1",
                "  else: hi = mid",
                "return lo  // first index >= target",
            ],
            Self::Rotated => &[
                "lo = 0; hi = n - 1",
                "while lo <= hi:",
                "  mid = lo + (hi - lo) / 2",
                "  if a[mid] == target: return mid",
                "  if left half sorted: narrow toward target",
                "  else: narrow inside right sorted half",
            ],
            Self::SearchOnAnswer => &[
                "lo = 1; hi = max(piles)",
                "while lo < hi:",
                "  mid = lo + (hi - lo) / 2",
                "  if hours_needed(piles, mid) <= h:",
                "    hi = mid  // feasible, try slower",
                "  else: lo = mid + 1  // too slow",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BinarySearchState {
    pub strip: CellStripScene,
    pub metrics: Vec<(&'static str, String)>,
    pub comparisons: usize,
    pub result: String,
}

fn build_strip(
    values: &[i32],
    window: Option<(usize, usize)>,
    mid: Option<usize>,
    found: Option<usize>,
) -> CellStripScene {
    let cells = values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let tone = if found == Some(index) {
                CellTone::Sorted
            } else if mid == Some(index) {
                CellTone::Pivot
            } else if let Some((lo, hi)) = window
                && index >= lo
                && index <= hi
            {
                CellTone::Compare
            } else {
                CellTone::Default
            };
            StripCell {
                index,
                value: value.to_string(),
                tone,
            }
        })
        .collect();

    let mut pointers = Vec::new();
    if let Some((lo, hi)) = window {
        pointers.push(StripPointer {
            label: "L",
            index: lo,
            tone: CellTone::Compare,
        });
        pointers.push(StripPointer {
            label: "R",
            index: hi,
            tone: CellTone::Compare,
        });
    }
    if let Some(m) = mid {
        pointers.push(StripPointer {
            label: "mid",
            index: m,
            tone: CellTone::Pivot,
        });
    }

    CellStripScene {
        cells,
        pointers,
        active_window: window,
    }
}

#[must_use]
pub fn build_binary_search_timeline(algo: BinarySearchAlgorithm) -> Timeline<BinarySearchState> {
    match algo {
        BinarySearchAlgorithm::Classic => {
            build_classic_timeline(&[2, 5, 8, 12, 16, 23, 38, 45, 56, 72], 23)
        }
        BinarySearchAlgorithm::LowerBound => {
            build_lower_bound_timeline(&[2, 4, 4, 4, 7, 9, 12, 15], 4)
        }
        BinarySearchAlgorithm::Rotated => {
            build_rotated_timeline(&[45, 56, 72, 2, 5, 8, 12, 16, 23, 38], 5)
        }
        BinarySearchAlgorithm::SearchOnAnswer => build_search_on_answer_timeline(&[3, 6, 7, 11], 8),
    }
}

#[must_use]
pub fn build_classic_timeline(values: &[i32], target: i32) -> Timeline<BinarySearchState> {
    let mut timeline = Timeline::new();
    let n = values.len();
    let mut comparisons = 0usize;

    if n == 0 {
        timeline.push(
            BinarySearchState {
                strip: build_strip(values, None, None, None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("Result", "None".to_string()),
                ],
                comparisons,
                result: "None".to_string(),
            },
            "Done",
            "Empty array contains no target.",
            None,
        );
        return timeline;
    }

    let mut lo = 0isize;
    let mut hi = (n as isize) - 1;
    let mut found = None;

    timeline.push(
        BinarySearchState {
            strip: build_strip(values, Some((0, n - 1)), None, None),
            metrics: vec![
                ("Target", target.to_string()),
                ("Window", format!("[0..={}]", n - 1)),
            ],
            comparisons,
            result: "Searching".to_string(),
        },
        "Initial",
        format!("Search for {target} across sorted indices [0..={}].", n - 1),
        Some(0),
    );

    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let mid_u = mid as usize;
        let lo_u = lo as usize;
        let hi_u = hi as usize;
        let mid_val = values.get(mid_u).copied().unwrap_or(0);
        comparisons += 1;

        timeline.push(
            BinarySearchState {
                strip: build_strip(values, Some((lo_u, hi_u)), Some(mid_u), None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("mid", format!("{mid_u} (val {mid_val})")),
                ],
                comparisons,
                result: "Searching".to_string(),
            },
            "Probe",
            format!("Check mid = {mid_u} (value {mid_val}) against target {target}."),
            Some(2),
        );

        if mid_val == target {
            found = Some(mid_u);
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, Some((lo_u, hi_u)), Some(mid_u), Some(mid_u)),
                    metrics: vec![("Target", target.to_string()), ("Index", mid_u.to_string())],
                    comparisons,
                    result: mid_u.to_string(),
                },
                "Found",
                format!("a[{mid_u}] == {target}. Found in {comparisons} comparisons."),
                Some(3),
            );
            break;
        } else if mid_val < target {
            lo = mid + 1;
            let next_win = if lo <= hi {
                Some((lo as usize, hi as usize))
            } else {
                None
            };
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![
                        ("Target", target.to_string()),
                        ("Action", format!("lo = {lo}")),
                    ],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Right",
                format!("{mid_val} < {target}, so discard left half and move L to {lo}."),
                Some(4),
            );
        } else {
            hi = mid - 1;
            let next_win = if lo <= hi {
                Some((lo as usize, hi as usize))
            } else {
                None
            };
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![
                        ("Target", target.to_string()),
                        ("Action", format!("hi = {hi}")),
                    ],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Left",
                format!("{mid_val} > {target}, so discard right half and move R to {hi}."),
                Some(5),
            );
        }
    }

    if found.is_none() {
        timeline.push(
            BinarySearchState {
                strip: build_strip(values, None, None, None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("Result", "None".to_string()),
                ],
                comparisons,
                result: "None".to_string(),
            },
            "Done",
            format!("L crossed R: target {target} is not present."),
            None,
        );
    }

    timeline
}

#[must_use]
pub fn build_lower_bound_timeline(values: &[i32], target: i32) -> Timeline<BinarySearchState> {
    let mut timeline = Timeline::new();
    let n = values.len();
    let mut comparisons = 0usize;

    let mut lo = 0usize;
    let mut hi = n;

    timeline.push(
        BinarySearchState {
            strip: build_strip(values, n.checked_sub(1).map(|r| (0, r)), None, None),
            metrics: vec![
                ("Target", target.to_string()),
                ("Range", format!("[0, {n})")),
            ],
            comparisons,
            result: "Searching".to_string(),
        },
        "Initial",
        format!("Find first index with value >= {target} using half-open range [0, {n})."),
        Some(0),
    );

    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let mid_val = values.get(mid).copied().unwrap_or(0);
        let vis_hi = hi.saturating_sub(1).max(lo).min(n.saturating_sub(1));
        comparisons += 1;

        timeline.push(
            BinarySearchState {
                strip: build_strip(values, (n > 0).then_some((lo, vis_hi)), Some(mid), None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("mid", format!("{mid} (val {mid_val})")),
                ],
                comparisons,
                result: "Searching".to_string(),
            },
            "Probe",
            format!("Check a[{mid}] = {mid_val} against target {target}."),
            Some(2),
        );

        if mid_val < target {
            lo = mid + 1;
            let next_win = (lo < n).then(|| (lo, hi.saturating_sub(1).max(lo).min(n - 1)));
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![("Target", target.to_string()), ("lo", lo.to_string())],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Right",
                format!("{mid_val} < {target}: answer must be strictly right of {mid}."),
                Some(3),
            );
        } else {
            hi = mid;
            let next_win = (lo < n).then(|| (lo, hi.saturating_sub(1).max(lo).min(n - 1)));
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![("Target", target.to_string()), ("hi", hi.to_string())],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Shrink",
                format!("{mid_val} >= {target}: keep {mid} as candidate and set hi = {mid}."),
                Some(4),
            );
        }
    }

    let found = (lo < n).then_some(lo);
    timeline.push(
        BinarySearchState {
            strip: build_strip(values, None, found, found),
            metrics: vec![("Target", target.to_string()), ("Index", lo.to_string())],
            comparisons,
            result: lo.to_string(),
        },
        "Done",
        format!("Lower bound index is {lo} (comparisons: {comparisons})."),
        Some(5),
    );

    timeline
}

#[must_use]
pub fn build_rotated_timeline(values: &[i32], target: i32) -> Timeline<BinarySearchState> {
    let mut timeline = Timeline::new();
    let n = values.len();
    let mut comparisons = 0usize;

    if n == 0 {
        timeline.push(
            BinarySearchState {
                strip: build_strip(values, None, None, None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("Result", "None".to_string()),
                ],
                comparisons,
                result: "None".to_string(),
            },
            "Done",
            "Empty rotated array contains no target.",
            None,
        );
        return timeline;
    }

    let mut lo = 0isize;
    let mut hi = (n as isize) - 1;
    let mut found = None;

    timeline.push(
        BinarySearchState {
            strip: build_strip(values, Some((0, n - 1)), None, None),
            metrics: vec![
                ("Target", target.to_string()),
                ("Window", format!("[0..={}]", n - 1)),
            ],
            comparisons,
            result: "Searching".to_string(),
        },
        "Initial",
        format!("Search for {target} in rotated sorted array."),
        Some(0),
    );

    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let lo_u = lo as usize;
        let hi_u = hi as usize;
        let mid_u = mid as usize;
        let lo_val = values.get(lo_u).copied().unwrap_or(0);
        let mid_val = values.get(mid_u).copied().unwrap_or(0);
        let hi_val = values.get(hi_u).copied().unwrap_or(0);
        comparisons += 1;

        timeline.push(
            BinarySearchState {
                strip: build_strip(values, Some((lo_u, hi_u)), Some(mid_u), None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("mid", format!("{mid_u} (val {mid_val})")),
                ],
                comparisons,
                result: "Searching".to_string(),
            },
            "Probe",
            format!("Check mid = {mid_u} ({mid_val}); edges L={lo_val}, R={hi_val}."),
            Some(2),
        );

        if mid_val == target {
            found = Some(mid_u);
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, Some((lo_u, hi_u)), Some(mid_u), Some(mid_u)),
                    metrics: vec![("Target", target.to_string()), ("Index", mid_u.to_string())],
                    comparisons,
                    result: mid_u.to_string(),
                },
                "Found",
                format!("Found {target} at index {mid_u}."),
                Some(3),
            );
            break;
        }

        if lo_val <= mid_val {
            if lo_val <= target && target < mid_val {
                hi = mid - 1;
            } else {
                lo = mid + 1;
            }
            let next_win = (lo <= hi).then_some((lo as usize, hi as usize));
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![
                        ("Ordered Half", "Left".to_string()),
                        ("Window", format!("[{lo}..={hi}]")),
                    ],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Narrow",
                format!("Left half [{lo_u}..={mid_u}] is sorted; narrow window to [{lo}..={hi}]."),
                Some(4),
            );
        } else {
            if mid_val < target && target <= hi_val {
                lo = mid + 1;
            } else {
                hi = mid - 1;
            }
            let next_win = (lo <= hi).then_some((lo as usize, hi as usize));
            timeline.push(
                BinarySearchState {
                    strip: build_strip(values, next_win, None, None),
                    metrics: vec![
                        ("Ordered Half", "Right".to_string()),
                        ("Window", format!("[{lo}..={hi}]")),
                    ],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Narrow",
                format!("Right half [{mid_u}..={hi_u}] is sorted; narrow window to [{lo}..={hi}]."),
                Some(5),
            );
        }
    }

    if found.is_none() {
        timeline.push(
            BinarySearchState {
                strip: build_strip(values, None, None, None),
                metrics: vec![
                    ("Target", target.to_string()),
                    ("Result", "None".to_string()),
                ],
                comparisons,
                result: "None".to_string(),
            },
            "Done",
            format!("Target {target} is not in the rotated array."),
            None,
        );
    }

    timeline
}

fn hours_needed(piles: &[i32], speed: i32) -> i64 {
    let s = i64::from(speed.max(1));
    piles
        .iter()
        .map(|&p| (i64::from(p.max(0)) + s - 1) / s)
        .sum()
}

#[must_use]
pub fn build_search_on_answer_timeline(
    piles: &[i32],
    hours_limit: i32,
) -> Timeline<BinarySearchState> {
    let mut timeline = Timeline::new();
    let max_pile = piles.iter().copied().max().unwrap_or(1).max(1);
    let speeds: Vec<i32> = (1..=max_pile).collect();
    let mut comparisons = 0usize;

    let mut lo = 1i32;
    let mut hi = max_pile;

    timeline.push(
        BinarySearchState {
            strip: build_strip(&speeds, Some((0, speeds.len() - 1)), None, None),
            metrics: vec![
                ("Piles", format!("{piles:?}")),
                ("Limit", format!("{hours_limit} h")),
            ],
            comparisons,
            result: "Searching".to_string(),
        },
        "Initial",
        format!(
            "Binary search candidate speeds [1..={max_pile}] to finish within {hours_limit} hours."
        ),
        Some(0),
    );

    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let needed = hours_needed(piles, mid);
        let lo_idx = (lo - 1) as usize;
        let hi_idx = (hi - 1) as usize;
        let mid_idx = (mid - 1) as usize;
        comparisons += 1;

        timeline.push(
            BinarySearchState {
                strip: build_strip(&speeds, Some((lo_idx, hi_idx)), Some(mid_idx), None),
                metrics: vec![
                    ("Speed", format!("{mid}/h")),
                    ("Hours", format!("{needed} / {hours_limit}")),
                ],
                comparisons,
                result: "Searching".to_string(),
            },
            "Test",
            format!("At speed {mid}/h, total time is {needed} hours (limit {hours_limit})."),
            Some(3),
        );

        if needed <= i64::from(hours_limit) {
            hi = mid;
            timeline.push(
                BinarySearchState {
                    strip: build_strip(
                        &speeds,
                        Some(((lo - 1) as usize, (hi - 1) as usize)),
                        Some(mid_idx),
                        None,
                    ),
                    metrics: vec![("Feasible", "Yes".to_string()), ("hi", hi.to_string())],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Slower?",
                format!("Speed {mid} works ({needed} <= {hours_limit}); try slower speeds."),
                Some(4),
            );
        } else {
            lo = mid + 1;
            timeline.push(
                BinarySearchState {
                    strip: build_strip(
                        &speeds,
                        Some(((lo - 1) as usize, (hi - 1) as usize)),
                        None,
                        None,
                    ),
                    metrics: vec![("Feasible", "No".to_string()), ("lo", lo.to_string())],
                    comparisons,
                    result: "Searching".to_string(),
                },
                "Faster",
                format!("Speed {mid} is too slow ({needed} > {hours_limit}); raise lo to {lo}."),
                Some(5),
            );
        }
    }

    let final_idx = (lo - 1) as usize;
    timeline.push(
        BinarySearchState {
            strip: build_strip(&speeds, None, Some(final_idx), Some(final_idx)),
            metrics: vec![
                ("Min Speed", format!("{lo}/h")),
                ("Hours", hours_needed(piles, lo).to_string()),
            ],
            comparisons,
            result: lo.to_string(),
        },
        "Done",
        format!("Minimum feasible speed is {lo}/h."),
        None,
    );

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn representative_binary_search_results() {
        let cases = [
            (BinarySearchAlgorithm::Classic, "5"),
            (BinarySearchAlgorithm::LowerBound, "1"),
            (BinarySearchAlgorithm::Rotated, "4"),
            (BinarySearchAlgorithm::SearchOnAnswer, "4"),
        ];
        for (algo, expected) in cases {
            let tl = build_binary_search_timeline(algo);
            assert!(!tl.is_empty());
            let last = tl.frames().last();
            assert_eq!(last.map(|f| f.state.result.as_str()), Some(expected));
            for frame in tl.frames() {
                assert!(frame.state.strip.validate());
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]
        #[test]
        fn proptest_lower_bound_matches_partition_point(
            mut values in prop::collection::vec(-50i32..50i32, 0..16),
            target in -60i32..60i32
        ) {
            values.sort_unstable();
            let tl = build_lower_bound_timeline(&values, target);
            let expected = values.partition_point(|&v| v < target).to_string();
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
        }

        #[test]
        fn proptest_classic_matches_linear_scan(
            mut values in prop::collection::vec(-50i32..50i32, 0..16),
            target in -60i32..60i32
        ) {
            values.sort_unstable();
            values.dedup();
            let tl = build_classic_timeline(&values, target);
            let expected = values
                .iter()
                .position(|&v| v == target)
                .map_or_else(|| "None".to_string(), |i| i.to_string());
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
        }

        #[test]
        fn proptest_search_on_answer_is_minimal(
            piles in prop::collection::vec(1i32..16i32, 1..6),
            extra in 0i32..8i32
        ) {
            let limit = piles.len() as i32 + extra;
            let tl = build_search_on_answer_timeline(&piles, limit);
            let speed: i32 = tl
                .frames()
                .last()
                .and_then(|f| f.state.result.parse().ok())
                .unwrap_or(0);
            prop_assert!(speed >= 1);
            prop_assert!(hours_needed(&piles, speed) <= i64::from(limit));
            if speed > 1 {
                prop_assert!(hours_needed(&piles, speed - 1) > i64::from(limit));
            }
        }
    }
}
