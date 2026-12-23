use std::collections::BTreeMap;

use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwoPointerAlgorithm {
    LongestSubstring,
    MinWindow,
    MaxWater,
    ThreeSum,
    TrapRain,
    FixedWindow,
    FastSlow,
}

impl TwoPointerAlgorithm {
    pub const ALL: &'static [Self] = &[
        Self::LongestSubstring,
        Self::MinWindow,
        Self::MaxWater,
        Self::ThreeSum,
        Self::TrapRain,
        Self::FixedWindow,
        Self::FastSlow,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::LongestSubstring => "Longest Substring Without Repeating Characters",
            Self::MinWindow => "Minimum Window Substring",
            Self::MaxWater => "Container With Most Water",
            Self::ThreeSum => "3Sum",
            Self::TrapRain => "Trapping Rain Water",
            Self::FixedWindow => "Fixed-Size Window Maximum Sum",
            Self::FastSlow => "Fast & Slow Pointers (Middle Node)",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::LongestSubstring => "Longest Substring",
            Self::MinWindow => "Min Window",
            Self::MaxWater => "Max Water",
            Self::ThreeSum => "3Sum",
            Self::TrapRain => "Trap Rain",
            Self::FixedWindow => "Fixed Window",
            Self::FastSlow => "Fast / Slow",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::LongestSubstring => "longest-substring",
            Self::MinWindow => "min-window",
            Self::MaxWater => "max-water",
            Self::ThreeSum => "three-sum",
            Self::TrapRain => "trap-rain",
            Self::FixedWindow => "fixed-window",
            Self::FastSlow => "fast-slow",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "longest-substring" => Some(Self::LongestSubstring),
            "min-window" => Some(Self::MinWindow),
            "max-water" => Some(Self::MaxWater),
            "three-sum" => Some(Self::ThreeSum),
            "trap-rain" => Some(Self::TrapRain),
            "fixed-window" => Some(Self::FixedWindow),
            "fast-slow" => Some(Self::FastSlow),
            _ => None,
        }
    }

    #[must_use]
    pub const fn pattern(self) -> &'static str {
        match self {
            Self::LongestSubstring | Self::MinWindow => "Variable Window · Expand + Shrink",
            Self::FixedWindow => "Fixed Window · Slide",
            Self::MaxWater | Self::TrapRain => "Opposite Ends · Converging Pointers",
            Self::ThreeSum => "Sort + Opposite Ends",
            Self::FastSlow => "Fast & Slow · Same Direction",
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::LongestSubstring
            | Self::MinWindow
            | Self::MaxWater
            | Self::ThreeSum
            | Self::TrapRain
            | Self::FixedWindow
            | Self::FastSlow => "O(n)",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::LongestSubstring | Self::MinWindow => "O(k) alphabet/window",
            Self::ThreeSum => "O(1) excluding output",
            Self::MaxWater | Self::TrapRain | Self::FixedWindow | Self::FastSlow => "O(1)",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::LongestSubstring => {
                "Expand the right edge one character at a time; when a duplicate enters, shrink the left edge until the window is unique again. Each index moves at most once, so the scan stays linear."
            }
            Self::MinWindow => {
                "Expand until every required character is covered, then shrink from the left as far as possible. Every shrink is a candidate answer and every left pointer moves only forward."
            }
            Self::MaxWater => {
                "The shorter wall limits the container. Move only that pointer inward, because keeping it can never increase the width and its height is already the bottleneck."
            }
            Self::ThreeSum => {
                "Sort the array, fix index i, then converge L and R. If the sum is too small, raise L; if too large, lower R; skip duplicates to avoid repeated triplets."
            }
            Self::TrapRain => {
                "Water above an index is limited by the shorter of the highest wall to its left and right. Converging pointers maintain both running maxima in one pass."
            }
            Self::FixedWindow => {
                "Once the first window sum is known, every slide subtracts the element leaving on the left and adds the single element entering on the right."
            }
            Self::FastSlow => {
                "Advance fast by two nodes and slow by one. When fast reaches the end, slow has travelled half the distance—straight to the middle."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::LongestSubstring => &[
                "seen = {}; left = 0; best = 0",
                "for right in 0..n:",
                "  seen[s[right]] += 1",
                "  while seen[s[right]] > 1:",
                "    seen[s[left]] -= 1; left += 1",
                "  best = max(best, right - left + 1)",
            ],
            Self::MinWindow => &[
                "need = count(t); have = 0; left = 0; best = none",
                "for right in 0..n:",
                "  add s[right] to window; update have",
                "  while have == need.len():",
                "    if window shorter than best: record [left, right]",
                "    remove s[left]; left += 1",
            ],
            Self::MaxWater => &[
                "left = 0; right = n - 1; best = 0",
                "while left < right:",
                "  width = right - left",
                "  area = min(h[left], h[right]) * width",
                "  best = max(best, area)",
                "  if h[left] < h[right]: left += 1 else: right -= 1",
            ],
            Self::ThreeSum => &[
                "sort(values); found = []",
                "for i in 0..n - 2:",
                "  left = i + 1; right = n - 1",
                "  while left < right:",
                "    sum = a[i] + a[left] + a[right]",
                "    if sum == 0: record triplet; advance left and right",
                "    else if sum < 0: left += 1 else: right -= 1",
            ],
            Self::TrapRain => &[
                "left = 0; right = n - 1; left_max = right_max = 0",
                "while left < right:",
                "  if h[left] <= h[right]:",
                "    left_max = max(left_max, h[left])",
                "    water += left_max - h[left]; left += 1",
                "  else: symmetric on right",
            ],
            Self::FixedWindow => &[
                "sum = sum(values[0..k]); best = sum",
                "for right in k..n:",
                "  sum += values[right]",
                "  sum -= values[right - k]",
                "  best = max(best, sum)",
                "return best",
            ],
            Self::FastSlow => &[
                "slow = 0; fast = 0",
                "while fast + 1 < n:",
                "  slow += 1",
                "  fast += 2",
                "return slow  // middle node",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricEntry {
    pub label: &'static str,
    pub value: String,
}

impl MetricEntry {
    #[must_use]
    pub fn new(label: &'static str, value: impl Into<String>) -> Self {
        Self {
            label,
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreqEntry {
    pub label: String,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoPointerState {
    pub strip: CellStripScene,
    pub frequencies: Vec<FreqEntry>,
    pub metrics: Vec<MetricEntry>,
    pub comparisons: usize,
    pub updates: usize,
    pub answer: String,
}

fn make_strip(
    values: &[String],
    window: Option<(usize, usize)>,
    pointers: &[(&'static str, usize)],
    compare: &[usize],
    selected: &[usize],
) -> CellStripScene {
    let len = values.len();
    let cells = values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let tone = if selected.contains(&index) {
                CellTone::Sorted
            } else if compare.contains(&index) {
                CellTone::Compare
            } else if window.is_some_and(|(lo, hi)| index >= lo && index <= hi) {
                CellTone::Swap
            } else {
                CellTone::Default
            };
            StripCell {
                index,
                value: value.clone(),
                tone,
            }
        })
        .collect();
    let pointer_cells = pointers
        .iter()
        .filter(|(_, index)| *index < len)
        .map(|(label, index)| StripPointer {
            label,
            index: *index,
            tone: CellTone::Pivot,
        })
        .collect();
    let active_window = window.filter(|(lo, hi)| len > 0 && lo <= hi && *hi < len);
    CellStripScene {
        cells,
        pointers: pointer_cells,
        active_window,
    }
}

fn state_with(
    strip: CellStripScene,
    frequencies: Vec<FreqEntry>,
    metrics: Vec<MetricEntry>,
    comparisons: usize,
    updates: usize,
    answer: impl Into<String>,
) -> TwoPointerState {
    TwoPointerState {
        strip,
        frequencies,
        metrics,
        comparisons,
        updates,
        answer: answer.into(),
    }
}

fn freq_entries(map: &BTreeMap<char, usize>) -> Vec<FreqEntry> {
    map.iter()
        .map(|(ch, &count)| FreqEntry {
            label: ch.to_string(),
            count,
        })
        .collect()
}

fn numeric_values(values: &[i32]) -> Vec<String> {
    values.iter().map(i32::to_string).collect()
}

fn height_values(values: &[u32]) -> Vec<String> {
    values.iter().map(u32::to_string).collect()
}

fn char_values(text: &str) -> Vec<String> {
    text.chars().map(|ch| ch.to_string()).collect()
}

/// Length of the longest substring with no repeated characters.
#[must_use]
pub fn longest_unique_len(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    let mut left = 0usize;
    let mut best = 0usize;
    for (right, &ch) in chars.iter().enumerate() {
        *counts.entry(ch).or_insert(0) += 1;
        while counts.get(&ch).copied().unwrap_or(0) > 1 {
            if let Some(left_ch) = chars.get(left)
                && let Some(count) = counts.get_mut(left_ch)
            {
                *count = (*count).saturating_sub(1);
                if *count == 0 {
                    counts.remove(left_ch);
                }
            }
            left += 1;
        }
        best = best.max(right.saturating_sub(left) + 1);
    }
    best
}

/// Character-index bounds `[left, right]` of a minimum window covering `target`.
#[must_use]
pub fn min_window_bounds(source: &str, target: &str) -> Option<(usize, usize)> {
    let source_chars: Vec<char> = source.chars().collect();
    let mut need = BTreeMap::new();
    for ch in target.chars() {
        *need.entry(ch).or_insert(0usize) += 1;
    }
    if need.is_empty() {
        return None;
    }
    let mut window = BTreeMap::new();
    let mut have = 0usize;
    let mut left = 0usize;
    let mut best: Option<(usize, usize)> = None;
    for (right, &ch) in source_chars.iter().enumerate() {
        if need.contains_key(&ch) {
            let count = window.entry(ch).or_insert(0usize);
            *count += 1;
            if *count == need.get(&ch).copied().unwrap_or(0) {
                have += 1;
            }
        }
        while have == need.len() {
            best = match best {
                Some((bl, br)) if br.saturating_sub(bl) <= right.saturating_sub(left) => {
                    Some((bl, br))
                }
                _ => Some((left, right)),
            };
            if let Some(left_ch) = source_chars.get(left)
                && let Some(count) = window.get_mut(left_ch)
            {
                if *count == need.get(left_ch).copied().unwrap_or(0) {
                    have = have.saturating_sub(1);
                }
                *count = (*count).saturating_sub(1);
            }
            left += 1;
        }
    }
    best
}

/// Maximum container area formed by two heights.
#[must_use]
pub fn max_water_area(heights: &[u32]) -> u32 {
    let mut left = 0usize;
    let mut right = heights.len().saturating_sub(1);
    let mut best = 0u32;
    while left < right && right < heights.len() {
        let Some(&lh) = heights.get(left) else {
            break;
        };
        let Some(&rh) = heights.get(right) else {
            break;
        };
        let width = (right - left) as u32;
        best = best.max(lh.min(rh).saturating_mul(width));
        if lh < rh {
            left += 1;
        } else {
            right = right.saturating_sub(1);
        }
    }
    best
}

/// Unique sorted triplets that sum to zero.
#[must_use]
pub fn three_sum(values: &[i32]) -> Vec<[i32; 3]> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mut found: Vec<[i32; 3]> = Vec::new();
    let n = sorted.len();
    for i in 0..n.saturating_sub(2) {
        if i > 0 && sorted.get(i) == sorted.get(i.saturating_sub(1)) {
            continue;
        }
        let Some(&first) = sorted.get(i) else {
            continue;
        };
        let mut left = i + 1;
        let mut right = n.saturating_sub(1);
        while left < right {
            let (Some(&lv), Some(&rv)) = (sorted.get(left), sorted.get(right)) else {
                break;
            };
            let sum = first.saturating_add(lv).saturating_add(rv);
            if sum == 0 {
                found.push([first, lv, rv]);
                let lv_skip = lv;
                let rv_skip = rv;
                while left < right && sorted.get(left) == Some(&lv_skip) {
                    left += 1;
                }
                while left < right && sorted.get(right) == Some(&rv_skip) {
                    right = right.saturating_sub(1);
                }
            } else if sum < 0 {
                left += 1;
            } else {
                right = right.saturating_sub(1);
            }
        }
    }
    found
}

/// Total water trapped between heights.
#[must_use]
pub fn trap_rain_water(heights: &[u32]) -> u32 {
    let mut left = 0usize;
    let mut right = heights.len().saturating_sub(1);
    let mut left_max = 0u32;
    let mut right_max = 0u32;
    let mut water = 0u32;
    while left < right && right < heights.len() {
        let (Some(&lh), Some(&rh)) = (heights.get(left), heights.get(right)) else {
            break;
        };
        if lh <= rh {
            left_max = left_max.max(lh);
            water = water.saturating_add(left_max.saturating_sub(lh));
            left += 1;
        } else {
            right_max = right_max.max(rh);
            water = water.saturating_add(right_max.saturating_sub(rh));
            right = right.saturating_sub(1);
        }
    }
    water
}

/// Best sum of a fixed window of length `k`.
#[must_use]
pub fn max_fixed_window_sum(values: &[i32], k: usize) -> Option<i32> {
    if k == 0 || values.len() < k {
        return None;
    }
    let mut sum: i32 = values.iter().take(k).copied().sum();
    let mut best = sum;
    for right in k..values.len() {
        sum = sum
            .saturating_add(values.get(right).copied().unwrap_or(0))
            .saturating_sub(values.get(right - k).copied().unwrap_or(0));
        best = best.max(sum);
    }
    Some(best)
}

/// Index reached by a one-step slow pointer when a two-step pointer finishes.
#[must_use]
pub fn fast_slow_middle_index(len: usize) -> Option<usize> {
    if len == 0 { None } else { Some(len / 2) }
}

fn longest_metrics(best: usize, window_len: usize) -> Vec<MetricEntry> {
    vec![
        MetricEntry::new("Best length", best.to_string()),
        MetricEntry::new("Window", window_len.to_string()),
    ]
}

/// Builds the sliding-window timeline for Longest Substring Without Repeating Characters.
#[must_use]
pub fn build_longest_substring_timeline(text: &str) -> Timeline<TwoPointerState> {
    let values = char_values(text);
    let chars: Vec<char> = text.chars().collect();
    let mut timeline = Timeline::new();
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    let mut left = 0usize;
    let mut best = 0usize;
    let mut best_bounds: Option<(usize, usize)> = None;
    let mut comparisons = 0usize;
    let mut updates = 0usize;

    let initial_window = if values.is_empty() {
        None
    } else {
        Some((0, 0))
    };
    let initial_strip = make_strip(&values, initial_window, &[("L", 0), ("R", 0)], &[], &[]);
    let initial = state_with(
        initial_strip,
        Vec::new(),
        longest_metrics(0, 0),
        comparisons,
        updates,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Longest unique substring of \"{text}\": expand R, shrink L whenever a count exceeds 1."
        ),
        Some(0),
    );

    for (right, &ch) in chars.iter().enumerate() {
        *counts.entry(ch).or_insert(0) += 1;
        updates += 1;
        let window_len = right.saturating_sub(left) + 1;
        let expand_strip = make_strip(
            &values,
            Some((left, right)),
            &[("L", left), ("R", right)],
            &[right],
            &[],
        );
        timeline.push(
            state_with(
                expand_strip,
                freq_entries(&counts),
                longest_metrics(best, window_len),
                comparisons,
                updates,
                best.to_string(),
            ),
            "Expand",
            format!(
                "Expand R to index {right} ('{ch}'); window is now [{}..={right}].",
                left
            ),
            Some(1),
        );

        while counts.get(&ch).copied().unwrap_or(0) > 1 {
            if let Some(&left_ch) = chars.get(left) {
                if let Some(count) = counts.get_mut(&left_ch) {
                    *count = (*count).saturating_sub(1);
                    if *count == 0 {
                        counts.remove(&left_ch);
                    }
                }
                updates += 1;
                comparisons += 1;
                let removed = left;
                left += 1;
                let shrunk_len = right.saturating_sub(left) + 1;
                let shrink_strip = make_strip(
                    &values,
                    Some((left, right)),
                    &[("L", left), ("R", right)],
                    &[removed],
                    &[],
                );
                timeline.push(
                    state_with(
                        shrink_strip,
                        freq_entries(&counts),
                        longest_metrics(best, shrunk_len),
                        comparisons,
                        updates,
                        best.to_string(),
                    ),
                    "Shrink",
                    format!(
                        "Duplicate '{ch}' remains, so drop index {removed} ('{left_ch}') and move L to {left}."
                    ),
                    Some(2),
                );
            } else {
                break;
            }
        }

        let current_len = right.saturating_sub(left) + 1;
        if current_len > best {
            best = current_len;
            best_bounds = Some((left, right));
            let best_strip = make_strip(
                &values,
                Some((left, right)),
                &[("L", left), ("R", right)],
                &[],
                &[],
            );
            timeline.push(
                state_with(
                    best_strip,
                    freq_entries(&counts),
                    longest_metrics(best, current_len),
                    comparisons,
                    updates,
                    best.to_string(),
                ),
                "Best",
                format!(
                    "New best length {best}: \"{}\".",
                    chars
                        .get(left..=right)
                        .map(|slice| slice.iter().collect::<String>())
                        .unwrap_or_default()
                ),
                Some(5),
            );
        }
    }

    let (final_window, final_selected, final_pointers) = match best_bounds {
        Some((lo, hi)) => (
            Some((lo, hi)),
            (lo..=hi).collect::<Vec<_>>(),
            vec![("L", lo), ("R", hi)],
        ),
        None => (None, Vec::new(), Vec::new()),
    };
    let final_strip = make_strip(&values, final_window, &final_pointers, &[], &final_selected);
    let result = best_bounds
        .and_then(|(lo, hi)| chars.get(lo..=hi))
        .map(|slice| slice.iter().collect::<String>())
        .unwrap_or_default();
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            longest_metrics(best, best),
            comparisons,
            updates,
            best.to_string(),
        ),
        "Done",
        format!("Longest unique substring is \"{result}\" with length {best}."),
        None,
    );
    timeline
}

fn min_window_metrics(best_len: usize, covered: usize, need_len: usize) -> Vec<MetricEntry> {
    vec![
        MetricEntry::new(
            "Best",
            if best_len == usize::MAX {
                "—".to_string()
            } else {
                best_len.to_string()
            },
        ),
        MetricEntry::new("Covered", format!("{covered}/{need_len}")),
    ]
}

/// Builds the variable-window timeline for Minimum Window Substring.
#[must_use]
pub fn build_min_window_timeline(source: &str, target: &str) -> Timeline<TwoPointerState> {
    let values = char_values(source);
    let chars: Vec<char> = source.chars().collect();
    let mut need: BTreeMap<char, usize> = BTreeMap::new();
    for ch in target.chars() {
        *need.entry(ch).or_insert(0) += 1;
    }
    let need_len = need.len();
    let mut timeline = Timeline::new();
    let mut window: BTreeMap<char, usize> = BTreeMap::new();
    let mut have = 0usize;
    let mut left = 0usize;
    let mut best: Option<(usize, usize)> = None;
    let mut best_len = usize::MAX;
    let mut comparisons = 0usize;
    let mut updates = 0usize;

    let initial_strip = make_strip(
        &values,
        if values.is_empty() {
            None
        } else {
            Some((0, 0))
        },
        &[("L", 0), ("R", 0)],
        &[],
        &[],
    );
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Target", format!("\"{target}\"")),
                MetricEntry::new("Best", "—"),
                MetricEntry::new("Covered", format!("0/{need_len}")),
            ],
            comparisons,
            updates,
            "",
        ),
        "Initial",
        format!(
            "Find the shortest window in \"{source}\" containing every character of \"{target}\". Expand R for coverage, shrink L for minimality."
        ),
        Some(0),
    );

    if need_len == 0 {
        timeline.push(
            state_with(
                make_strip(&values, None, &[], &[], &[]),
                Vec::new(),
                vec![MetricEntry::new("Target", "empty")],
                0,
                0,
                "",
            ),
            "Done",
            "An empty target needs no window; the answer is empty.",
            None,
        );
        return timeline;
    }

    for (right, &ch) in chars.iter().enumerate() {
        if let Some(&required) = need.get(&ch) {
            let count = window.entry(ch).or_insert(0);
            *count += 1;
            updated_count(&mut updates);
            if *count == required {
                have += 1;
            }
        } else {
            *window.entry(ch).or_insert(0) += 1;
            updates += 1;
        }
        let compare_cell = [right];
        let expand_strip = make_strip(
            &values,
            Some((left, right)),
            &[("L", left), ("R", right)],
            &compare_cell,
            &[],
        );
        timeline.push(
            state_with(
                expand_strip,
                freq_entries(&window),
                min_window_metrics(best_len, have, need_len),
                comparisons,
                updates,
                best.and_then(|(lo, hi)| chars.get(lo..=hi))
                    .map(|slice| slice.iter().collect::<String>())
                    .unwrap_or_default(),
            ),
            "Expand",
            if have == need_len {
                format!("Expand R to {right}: all {need_len} required characters are covered.")
            } else {
                format!("Expand R to {right}: covered {have} of {need_len} required characters.")
            },
            Some(1),
        );

        while have == need_len {
            let candidate_len = right.saturating_sub(left) + 1;
            comparisons += 1;
            if candidate_len < best_len {
                best_len = candidate_len;
                best = Some((left, right));
                let candidate_strip = make_strip(
                    &values,
                    Some((left, right)),
                    &[("L", left), ("R", right)],
                    &[],
                    &[],
                );
                timeline.push(
                    state_with(
                        candidate_strip,
                        freq_entries(&window),
                        min_window_metrics(best_len, have, need_len),
                        comparisons,
                        updates,
                        chars
                            .get(left..=right)
                            .map(|slice| slice.iter().collect::<String>())
                            .unwrap_or_default(),
                    ),
                    "Best",
                    format!(
                        "Valid window [{}..={right}] has length {candidate_len}; save it as the new best.",
                        left
                    ),
                    Some(4),
                );
            }

            if let Some(&left_ch) = chars.get(left) {
                if let Some(count) = window.get_mut(&left_ch) {
                    if let Some(&required) = need.get(&left_ch)
                        && *count == required
                    {
                        have = have.saturating_sub(1);
                    }
                    *count = (*count).saturating_sub(1);
                    if *count == 0 {
                        window.remove(&left_ch);
                    }
                }
                updates += 1;
                let removed = left;
                left += 1;
                let shrink_window = (left <= right).then_some((left, right));
                let shrink_strip = make_strip(
                    &values,
                    shrink_window,
                    &[("L", left), ("R", right)],
                    &[removed],
                    &[],
                );
                timeline.push(
                    state_with(
                        shrink_strip,
                        freq_entries(&window),
                        min_window_metrics(best_len, have, need_len),
                        comparisons,
                        updates,
                        best
                            .and_then(|(lo, hi)| chars.get(lo..=hi))
                            .map(|slice| slice.iter().collect::<String>())
                            .unwrap_or_default(),
                    ),
                    "Shrink",
                    format!(
                        "Drop index {removed} ('{left_ch}') from the left and move L to {left} to test a tighter window."
                    ),
                    Some(2),
                );
            } else {
                break;
            }
        }
    }

    let (final_window, final_selected, final_pointers) = match best {
        Some((lo, hi)) => (
            Some((lo, hi)),
            (lo..=hi).collect::<Vec<_>>(),
            vec![("L", lo), ("R", hi)],
        ),
        None => (None, Vec::new(), Vec::new()),
    };
    let final_strip = make_strip(&values, final_window, &final_pointers, &[], &final_selected);
    let result = best
        .and_then(|(lo, hi)| chars.get(lo..=hi))
        .map(|slice| slice.iter().collect::<String>())
        .unwrap_or_default();
    let done_narration = if best.is_some() {
        format!(
            "Minimum window is \"{result}\" with length {best_len}; both pointers have swept the input once."
        )
    } else {
        "No window in the source contains all required characters.".to_string()
    };
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            min_window_metrics(best_len, 0, need_len),
            comparisons,
            updates,
            result,
        ),
        "Done",
        done_narration,
        None,
    );
    timeline
}

fn updated_count(counter: &mut usize) {
    *counter = counter.saturating_add(1);
}

/// Builds the opposite-ends timeline for Container With Most Water.
#[must_use]
pub fn build_max_water_timeline(heights: &[u32]) -> Timeline<TwoPointerState> {
    let values = height_values(heights);
    let n = heights.len();
    let mut timeline = Timeline::new();
    let mut left = 0usize;
    let mut right = n.saturating_sub(1);
    let mut best = 0u32;
    let mut best_pair: Option<(usize, usize)> = None;
    let mut comparisons = 0usize;
    let mut updates = 0usize;

    let initial_window = (n >= 2).then_some((0, n.saturating_sub(1)));
    let initial_strip = make_strip(&values, initial_window, &[("L", 0), ("R", right)], &[], &[]);
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Best area", "0"),
                MetricEntry::new("Current area", "0"),
                MetricEntry::new("Width", (n.saturating_sub(1)).to_string()),
            ],
            comparisons,
            updates,
            "0",
        ),
        "Initial",
        format!("Heights {heights:?}: start L at the first wall and R at the last wall."),
        Some(0),
    );

    while left < right {
        let (Some(&lh), Some(&rh)) = (heights.get(left), heights.get(right)) else {
            break;
        };
        let width = right - left;
        let area = lh.min(rh).saturating_mul(width as u32);
        comparisons += 1;
        let improved = area > best;
        if improved {
            best = area;
            best_pair = Some((left, right));
        }
        let measure_strip = make_strip(
            &values,
            Some((left, right)),
            &[("L", left), ("R", right)],
            &[left, right],
            &[],
        );
        timeline.push(
            state_with(
                measure_strip,
                Vec::new(),
                vec![
                    MetricEntry::new("Best area", best.to_string()),
                    MetricEntry::new("Current area", area.to_string()),
                    MetricEntry::new("Width", width.to_string()),
                ],
                comparisons,
                updates,
                best.to_string(),
            ),
            "Measure",
            format!("width {width} × min({lh}, {rh}) = area {area} (best {best})."),
            Some(3),
        );

        if improved {
            let best_strip = make_strip(
                &values,
                Some((left, right)),
                &[("L", left), ("R", right)],
                &[],
                &[left, right],
            );
            timeline.push(
                state_with(
                    best_strip,
                    Vec::new(),
                    vec![
                        MetricEntry::new("Best area", best.to_string()),
                        MetricEntry::new("Current area", area.to_string()),
                        MetricEntry::new("Width", width.to_string()),
                    ],
                    comparisons,
                    updates,
                    best.to_string(),
                ),
                "Best",
                format!("Area {area} beats the previous best; save walls ({left}, {right})."),
                Some(4),
            );
        }

        if lh < rh {
            left += 1;
        } else {
            right = right.saturating_sub(1);
        }
        updates += 1;
        let moved_window = (left < right).then_some((left, right));
        let moved_strip = make_strip(
            &values,
            moved_window,
            &[("L", left), ("R", right)],
            &[],
            &[],
        );
        let moved_label = if lh < rh { "L" } else { "R" };
        timeline.push(
            state_with(
                moved_strip,
                Vec::new(),
                vec![
                    MetricEntry::new("Best area", best.to_string()),
                    MetricEntry::new("Width", right.saturating_sub(left).to_string()),
                ],
                comparisons,
                updates,
                best.to_string(),
            ),
            "Move",
            format!(
                "The shorter wall limits the area; advance {moved_label}. Next width is {}.",
                right.saturating_sub(left)
            ),
            Some(5),
        );
    }

    let (final_window, final_selected, final_pointers) = match best_pair {
        Some((lo, hi)) => (
            Some((lo, hi)),
            (lo..=hi).collect::<Vec<_>>(),
            vec![("L", lo), ("R", hi)],
        ),
        None => (None, Vec::new(), Vec::new()),
    };
    let final_strip = make_strip(&values, final_window, &final_pointers, &[], &final_selected);
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Best area", best.to_string()),
                MetricEntry::new("Answer", best.to_string()),
            ],
            comparisons,
            updates,
            best.to_string(),
        ),
        "Done",
        match best_pair {
            Some((lo, hi)) => format!(
                "Maximum container area is {best}, formed by walls at indices ({lo}, {hi})."
            ),
            None => "At least two walls are required to hold water; maximum area is 0.".to_string(),
        },
        None,
    );
    timeline
}

fn format_triplets(triplets: &[[i32; 3]]) -> String {
    if triplets.is_empty() {
        return "none".to_string();
    }
    triplets
        .iter()
        .map(|triplet| format!("[{}, {}, {}]", triplet[0], triplet[1], triplet[2]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Builds the sorted opposite-ends timeline for 3Sum.
#[must_use]
pub fn build_three_sum_timeline(input: &[i32]) -> Timeline<TwoPointerState> {
    let mut sorted = input.to_vec();
    sorted.sort_unstable();
    let values = numeric_values(&sorted);
    let n = sorted.len();
    let mut timeline = Timeline::new();
    let mut comparisons = 0usize;
    let mut updates = 0usize;
    let mut found: Vec<[i32; 3]> = Vec::new();
    let mut found_indices: Vec<[usize; 3]> = Vec::new();

    let initial_strip = make_strip(
        &values,
        (n >= 3).then_some((0, n.saturating_sub(1))),
        &[("L", 0), ("R", n.saturating_sub(1))],
        &[],
        &[],
    );
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Triplets", "none"),
                MetricEntry::new("Sum", "—"),
            ],
            comparisons,
            updates,
            "none",
        ),
        "Sorted",
        format!(
            "Sort input {input:?} into {sorted:?}; fix index i, then converge L and R until their sum cancels a[i]."
        ),
        Some(0),
    );

    for i in 0..n.saturating_sub(2) {
        let (Some(&first), Some(&_next_first)) = (sorted.get(i), sorted.get(i + 1)) else {
            continue;
        };
        if i > 0 && sorted.get(i.wrapping_sub(1)) == Some(&first) {
            timeline.push(
                state_with(
                    make_strip(
                        &values,
                        Some((i, n.saturating_sub(1))),
                        &[("i", i), ("R", n.saturating_sub(1))],
                        &[i],
                        &flatten_found(&found_indices),
                    ),
                    Vec::new(),
                    vec![
                        MetricEntry::new("Triplets", format_triplets(&found)),
                        MetricEntry::new("Sum", "skip duplicate i"),
                    ],
                    comparisons,
                    updates,
                    format_triplets(&found),
                ),
                "Skip",
                format!("Skip i = {i}: value {first} was already fixed at the previous index."),
                Some(1),
            );
            continue;
        }
        let mut left = i + 1;
        let mut right = n.saturating_sub(1);
        while left < right {
            let (Some(&lv), Some(&rv)) = (sorted.get(left), sorted.get(right)) else {
                break;
            };
            let sum = first.saturating_add(lv).saturating_add(rv);
            comparisons += 1;
            let selected_before = flatten_found(&found_indices);
            let compare_strip = make_strip(
                &values,
                Some((left, right)),
                &[("i", i), ("L", left), ("R", right)],
                &[i, left, right],
                &selected_before,
            );
            timeline.push(
                state_with(
                    compare_strip,
                    Vec::new(),
                    vec![
                        MetricEntry::new("Triplets", format_triplets(&found)),
                        MetricEntry::new("Sum", sum.to_string()),
                    ],
                    comparisons,
                    updates,
                    format_triplets(&found),
                ),
                "Compare",
                format!("i={i} ({first}), L={left} ({lv}), R={right} ({rv}) → sum {sum}."),
                Some(4),
            );

            if sum == 0 {
                found.push([first, lv, rv]);
                found_indices.push([i, left, right]);
                updates += 1;
                let selected = flatten_found(&found_indices);
                let found_strip = make_strip(
                    &values,
                    Some((left, right)),
                    &[("i", i), ("L", left), ("R", right)],
                    &[],
                    &selected,
                );
                timeline.push(
                    state_with(
                        found_strip,
                        Vec::new(),
                        vec![
                            MetricEntry::new("Triplets", format_triplets(&found)),
                            MetricEntry::new("Sum", "0"),
                        ],
                        comparisons,
                        updates,
                        format_triplets(&found),
                    ),
                    "Found",
                    format!("Zero sum! Record triplet [{first}, {lv}, {rv}], then skip duplicates and tighten both ends."),
                    Some(5),
                );
                while left + 1 < right && sorted.get(left + 1) == Some(&lv) {
                    left += 1;
                    updates += 1;
                }
                while right > left + 1 && sorted.get(right - 1) == Some(&rv) {
                    right = right.saturating_sub(1);
                    updates += 1;
                }
                left += 1;
                right = right.saturating_sub(1);
                updates += 1;
            } else if sum < 0 {
                updates += 1;
                let old_left = left;
                left += 1;
                let moved_strip = make_strip(
                    &values,
                    (left < right).then_some((left, right)),
                    &[("i", i), ("L", left), ("R", right)],
                    &[old_left],
                    &flatten_found(&found_indices),
                );
                timeline.push(
                    state_with(
                        moved_strip,
                        Vec::new(),
                        vec![
                            MetricEntry::new("Triplets", format_triplets(&found)),
                            MetricEntry::new("Sum", sum.to_string()),
                        ],
                        comparisons,
                        updates,
                        format_triplets(&found),
                    ),
                    "Raise L",
                    format!("Sum {sum} is negative; increase L to {left} for a larger value."),
                    Some(4),
                );
            } else {
                updates += 1;
                let old_right = right;
                right = right.saturating_sub(1);
                let moved_strip = make_strip(
                    &values,
                    (left < right).then_some((left, right)),
                    &[("i", i), ("L", left), ("R", right)],
                    &[old_right],
                    &flatten_found(&found_indices),
                );
                timeline.push(
                    state_with(
                        moved_strip,
                        Vec::new(),
                        vec![
                            MetricEntry::new("Triplets", format_triplets(&found)),
                            MetricEntry::new("Sum", sum.to_string()),
                        ],
                        comparisons,
                        updates,
                        format_triplets(&found),
                    ),
                    "Lower R",
                    format!("Sum {sum} is positive; decrease R to {right} for a smaller value."),
                    Some(4),
                );
            }
        }
    }

    let selected = flatten_found(&found_indices);
    let final_strip = make_strip(&values, None, &[], &[], &selected);
    let answer = format_triplets(&found);
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Triplets", answer.clone()),
                MetricEntry::new("Count", found.len().to_string()),
            ],
            comparisons,
            updates,
            answer.clone(),
        ),
        "Done",
        if found.is_empty() {
            "No triplet sums to zero.".to_string()
        } else {
            format!(
                "Found {} unique zero-sum triplet(s): {answer}.",
                found.len()
            )
        },
        None,
    );
    timeline
}

fn flatten_found(found_indices: &[[usize; 3]]) -> Vec<usize> {
    let mut indices: Vec<usize> = found_indices
        .iter()
        .flat_map(|triplet| triplet.iter().copied())
        .collect();
    indices.sort_unstable();
    indices.dedup();
    indices
}

fn trap_metrics(water: u32, left_max: u32, right_max: u32) -> Vec<MetricEntry> {
    vec![
        MetricEntry::new("Water", water.to_string()),
        MetricEntry::new("Left max", left_max.to_string()),
        MetricEntry::new("Right max", right_max.to_string()),
    ]
}

/// Builds the two-pointer timeline for Trapping Rain Water.
#[must_use]
pub fn build_trap_rain_timeline(heights: &[u32]) -> Timeline<TwoPointerState> {
    let values = height_values(heights);
    let n = heights.len();
    let mut timeline = Timeline::new();
    let mut left = 0usize;
    let mut right = n.saturating_sub(1);
    let mut left_max = 0u32;
    let mut right_max = 0u32;
    let mut water = 0u32;
    let mut comparisons = 0usize;
    let mut updates = 0usize;
    let mut processed: Vec<usize> = Vec::new();

    let initial_strip = make_strip(
        &values,
        (n >= 2).then_some((0, n.saturating_sub(1))),
        &[("L", 0), ("R", right)],
        &[],
        &[],
    );
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            trap_metrics(0, 0, 0),
            comparisons,
            updates,
            "0",
        ),
        "Initial",
        format!(
            "Heights {heights:?}: converge L and R while tracking the tallest wall seen from each side."
        ),
        Some(0),
    );

    while left < right {
        let (Some(&lh), Some(&rh)) = (heights.get(left), heights.get(right)) else {
            break;
        };
        comparisons += 1;
        let (moved, source_label, boundary, boundary_max) = if lh <= rh {
            left_max = left_max.max(lh);
            water = water.saturating_add(left_max.saturating_sub(lh));
            let moved = left;
            left += 1;
            (moved, "left", lh, left_max)
        } else {
            right_max = right_max.max(rh);
            water = water.saturating_add(right_max.saturating_sub(rh));
            let moved = right;
            right = right.saturating_sub(1);
            (moved, "right", rh, right_max)
        };
        updates += 1;
        processed.push(moved);
        let active_window = (left < right).then_some((left, right));
        let strip = make_strip(
            &values,
            active_window,
            &[("L", left), ("R", right)],
            &[moved],
            &processed,
        );
        let trapped_here = boundary_max.saturating_sub(boundary);
        timeline.push(
            state_with(
                strip,
                Vec::new(),
                trap_metrics(water, left_max, right_max),
                comparisons,
                updates,
                water.to_string(),
            ),
            if lh <= rh { "Left wall" } else { "Right wall" },
            format!(
                "The {source_label} wall ({boundary}) is shorter; its running max is {boundary_max}, trapping {trapped_here} unit(s) above index {moved}. Total water: {water}."
            ),
            Some(if lh <= rh { 3 } else { 4 }),
        );
    }

    let selected_all: Vec<usize> = (0..n).collect();
    let final_strip = make_strip(&values, None, &[], &[], &selected_all);
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Water", water.to_string()),
                MetricEntry::new("Answer", water.to_string()),
            ],
            comparisons,
            updates,
            water.to_string(),
        ),
        "Done",
        format!(
            "Pointers meet after {comparisons} comparisons; total trapped rainwater is {water} units."
        ),
        None,
    );
    timeline
}

fn window_metrics(k: usize, current: &str, best: &str) -> Vec<MetricEntry> {
    vec![
        MetricEntry::new("k", k.to_string()),
        MetricEntry::new("Window sum", current.to_string()),
        MetricEntry::new("Best sum", best.to_string()),
    ]
}

/// Builds the fixed-size sliding-window timeline.
#[must_use]
pub fn build_fixed_window_timeline(values: &[i32], k: usize) -> Timeline<TwoPointerState> {
    let labels = numeric_values(values);
    let n = values.len();
    let mut timeline = Timeline::new();
    if k == 0 || k > n {
        let summary = if k == 0 {
            "k must be at least 1."
        } else {
            "The window is larger than the input array."
        };
        let strip = make_strip(&labels, None, &[], &[], &[]);
        timeline.push(
            state_with(
                strip.clone(),
                Vec::new(),
                window_metrics(k, "—", "—"),
                0,
                0,
                "—",
            ),
            "Initial",
            format!("Fixed-size window (k = {k}) over {values:?}: {summary}"),
            Some(0),
        );
        timeline.push(
            state_with(strip, Vec::new(), window_metrics(k, "—", "—"), 0, 0, "—"),
            "Done",
            summary.to_string(),
            None,
        );
        return timeline;
    }

    let mut sum: i32 = values.iter().take(k).copied().sum();
    let mut best = sum;
    let mut best_window = (0usize, k - 1);
    let mut comparisons = 0usize;
    let mut updates = k;
    let initial_strip = make_strip(
        &labels,
        Some((0, k - 1)),
        &[("L", 0), ("R", k - 1)],
        &[],
        &[],
    );
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            window_metrics(k, &sum.to_string(), &best.to_string()),
            comparisons,
            updates,
            best.to_string(),
        ),
        "Initial",
        format!("Seed the first window [0..={}] with sum {sum}.", k - 1),
        Some(0),
    );

    for right in k..n {
        let leaving = right - k;
        let Some(&added) = values.get(right) else {
            break;
        };
        let Some(&removed) = values.get(leaving) else {
            break;
        };
        sum = sum.saturating_add(added).saturating_sub(removed);
        comparisons += 1;
        updates += 2;
        let window_left = leaving + 1;
        let improved = sum > best;
        if improved {
            best = sum;
            best_window = (window_left, right);
        }
        let strip = make_strip(
            &labels,
            Some((window_left, right)),
            &[("L", window_left), ("R", right)],
            &[leaving, right],
            &[],
        );
        timeline.push(
            state_with(
                strip,
                Vec::new(),
                window_metrics(k, &sum.to_string(), &best.to_string()),
                comparisons,
                updates,
                best.to_string(),
            ),
            if improved { "Best" } else { "Slide" },
            format!(
                "Slide to [{}..={right}]: add a[{right}] = {added}, subtract a[{leaving}] = {removed}. New sum {sum}; best {best}.",
                window_left
            ),
            Some(3),
        );
    }

    let (bl, br) = best_window;
    let selected: Vec<usize> = (bl..=br).collect();
    let final_strip = make_strip(
        &labels,
        Some((bl, br)),
        &[("L", bl), ("R", br)],
        &[],
        &selected,
    );
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            vec![
                MetricEntry::new("k", k.to_string()),
                MetricEntry::new("Best sum", best.to_string()),
                MetricEntry::new("Window", format!("[{bl}..={br}]")),
            ],
            comparisons,
            updates,
            best.to_string(),
        ),
        "Done",
        format!("Best fixed window of length {k} is [{bl}..={br}] with sum {best}."),
        None,
    );
    timeline
}

/// Builds the fast/slow pointer timeline that finds the middle node.
#[must_use]
pub fn build_fast_slow_timeline(values: &[i32]) -> Timeline<TwoPointerState> {
    let labels = numeric_values(values);
    let n = values.len();
    let mut timeline = Timeline::new();
    if n == 0 {
        let empty = make_strip(&[], None, &[], &[], &[]);
        timeline.push(
            state_with(
                empty.clone(),
                Vec::new(),
                vec![
                    MetricEntry::new("Slow index", "—"),
                    MetricEntry::new("Answer", "—"),
                ],
                0,
                0,
                "—",
            ),
            "Initial",
            "Empty list: there is no middle node.",
            Some(0),
        );
        timeline.push(
            state_with(
                empty,
                Vec::new(),
                vec![
                    MetricEntry::new("Slow index", "—"),
                    MetricEntry::new("Answer", "—"),
                ],
                0,
                0,
                "—",
            ),
            "Done",
            "Empty list: middle index is undefined.".to_string(),
            None,
        );
        return timeline;
    }

    let mut slow = 0usize;
    let mut fast = 0usize;
    let mut comparisons = 0usize;
    let mut updates = 0usize;
    let fast_vis = fast.min(n - 1);
    let initial_strip = make_strip(
        &labels,
        Some((slow, fast_vis)),
        &[("S", slow), ("F", fast_vis)],
        &[],
        &[],
    );
    timeline.push(
        state_with(
            initial_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Slow index", slow.to_string()),
                MetricEntry::new("Fast index", fast.to_string()),
            ],
            comparisons,
            updates,
            slow.to_string(),
        ),
        "Initial",
        format!("Both pointers start at index 0 of {values:?}. Fast moves two cells for every one cell Slow moves."),
        Some(0),
    );

    while fast + 1 < n {
        comparisons += 1;
        slow += 1;
        fast += 2;
        updates += 1;
        let fast_vis = fast.min(n - 1);
        let window = (slow <= fast_vis).then_some((slow, fast_vis));
        let strip = make_strip(
            &labels,
            window,
            &[("S", slow), ("F", fast_vis)],
            &[slow, fast_vis],
            &[],
        );
        let fast_text = if fast >= n {
            format!("{fast} (past end)")
        } else {
            fast.to_string()
        };
        timeline.push(
            state_with(
                strip,
                Vec::new(),
                vec![
                    MetricEntry::new("Slow index", slow.to_string()),
                    MetricEntry::new("Fast index", fast_text.clone()),
                ],
                comparisons,
                updates,
                slow.to_string(),
            ),
            "Advance",
            format!(
                "Fast advances to {fast_text}; Slow lands on index {slow} (value {}).",
                values.get(slow).copied().unwrap_or_default()
            ),
            Some(4),
        );
    }

    let middle = slow.min(n - 1);
    let fast_vis = fast.min(n - 1);
    let middle_value = values.get(middle).copied().unwrap_or_default();
    let final_strip = make_strip(
        &labels,
        Some((middle, middle)),
        &[("S", middle), ("F", fast_vis)],
        &[],
        &[middle],
    );
    timeline.push(
        state_with(
            final_strip,
            Vec::new(),
            vec![
                MetricEntry::new("Slow index", middle.to_string()),
                MetricEntry::new("Node value", middle_value.to_string()),
                MetricEntry::new("Answer", middle.to_string()),
            ],
            comparisons,
            updates,
            middle.to_string(),
        ),
        "Done",
        format!(
            "Fast reached the end, so Slow is at the middle index {middle} (value {middle_value})."
        ),
        None,
    );
    timeline
}

/// Builds the representative timeline for the selected two-pointer algorithm.
#[must_use]
pub fn build_two_pointers_timeline(algorithm: TwoPointerAlgorithm) -> Timeline<TwoPointerState> {
    match algorithm {
        TwoPointerAlgorithm::LongestSubstring => build_longest_substring_timeline("abcabcbb"),
        TwoPointerAlgorithm::MinWindow => build_min_window_timeline("ADOBECODEBANC", "ABC"),
        TwoPointerAlgorithm::MaxWater => build_max_water_timeline(&[1, 8, 6, 2, 5, 4, 8, 3, 7]),
        TwoPointerAlgorithm::ThreeSum => build_three_sum_timeline(&[-1, 0, 1, 2, -1, -4]),
        TwoPointerAlgorithm::TrapRain => {
            build_trap_rain_timeline(&[0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1])
        }
        TwoPointerAlgorithm::FixedWindow => build_fixed_window_timeline(&[2, 1, 5, 1, 3, 2], 3),
        TwoPointerAlgorithm::FastSlow => build_fast_slow_timeline(&[3, 9, 4, 7, 1, 8, 2]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::timeline::Timeline;
    use proptest::prelude::*;

    fn assert_timeline_invariants(
        algorithm: TwoPointerAlgorithm,
        timeline: &Timeline<TwoPointerState>,
    ) {
        assert!(!timeline.is_empty(), "timeline must contain frames");
        assert!(
            timeline.len() <= 1_200,
            "{} produced {} frames",
            algorithm.name(),
            timeline.len()
        );
        let pseudo_len = algorithm.pseudocode().len();
        let mut last_comparisons = 0usize;
        let mut last_updates = 0usize;
        for frame in timeline.frames() {
            let state = &frame.state;
            assert!(
                state.strip.validate(),
                "{} produced an invalid strip",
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
            assert!(state.comparisons >= last_comparisons);
            assert!(state.updates >= last_updates);
            last_comparisons = state.comparisons;
            last_updates = state.updates;
            assert!(!state.metrics.is_empty());
            assert!(state.frequencies.iter().all(|entry| entry.count > 0));
        }
        let last = timeline.frames().last();
        assert_eq!(last.map(|frame| frame.phase), Some("Done"));
    }

    #[test]
    fn representative_timelines_reach_expected_answers() {
        let expected = [
            (TwoPointerAlgorithm::LongestSubstring, "3"),
            (TwoPointerAlgorithm::MinWindow, "BANC"),
            (TwoPointerAlgorithm::MaxWater, "49"),
            (TwoPointerAlgorithm::ThreeSum, "[-1, -1, 2], [-1, 0, 1]"),
            (TwoPointerAlgorithm::TrapRain, "6"),
            (TwoPointerAlgorithm::FixedWindow, "9"),
            (TwoPointerAlgorithm::FastSlow, "3"),
        ];
        for (algorithm, answer) in expected {
            let timeline = build_two_pointers_timeline(algorithm);
            assert_timeline_invariants(algorithm, &timeline);
            let last = timeline.frames().last();
            assert_eq!(last.map(|frame| frame.state.answer.as_str()), Some(answer));
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        #[test]
        fn proptest_longest_substring_matches_reference(
            chars in prop::collection::vec(prop::sample::select(vec!['a', 'b', 'c', 'd']), 0..14)
        ) {
            let text: String = chars.into_iter().collect();
            let timeline = build_longest_substring_timeline(&text);
            assert_timeline_invariants(TwoPointerAlgorithm::LongestSubstring, &timeline);
            let last = timeline.frames().last();
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                longest_unique_len(&text).to_string()
            );
        }

        #[test]
        fn proptest_min_window_matches_reference(
            source_chars in prop::collection::vec(prop::sample::select(vec!['a', 'b', 'c', 'd']), 0..14),
            target_chars in prop::collection::vec(prop::sample::select(vec!['a', 'b']), 1..3),
        ) {
            let source: String = source_chars.into_iter().collect();
            let target: String = target_chars.into_iter().collect();
            let timeline = build_min_window_timeline(&source, &target);
            assert_timeline_invariants(TwoPointerAlgorithm::MinWindow, &timeline);
            let source_vec: Vec<char> = source.chars().collect();
            let expected = min_window_bounds(&source, &target)
                .and_then(|(lo, hi)| source_vec.get(lo..=hi))
                .map(|slice| slice.iter().collect::<String>())
                .unwrap_or_default();
            let last = timeline.frames().last();
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                expected
            );
        }

        #[test]
        fn proptest_max_water_matches_reference(heights in prop::collection::vec(0u32..12, 0..12)) {
            let timeline = build_max_water_timeline(&heights);
            assert_timeline_invariants(TwoPointerAlgorithm::MaxWater, &timeline);
            let last = timeline.frames().last();
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                max_water_area(&heights).to_string()
            );
        }

        #[test]
        fn proptest_three_sum_matches_reference(input in prop::collection::vec(-5i32..=5, 0..9)) {
            let timeline = build_three_sum_timeline(&input);
            assert_timeline_invariants(TwoPointerAlgorithm::ThreeSum, &timeline);
            let last = timeline.frames().last();
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                format_triplets(&three_sum(&input))
            );
        }

        #[test]
        fn proptest_trap_rain_matches_reference(heights in prop::collection::vec(0u32..8, 0..12)) {
            let timeline = build_trap_rain_timeline(&heights);
            assert_timeline_invariants(TwoPointerAlgorithm::TrapRain, &timeline);
            let last = timeline.frames().last();
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                trap_rain_water(&heights).to_string()
            );
        }

        #[test]
        fn proptest_fixed_window_matches_reference(
            values in prop::collection::vec(-10i32..=10, 0..12),
            k in 0usize..14,
        ) {
            let timeline = build_fixed_window_timeline(&values, k);
            assert_timeline_invariants(TwoPointerAlgorithm::FixedWindow, &timeline);
            let last = timeline.frames().last();
            let expected = max_fixed_window_sum(&values, k)
                .map_or_else(|| "—".to_string(), |sum| sum.to_string());
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                expected
            );
        }

        #[test]
        fn proptest_fast_slow_finds_middle(
            values in prop::collection::vec(-20i32..=20, 0..15)
        ) {
            let timeline = build_fast_slow_timeline(&values);
            assert_timeline_invariants(TwoPointerAlgorithm::FastSlow, &timeline);
            let last = timeline.frames().last();
            let expected = fast_slow_middle_index(values.len())
                .map_or_else(|| "—".to_string(), |idx| idx.to_string());
            prop_assert_eq!(
                last.map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                expected
            );
        }
    }
}
