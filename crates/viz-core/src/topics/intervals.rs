use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalAlgorithm {
    MergeIntervals,
    MeetingRooms,
    JumpGame,
}

impl IntervalAlgorithm {
    pub const ALL: &'static [Self] = &[Self::MergeIntervals, Self::MeetingRooms, Self::JumpGame];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::MergeIntervals => "Merge Intervals",
            Self::MeetingRooms => "Meeting Rooms II",
            Self::JumpGame => "Jump Game (Greedy)",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::MergeIntervals => "Merge",
            Self::MeetingRooms => "Rooms II",
            Self::JumpGame => "Jump Game",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::MergeIntervals => "merge",
            Self::MeetingRooms => "meeting-rooms",
            Self::JumpGame => "jump-game",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "merge" => Some(Self::MergeIntervals),
            "meeting-rooms" => Some(Self::MeetingRooms),
            "jump-game" => Some(Self::JumpGame),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::MergeIntervals | Self::MeetingRooms => "O(n log n)",
            Self::JumpGame => "O(n)",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::MergeIntervals | Self::MeetingRooms => "O(n)",
            Self::JumpGame => "O(1)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::MergeIntervals => {
                "Sort intervals by start time. If the next interval starts at or before the current end, extend the merged end."
            }
            Self::MeetingRooms => {
                "Sweep sorted start (+1) and end (-1) events. The peak concurrent count is the minimum rooms needed."
            }
            Self::JumpGame => {
                "Track the farthest reachable index greedily. If the scan cursor ever passes farthest, the end is unreachable."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::MergeIntervals => &[
                "sort intervals by start",
                "merged = [intervals[0]]",
                "for [s, e] in intervals[1..]:",
                "  if s <= merged.last().end:",
                "    merged.last().end = max(end, e)",
                "  else: merged.push([s, e])",
            ],
            Self::MeetingRooms => &[
                "events = [(s, +1), (e, -1)]",
                "sort events by (time, delta)",
                "active = 0; peak = 0",
                "for (_, delta) in events:",
                "  active += delta",
                "  peak = max(peak, active)",
            ],
            Self::JumpGame => &[
                "farthest = 0",
                "for i in 0..n:",
                "  if i > farthest: return false",
                "  farthest = max(farthest, i + nums[i])",
                "  if farthest >= n - 1: return true",
                "return true",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalState {
    pub strip: CellStripScene,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

#[must_use]
pub fn build_intervals_timeline(algo: IntervalAlgorithm) -> Timeline<IntervalState> {
    match algo {
        IntervalAlgorithm::MergeIntervals => {
            build_merge_intervals_timeline(&[(1, 3), (2, 6), (8, 10), (9, 12), (15, 18)])
        }
        IntervalAlgorithm::MeetingRooms => {
            build_meeting_rooms_timeline(&[(0, 30), (5, 10), (15, 20), (12, 25)])
        }
        IntervalAlgorithm::JumpGame => build_jump_game_timeline(&[2, 3, 1, 1, 4]),
    }
}

#[must_use]
pub fn merge_intervals_vec(intervals: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut sorted = intervals.to_vec();
    sorted.sort_unstable();
    let mut merged: Vec<(i32, i32)> = Vec::new();
    for (s, e) in sorted {
        let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
        if let Some(last) = merged.last_mut()
            && lo <= last.1
        {
            last.1 = last.1.max(hi);
        } else {
            merged.push((lo, hi));
        }
    }
    merged
}

#[must_use]
pub fn build_merge_intervals_timeline(intervals: &[(i32, i32)]) -> Timeline<IntervalState> {
    let mut timeline = Timeline::new();
    let mut sorted = intervals.to_vec();
    sorted.sort_unstable();
    let mut merged: Vec<(i32, i32)> = Vec::new();
    let mut ops = 0usize;

    let make_strip = |items: &[(i32, i32)], active: Option<usize>| {
        let cells = items
            .iter()
            .enumerate()
            .map(|(index, (s, e))| StripCell {
                index,
                value: format!("{s}-{e}"),
                tone: if active == Some(index) {
                    CellTone::Compare
                } else {
                    CellTone::Sorted
                },
            })
            .collect();
        let pointers = active
            .filter(|&i| i < items.len())
            .map(|index| StripPointer {
                label: "i",
                index,
                tone: CellTone::Compare,
            })
            .into_iter()
            .collect();
        CellStripScene {
            cells,
            pointers,
            active_window: None,
        }
    };

    for (idx, &(s, e)) in sorted.iter().enumerate() {
        let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
        ops += 1;
        if let Some(last) = merged.last_mut()
            && lo <= last.1
        {
            last.1 = last.1.max(hi);
            timeline.push(
                IntervalState {
                    strip: make_strip(&merged, Some(merged.len() - 1)),
                    metrics: vec![
                        ("Input", format!("[{lo}, {hi}]")),
                        ("Count", merged.len().to_string()),
                    ],
                    operations: ops,
                    result: merged.len().to_string(),
                },
                "Merge",
                format!("Interval {idx} [{lo}, {hi}] overlaps previous; extended end."),
                Some(4),
            );
        } else {
            merged.push((lo, hi));
            timeline.push(
                IntervalState {
                    strip: make_strip(&merged, Some(merged.len() - 1)),
                    metrics: vec![
                        ("Input", format!("[{lo}, {hi}]")),
                        ("Count", merged.len().to_string()),
                    ],
                    operations: ops,
                    result: merged.len().to_string(),
                },
                "Push",
                format!("No overlap: appended [{lo}, {hi}]."),
                Some(5),
            );
        }
    }

    let result = merged.len().to_string();
    timeline.push(
        IntervalState {
            strip: make_strip(&merged, None),
            metrics: vec![("Merged", format!("{merged:?}"))],
            operations: ops,
            result,
        },
        "Done",
        format!("Merged into {} disjoint intervals.", merged.len()),
        None,
    );

    timeline
}

#[must_use]
pub fn min_meeting_rooms(intervals: &[(i32, i32)]) -> usize {
    let mut events = Vec::with_capacity(intervals.len() * 2);
    for &(s, e) in intervals {
        let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
        events.push((lo, 1i32));
        events.push((hi, -1i32));
    }
    events.sort_unstable();
    let mut active = 0i32;
    let mut peak = 0i32;
    for (_, delta) in events {
        active += delta;
        peak = peak.max(active);
    }
    peak.max(0) as usize
}

#[must_use]
pub fn build_meeting_rooms_timeline(intervals: &[(i32, i32)]) -> Timeline<IntervalState> {
    let mut timeline = Timeline::new();
    let mut events = Vec::with_capacity(intervals.len() * 2);
    for &(s, e) in intervals {
        let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
        events.push((lo, 1i32));
        events.push((hi, -1i32));
    }
    events.sort_unstable();

    let mut active = 0i32;
    let mut peak = 0i32;

    for (idx, &(time, delta)) in events.iter().enumerate() {
        active += delta;
        peak = peak.max(active);
        let ops = idx + 1;

        let cells = events
            .iter()
            .enumerate()
            .map(|(i, (t, d))| StripCell {
                index: i,
                value: if *d > 0 {
                    format!("{t}+")
                } else {
                    format!("{t}-")
                },
                tone: if i == idx {
                    if *d > 0 {
                        CellTone::Swap
                    } else {
                        CellTone::Sorted
                    }
                } else if i < idx {
                    CellTone::Default
                } else {
                    CellTone::Compare
                },
            })
            .collect();

        let strip = CellStripScene {
            cells,
            pointers: vec![StripPointer {
                label: "t",
                index: idx,
                tone: CellTone::Pivot,
            }],
            active_window: None,
        };

        timeline.push(
            IntervalState {
                strip,
                metrics: vec![
                    ("Active", active.to_string()),
                    ("Peak Rooms", peak.to_string()),
                ],
                operations: ops,
                result: peak.to_string(),
            },
            if delta > 0 { "Start" } else { "End" },
            format!("t={time}: active rooms = {active} (peak {peak})."),
            Some(5),
        );
    }

    if timeline.is_empty() {
        timeline.push(
            IntervalState {
                strip: CellStripScene {
                    cells: Vec::new(),
                    pointers: Vec::new(),
                    active_window: None,
                },
                metrics: vec![("Peak Rooms", "0".to_string())],
                operations: 0,
                result: "0".to_string(),
            },
            "Done",
            "No meetings scheduled; 0 rooms needed.",
            None,
        );
    }

    timeline
}

#[must_use]
pub fn build_jump_game_timeline(nums: &[usize]) -> Timeline<IntervalState> {
    let mut timeline = Timeline::new();
    let n = nums.len();
    let mut farthest = 0usize;
    let mut ops = 0usize;
    let mut reachable = true;

    for (i, &jump) in nums.iter().enumerate() {
        ops += 1;
        if i > farthest {
            reachable = false;
            let cells = nums
                .iter()
                .enumerate()
                .map(|(index, &val)| StripCell {
                    index,
                    value: val.to_string(),
                    tone: if index == i {
                        CellTone::Swap
                    } else if index <= farthest {
                        CellTone::Compare
                    } else {
                        CellTone::Default
                    },
                })
                .collect();
            timeline.push(
                IntervalState {
                    strip: CellStripScene {
                        cells,
                        pointers: vec![StripPointer {
                            label: "i",
                            index: i,
                            tone: CellTone::Swap,
                        }],
                        active_window: Some((0, farthest.min(n - 1))),
                    },
                    metrics: vec![
                        ("Farthest", farthest.to_string()),
                        ("Reachable", "false".to_string()),
                    ],
                    operations: ops,
                    result: "false".to_string(),
                },
                "Blocked",
                format!("Index {i} > farthest {farthest}; end cannot be reached."),
                Some(2),
            );
            break;
        }

        farthest = farthest.max(i + jump).min(n.saturating_sub(1));
        let cells = nums
            .iter()
            .enumerate()
            .map(|(index, &val)| StripCell {
                index,
                value: val.to_string(),
                tone: if index == i {
                    CellTone::Pivot
                } else if index <= farthest {
                    CellTone::Sorted
                } else {
                    CellTone::Default
                },
            })
            .collect();

        timeline.push(
            IntervalState {
                strip: CellStripScene {
                    cells,
                    pointers: vec![StripPointer {
                        label: "i",
                        index: i,
                        tone: CellTone::Pivot,
                    }],
                    active_window: Some((0, farthest)),
                },
                metrics: vec![
                    ("Jump", jump.to_string()),
                    ("Farthest", farthest.to_string()),
                ],
                operations: ops,
                result: "true".to_string(),
            },
            "Scan",
            format!("From index {i} (jump {jump}), farthest reachable index is {farthest}."),
            Some(3),
        );

        if farthest >= n.saturating_sub(1) {
            break;
        }
    }

    if n == 0 || reachable {
        let cells = nums
            .iter()
            .enumerate()
            .map(|(index, &val)| StripCell {
                index,
                value: val.to_string(),
                tone: CellTone::Sorted,
            })
            .collect();
        timeline.push(
            IntervalState {
                strip: CellStripScene {
                    cells,
                    pointers: Vec::new(),
                    active_window: None,
                },
                metrics: vec![("Reachable", "true".to_string())],
                operations: ops,
                result: "true".to_string(),
            },
            "Done",
            "Last index is reachable!",
            Some(4),
        );
    }

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn dp_can_jump(nums: &[usize]) -> bool {
        if nums.is_empty() {
            return true;
        }
        let mut can = vec![false; nums.len()];
        can[0] = true;
        for i in 0..nums.len() {
            if !can[i] {
                continue;
            }
            for step in 1..=nums[i] {
                if i + step < nums.len() {
                    can[i + step] = true;
                }
            }
        }
        can[nums.len() - 1]
    }

    #[test]
    fn representative_interval_results() {
        assert_eq!(
            build_intervals_timeline(IntervalAlgorithm::MergeIntervals)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("3")
        );
        assert_eq!(
            build_intervals_timeline(IntervalAlgorithm::MeetingRooms)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("3")
        );
        assert_eq!(
            build_intervals_timeline(IntervalAlgorithm::JumpGame)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("true")
        );
    }

    fn brute_meeting_rooms(intervals: &[(i32, i32)]) -> usize {
        let mut peak = 0usize;
        for t in 0..=25 {
            let active = intervals
                .iter()
                .filter(|&&(s, e)| {
                    let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
                    lo <= t && t < hi
                })
                .count();
            peak = peak.max(active);
        }
        peak
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]
        #[test]
        fn proptest_merged_intervals_are_sorted_and_disjoint(
            raw in prop::collection::vec((0i32..20i32, 0i32..20i32), 0..10)
        ) {
            let merged = merge_intervals_vec(&raw);
            for pair in merged.windows(2) {
                prop_assert!(pair[0].1 < pair[1].0);
            }
            let expected_str = merged.len().to_string();
            let tl = build_merge_intervals_timeline(&raw);
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected_str.as_str())
            );
        }

        #[test]
        fn proptest_meeting_rooms_matches_brute_force(
            raw in prop::collection::vec((0i32..20i32, 0i32..20i32), 0..10)
        ) {
            let expected = brute_meeting_rooms(&raw);
            let tl = build_meeting_rooms_timeline(&raw);
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
            prop_assert_eq!(min_meeting_rooms(&raw), expected);
            let expected_str = expected.to_string();
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected_str.as_str())
            );
        }

        #[test]
        fn proptest_jump_game_matches_dp(
            nums in prop::collection::vec(0usize..5usize, 1..12)
        ) {
            let tl = build_jump_game_timeline(&nums);
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
            let expected = dp_can_jump(&nums).to_string();
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
        }
    }
}
