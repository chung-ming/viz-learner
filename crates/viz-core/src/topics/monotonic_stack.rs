use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonotonicStackAlgorithm {
    DailyTemperatures,
    LargestHistogram,
}

impl MonotonicStackAlgorithm {
    pub const ALL: &'static [Self] = &[Self::DailyTemperatures, Self::LargestHistogram];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::DailyTemperatures => "Daily Temperatures",
            Self::LargestHistogram => "Largest Rectangle in Histogram",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::DailyTemperatures => "Daily Temps",
            Self::LargestHistogram => "Histogram",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::DailyTemperatures => "daily-temps",
            Self::LargestHistogram => "histogram",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "daily-temps" => Some(Self::DailyTemperatures),
            "histogram" => Some(Self::LargestHistogram),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        "O(n)"
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        "O(n)"
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::DailyTemperatures => {
                "Maintain a decreasing stack of unresolved day indices. A warmer day resolves every cooler day sitting on top."
            }
            Self::LargestHistogram => {
                "Maintain an increasing stack of bar indices. When a shorter bar arrives, popped bars immediately reveal their widest rectangle."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::DailyTemperatures => &[
                "stack = []  // indices, decreasing temps",
                "for i in 0..n:",
                "  while stack non-empty and t[i] > t[top]:",
                "    prev = stack.pop()",
                "    ans[prev] = i - prev",
                "  stack.push(i)",
            ],
            Self::LargestHistogram => &[
                "stack = []  // indices, increasing heights",
                "for i in 0..=n (sentinel h=0 at n):",
                "  while stack non-empty and h[i] < h[top]:",
                "    height = h[stack.pop()]",
                "    width = i if empty else i - top - 1",
                "    best = max(best, height * width)",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonotonicStackState {
    pub strip: CellStripScene,
    pub stack: Vec<(usize, i32)>,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

fn build_strip(
    values: &[i32],
    cursor: Option<usize>,
    stack: &[(usize, i32)],
    resolved: &[usize],
) -> CellStripScene {
    let on_stack = |idx: usize| stack.iter().any(|&(s, _)| s == idx);
    let cells = values
        .iter()
        .enumerate()
        .map(|(index, val)| {
            let tone = if cursor == Some(index) {
                CellTone::Pivot
            } else if resolved.contains(&index) {
                CellTone::Sorted
            } else if on_stack(index) {
                CellTone::Compare
            } else {
                CellTone::Default
            };
            StripCell {
                index,
                value: val.to_string(),
                tone,
            }
        })
        .collect();

    let mut pointers = Vec::new();
    if let Some(i) = cursor
        && i < values.len()
    {
        pointers.push(StripPointer {
            label: "i",
            index: i,
            tone: CellTone::Pivot,
        });
    }

    CellStripScene {
        cells,
        pointers,
        active_window: None,
    }
}

#[must_use]
pub fn build_monotonic_stack_timeline(
    algo: MonotonicStackAlgorithm,
) -> Timeline<MonotonicStackState> {
    match algo {
        MonotonicStackAlgorithm::DailyTemperatures => {
            build_daily_temperatures_timeline(&[73, 74, 75, 71, 69, 72, 76, 73])
        }
        MonotonicStackAlgorithm::LargestHistogram => build_histogram_timeline(&[2, 1, 5, 6, 2, 3]),
    }
}

#[must_use]
pub fn build_daily_temperatures_timeline(temps: &[i32]) -> Timeline<MonotonicStackState> {
    let mut timeline = Timeline::new();
    let n = temps.len();
    let mut ans = vec![0usize; n];
    let mut stack: Vec<(usize, i32)> = Vec::new();
    let mut resolved: Vec<usize> = Vec::new();
    let mut ops = 0usize;

    timeline.push(
        MonotonicStackState {
            strip: build_strip(temps, None, &stack, &resolved),
            stack: stack.clone(),
            metrics: vec![("Answers", format!("{ans:?}"))],
            operations: ops,
            result: format!("{ans:?}"),
        },
        "Initial",
        format!("Find days to wait for a warmer temperature across {temps:?}."),
        Some(0),
    );

    for (i, &t) in temps.iter().enumerate() {
        while let Some(&(prev_idx, prev_temp)) = stack.last() {
            if t > prev_temp {
                stack.pop();
                let wait = i - prev_idx;
                if let Some(slot) = ans.get_mut(prev_idx) {
                    *slot = wait;
                }
                resolved.push(prev_idx);
                ops += 1;
                timeline.push(
                    MonotonicStackState {
                        strip: build_strip(temps, Some(i), &stack, &resolved),
                        stack: stack.clone(),
                        metrics: vec![
                            ("Resolved", format!("day {prev_idx} → +{wait}d")),
                            ("Answers", format!("{ans:?}")),
                        ],
                        operations: ops,
                        result: format!("{ans:?}"),
                    },
                    "Pop",
                    format!("Day {i} ({t}°) > day {prev_idx} ({prev_temp}°): wait {wait} day(s)."),
                    Some(4),
                );
            } else {
                break;
            }
        }

        stack.push((i, t));
        ops += 1;
        timeline.push(
            MonotonicStackState {
                strip: build_strip(temps, Some(i), &stack, &resolved),
                stack: stack.clone(),
                metrics: vec![
                    ("Push", format!("({i}, {t}°)")),
                    ("Stack Len", stack.len().to_string()),
                ],
                operations: ops,
                result: format!("{ans:?}"),
            },
            "Push",
            format!("Push day {i} ({t}°) onto the decreasing stack."),
            Some(5),
        );
    }

    let result = format!("{ans:?}");
    timeline.push(
        MonotonicStackState {
            strip: build_strip(temps, None, &stack, &resolved),
            stack,
            metrics: vec![("Answers", result.clone()), ("Ops", ops.to_string())],
            operations: ops,
            result,
        },
        "Done",
        format!("Finished in {ops} push/pop operations: {ans:?}."),
        None,
    );

    timeline
}

#[must_use]
pub fn build_histogram_timeline(heights: &[i32]) -> Timeline<MonotonicStackState> {
    let mut timeline = Timeline::new();
    let n = heights.len();
    let mut stack: Vec<(usize, i32)> = Vec::new();
    let mut best = 0i64;
    let mut ops = 0usize;

    timeline.push(
        MonotonicStackState {
            strip: build_strip(heights, None, &stack, &[]),
            stack: stack.clone(),
            metrics: vec![("Best Area", "0".to_string())],
            operations: ops,
            result: "0".to_string(),
        },
        "Initial",
        format!("Find the largest axis-aligned rectangle in histogram {heights:?}."),
        Some(0),
    );

    for i in 0..=n {
        let curr_h = if i < n {
            heights.get(i).copied().unwrap_or(0)
        } else {
            0
        };

        while let Some(&(_, top_h)) = stack.last() {
            if curr_h < top_h {
                let Some((_, popped_h)) = stack.pop() else {
                    break;
                };
                let width = match stack.last() {
                    Some(&(left_idx, _)) => i.saturating_sub(left_idx + 1),
                    None => i,
                };
                let area = i64::from(popped_h.max(0)) * (width as i64);
                best = best.max(area);
                ops += 1;

                timeline.push(
                    MonotonicStackState {
                        strip: build_strip(heights, (i < n).then_some(i), &stack, &[]),
                        stack: stack.clone(),
                        metrics: vec![
                            ("Rect", format!("{popped_h} × {width} = {area}")),
                            ("Best Area", best.to_string()),
                        ],
                        operations: ops,
                        result: best.to_string(),
                    },
                    "Area",
                    format!(
                        "Pop height {popped_h}: width {width} gives area {area} (best {best})."
                    ),
                    Some(5),
                );
            } else {
                break;
            }
        }

        if i < n {
            stack.push((i, curr_h));
            ops += 1;
            timeline.push(
                MonotonicStackState {
                    strip: build_strip(heights, Some(i), &stack, &[]),
                    stack: stack.clone(),
                    metrics: vec![
                        ("Push", format!("({i}, {curr_h})")),
                        ("Best Area", best.to_string()),
                    ],
                    operations: ops,
                    result: best.to_string(),
                },
                "Push",
                format!("Push bar {i} (height {curr_h}) onto the increasing stack."),
                Some(1),
            );
        }
    }

    let result = best.to_string();
    timeline.push(
        MonotonicStackState {
            strip: build_strip(heights, None, &[], &[]),
            stack: Vec::new(),
            metrics: vec![("Best Area", result.clone()), ("Ops", ops.to_string())],
            operations: ops,
            result,
        },
        "Done",
        format!("Largest rectangle area is {best}."),
        None,
    );

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn brute_daily_temps(temps: &[i32]) -> Vec<usize> {
        let mut ans = vec![0usize; temps.len()];
        for (i, &t) in temps.iter().enumerate() {
            for (j, &u) in temps.iter().enumerate().skip(i + 1) {
                if u > t {
                    ans[i] = j - i;
                    break;
                }
            }
        }
        ans
    }

    fn brute_histogram(heights: &[i32]) -> i64 {
        let mut best = 0i64;
        for i in 0..heights.len() {
            let mut min_h = heights[i];
            for (j, &h) in heights.iter().enumerate().skip(i) {
                min_h = min_h.min(h);
                let area = i64::from(min_h.max(0)) * ((j - i + 1) as i64);
                best = best.max(area);
            }
        }
        best
    }

    #[test]
    fn representative_monotonic_stack_results() {
        let temps_tl = build_monotonic_stack_timeline(MonotonicStackAlgorithm::DailyTemperatures);
        assert_eq!(
            temps_tl.frames().last().map(|f| f.state.result.as_str()),
            Some("[1, 1, 4, 2, 1, 1, 0, 0]")
        );
        let hist_tl = build_monotonic_stack_timeline(MonotonicStackAlgorithm::LargestHistogram);
        assert_eq!(
            hist_tl.frames().last().map(|f| f.state.result.as_str()),
            Some("10")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]
        #[test]
        fn proptest_daily_temps_matches_brute_force(
            temps in prop::collection::vec(40i32..110i32, 0..14)
        ) {
            let tl = build_daily_temperatures_timeline(&temps);
            let expected = format!("{:?}", brute_daily_temps(&temps));
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
        }

        #[test]
        fn proptest_histogram_matches_brute_force(
            heights in prop::collection::vec(0i32..16i32, 0..14)
        ) {
            let tl = build_histogram_timeline(&heights);
            let expected = brute_histogram(&heights).to_string();
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
            for frame in tl.frames() {
                prop_assert!(frame.state.strip.validate());
            }
        }
    }
}
