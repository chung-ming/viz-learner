use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortAlgorithm {
    Bubble,
    Insertion,
    Selection,
    Merge,
    Quick,
}

impl SortAlgorithm {
    pub const ALL: &'static [Self] = &[
        Self::Bubble,
        Self::Insertion,
        Self::Selection,
        Self::Merge,
        Self::Quick,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bubble => "Bubble Sort",
            Self::Insertion => "Insertion Sort",
            Self::Selection => "Selection Sort",
            Self::Merge => "Merge Sort",
            Self::Quick => "Quick Sort",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Bubble => "Bubble",
            Self::Insertion => "Insertion",
            Self::Selection => "Selection",
            Self::Merge => "Merge",
            Self::Quick => "Quick",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Bubble => "bubble",
            Self::Insertion => "insertion",
            Self::Selection => "selection",
            Self::Merge => "merge",
            Self::Quick => "quick",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "bubble" => Some(Self::Bubble),
            "insertion" => Some(Self::Insertion),
            "selection" => Some(Self::Selection),
            "merge" => Some(Self::Merge),
            "quick" => Some(Self::Quick),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_average(self) -> &'static str {
        match self {
            Self::Bubble | Self::Insertion | Self::Selection => "O(n²)",
            Self::Merge | Self::Quick => "O(n log n)",
        }
    }

    #[must_use]
    pub const fn time_worst(self) -> &'static str {
        match self {
            Self::Bubble | Self::Insertion | Self::Selection | Self::Quick => "O(n²)",
            Self::Merge => "O(n log n)",
        }
    }

    #[must_use]
    pub const fn space(self) -> &'static str {
        match self {
            Self::Bubble | Self::Insertion | Self::Selection => "O(1)",
            Self::Merge => "O(n)",
            Self::Quick => "O(log n)",
        }
    }

    #[must_use]
    pub const fn stable(self) -> bool {
        matches!(self, Self::Bubble | Self::Insertion | Self::Merge)
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::Bubble => {
                "Repeatedly swaps adjacent out-of-order pairs so the largest remaining value bubbles to the right each pass."
            }
            Self::Insertion => {
                "Grows a sorted prefix on the left by sliding each new element leftward into its exact ordered slot."
            }
            Self::Selection => {
                "Scans the unsorted suffix to find the minimum value, then places it at the front with a single swap."
            }
            Self::Merge => {
                "Divides the array into halves until size 1, then merges sorted halves linearly for guaranteed O(n log n) time."
            }
            Self::Quick => {
                "Picks a pivot, partitions smaller items left and larger items right, then recursively sorts both sides in place."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::Bubble => &[
                "for pass in 0..n:",
                "  swapped = false",
                "  for i in 0..(n - 1 - pass):",
                "    if a[i] > a[i + 1]:",
                "      swap(a[i], a[i + 1]); swapped = true",
                "  mark a[n - 1 - pass] sorted; if !swapped: break",
            ],
            Self::Insertion => &[
                "mark a[0] as sorted prefix",
                "for i in 1..n:",
                "  j = i  // element to insert leftward",
                "  while j > 0 and a[j - 1] > a[j]:",
                "    swap(a[j - 1], a[j]); j -= 1",
                "  prefix a[0..=i] is now sorted",
            ],
            Self::Selection => &[
                "for i in 0..n:",
                "  min_idx = i",
                "  for j in (i + 1)..n:",
                "    if a[j] < a[min_idx]: min_idx = j",
                "  if min_idx != i: swap(a[i], a[min_idx])",
                "  mark a[i] sorted",
            ],
            Self::Merge => &[
                "fn merge_sort(a, lo, hi):",
                "  if hi - lo <= 1: return",
                "  mid = (lo + hi) / 2",
                "  merge_sort(lo..mid); merge_sort(mid..hi)",
                "  compare left[l] vs right[r]",
                "  write smaller value into a[k]",
            ],
            Self::Quick => &[
                "fn quick_sort(a, lo, hi):",
                "  choose pivot = a[hi]",
                "  for j in lo..hi:",
                "    if a[j] <= pivot: swap(a[i], a[j]); i += 1",
                "  swap(a[i], a[hi])  // place pivot in final slot",
                "  recurse on left and right partitions",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatasetPreset {
    Random,
    NearlySorted,
    Reversed,
    FewUnique,
}

impl DatasetPreset {
    pub const ALL: &'static [Self] = &[
        Self::Random,
        Self::NearlySorted,
        Self::Reversed,
        Self::FewUnique,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Random => "Random",
            Self::NearlySorted => "Nearly Sorted",
            Self::Reversed => "Reversed",
            Self::FewUnique => "Few Unique",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::NearlySorted => "nearly-sorted",
            Self::Reversed => "reversed",
            Self::FewUnique => "few-unique",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "random" => Some(Self::Random),
            "nearly-sorted" => Some(Self::NearlySorted),
            "reversed" => Some(Self::Reversed),
            "few-unique" => Some(Self::FewUnique),
            _ => None,
        }
    }

    #[must_use]
    pub fn generate(self, len: usize, seed: u64) -> Vec<u16> {
        if len == 0 {
            return Vec::new();
        }
        let mut rng = XorShift64::new(seed);
        match self {
            Self::Random => (0..len)
                .map(|_| 12 + (rng.next_u64() % 84) as u16)
                .collect(),
            Self::NearlySorted => {
                let mut vals: Vec<u16> = (0..len)
                    .map(|idx| {
                        let step = 80 / len.max(1);
                        14 + (idx * step) as u16
                    })
                    .collect();
                let swaps = (len / 4).max(1);
                for _ in 0..swaps {
                    if len >= 2 {
                        let i = (rng.next_u64() as usize) % (len - 1);
                        vals.swap(i, i + 1);
                    }
                }
                vals
            }
            Self::Reversed => (0..len)
                .map(|idx| {
                    let step = 80 / len.max(1);
                    14 + ((len - 1 - idx) * step) as u16
                })
                .collect(),
            Self::FewUnique => {
                const LEVELS: [u16; 4] = [22, 44, 68, 90];
                (0..len)
                    .map(|_| LEVELS[(rng.next_u64() as usize) % LEVELS.len()])
                    .collect()
            }
        }
    }
}

/// Parses a user-supplied list of integers separated by commas or whitespace.
///
/// Enforces 2 to 18 values in the inclusive range `1..=999`.
pub fn parse_custom_values(input: &str) -> Result<Vec<u16>, &'static str> {
    let mut values = Vec::new();
    for raw in input.split(|c: char| c == ',' || c.is_whitespace()) {
        if raw.is_empty() {
            continue;
        }
        let parsed = raw
            .parse::<u16>()
            .map_err(|_| "Enter whole numbers separated by commas or spaces (1–999).")?;
        if !(1..=999).contains(&parsed) {
            return Err("Values must be between 1 and 999.");
        }
        values.push(parsed);
        if values.len() > 18 {
            return Err("Enter at most 18 numbers.");
        }
    }
    if values.len() < 2 {
        return Err("Enter at least 2 numbers.");
    }
    Ok(values)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarItem {
    pub id: usize,
    pub value: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwapMotion {
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortState {
    pub items: Vec<BarItem>,
    pub comparing: Vec<usize>,
    pub swapping: Vec<usize>,
    pub pivot: Option<usize>,
    pub sorted: Vec<usize>,
    pub active_range: Option<(usize, usize)>,
    pub swap_motion: Option<SwapMotion>,
    pub comparisons: usize,
    pub writes: usize,
}

impl SortState {
    fn from_values(values: &[u16]) -> Self {
        let items = values
            .iter()
            .enumerate()
            .map(|(id, &value)| BarItem { id, value })
            .collect();
        Self {
            items,
            comparing: Vec::new(),
            swapping: Vec::new(),
            pivot: None,
            sorted: Vec::new(),
            active_range: None,
            swap_motion: None,
            comparisons: 0,
            writes: 0,
        }
    }

    fn clear_step_highlights(&mut self) {
        self.comparing.clear();
        self.swapping.clear();
        self.swap_motion = None;
    }

    fn value_at(&self, index: usize) -> u16 {
        self.items.get(index).map_or(0, |bar| bar.value)
    }

    fn mark_all_sorted(&mut self) {
        self.clear_step_highlights();
        self.pivot = None;
        self.active_range = None;
        self.sorted = (0..self.items.len()).collect();
    }
}

/// Builds a complete deterministic animation timeline for the selected sorting algorithm.
#[must_use]
pub fn build_sort_timeline(
    algorithm: SortAlgorithm,
    initial_values: &[u16],
) -> Timeline<SortState> {
    let mut timeline = Timeline::new();
    let mut state = SortState::from_values(initial_values);

    let intro = if initial_values.is_empty() {
        format!("{}: empty array.", algorithm.name())
    } else {
        format!("{}: {} elements.", algorithm.name(), initial_values.len())
    };
    timeline.push(state.clone(), "Initial", intro, Some(0));

    if initial_values.len() <= 1 {
        state.mark_all_sorted();
        timeline.push(
            state,
            "Done",
            "Arrays of 0 or 1 element are already sorted!",
            Some(0),
        );
        return timeline;
    }

    match algorithm {
        SortAlgorithm::Bubble => run_bubble(&mut state, &mut timeline),
        SortAlgorithm::Insertion => run_insertion(&mut state, &mut timeline),
        SortAlgorithm::Selection => run_selection(&mut state, &mut timeline),
        SortAlgorithm::Merge => run_merge(&mut state, &mut timeline),
        SortAlgorithm::Quick => run_quick(&mut state, &mut timeline),
    }

    state.mark_all_sorted();
    timeline.push(
        state.clone(),
        "Done",
        format!(
            "{} finished in {} comparisons and {} swaps/writes.",
            algorithm.name(),
            state.comparisons,
            state.writes
        ),
        None,
    );

    timeline
}

fn run_bubble(state: &mut SortState, timeline: &mut Timeline<SortState>) {
    let n = state.items.len();
    for pass in 0..n {
        let mut swapped = false;
        let limit = n.saturating_sub(1 + pass);
        for i in 0..limit {
            let next = i + 1;
            let left = state.value_at(i);
            let right = state.value_at(next);

            state.clear_step_highlights();
            state.comparing = vec![i, next];
            state.comparisons += 1;
            timeline.push(
                state.clone(),
                "Compare",
                format!("Compare a[{i}] ({left}) and a[{next}] ({right})."),
                Some(3),
            );

            if left > right {
                state.items.swap(i, next);
                state.clear_step_highlights();
                state.swapping = vec![i, next];
                state.swap_motion = Some(SwapMotion { from: i, to: next });
                state.writes += 1;
                swapped = true;
                timeline.push(
                    state.clone(),
                    "Swap",
                    format!("{left} > {right}, so swap indices {i} and {next}."),
                    Some(4),
                );
            }
        }

        let settled = n.saturating_sub(1 + pass);
        if !state.sorted.contains(&settled) {
            state.sorted.push(settled);
        }
        state.clear_step_highlights();

        if !swapped {
            state.sorted = (0..n).collect();
            timeline.push(
                state.clone(),
                "Sorted",
                "Zero swaps in this entire pass — the array is already sorted, so Bubble Sort stops early!",
                Some(5),
            );
            break;
        }

        timeline.push(
            state.clone(),
            "Sorted",
            format!(
                "Pass {} complete: {} is locked in its final slot at index {settled}.",
                pass + 1,
                state.value_at(settled)
            ),
            Some(5),
        );
    }
}

fn run_insertion(state: &mut SortState, timeline: &mut Timeline<SortState>) {
    let n = state.items.len();
    state.sorted.push(0);
    timeline.push(
        state.clone(),
        "Prefix",
        format!(
            "Single element a[0] ({}) forms our initial sorted prefix.",
            state.value_at(0)
        ),
        Some(0),
    );

    for i in 1..n {
        let mut j = i;
        state.clear_step_highlights();
        state.pivot = Some(j);
        timeline.push(
            state.clone(),
            "Pick",
            format!(
                "Pick a[{i}] ({}) and slide it left into the sorted prefix.",
                state.value_at(i)
            ),
            Some(2),
        );

        while j > 0 {
            let prev = j - 1;
            let left = state.value_at(prev);
            let curr = state.value_at(j);

            state.clear_step_highlights();
            state.comparing = vec![prev, j];
            state.pivot = Some(j);
            state.comparisons += 1;
            timeline.push(
                state.clone(),
                "Compare",
                format!("Compare sorted neighbor a[{prev}] ({left}) with key a[{j}] ({curr})."),
                Some(3),
            );

            if left > curr {
                state.items.swap(prev, j);
                state.clear_step_highlights();
                state.swapping = vec![prev, j];
                state.swap_motion = Some(SwapMotion { from: prev, to: j });
                state.pivot = Some(prev);
                state.writes += 1;
                timeline.push(
                    state.clone(),
                    "Shift",
                    format!("{left} > {curr}, so slide {curr} one slot left to index {prev}."),
                    Some(4),
                );
                j = prev;
            } else {
                break;
            }
        }

        state.clear_step_highlights();
        state.pivot = None;
        state.sorted = (0..=i).collect();
        timeline.push(
            state.clone(),
            "Prefix",
            format!("Prefix a[0..={i}] is now in sorted order."),
            Some(5),
        );
    }
}

fn run_selection(state: &mut SortState, timeline: &mut Timeline<SortState>) {
    let n = state.items.len();
    for i in 0..n {
        let mut min_idx = i;
        state.clear_step_highlights();
        state.pivot = Some(min_idx);
        timeline.push(
            state.clone(),
            "Select",
            format!(
                "Start scanning at index {i}: current minimum candidate is {}.",
                state.value_at(min_idx)
            ),
            Some(1),
        );

        for j in (i + 1)..n {
            let cand = state.value_at(j);
            let current_min = state.value_at(min_idx);

            state.clear_step_highlights();
            state.comparing = vec![min_idx, j];
            state.pivot = Some(min_idx);
            state.comparisons += 1;
            timeline.push(
                state.clone(),
                "Compare",
                format!(
                    "Check a[{j}] ({cand}) against current minimum a[{min_idx}] ({current_min})."
                ),
                Some(3),
            );

            if cand < current_min {
                min_idx = j;
                state.pivot = Some(min_idx);
                timeline.push(
                    state.clone(),
                    "New Min",
                    format!("Found a smaller value: {cand} at index {min_idx}."),
                    Some(3),
                );
            }
        }

        if min_idx != i {
            let min_val = state.value_at(min_idx);
            let old_val = state.value_at(i);
            state.items.swap(i, min_idx);
            state.clear_step_highlights();
            state.swapping = vec![i, min_idx];
            state.swap_motion = Some(SwapMotion {
                from: i,
                to: min_idx,
            });
            state.pivot = None;
            state.writes += 1;
            timeline.push(
                state.clone(),
                "Swap",
                format!("Swap minimum {min_val} into slot {i} (moving {old_val} to {min_idx})."),
                Some(4),
            );
        }

        state.clear_step_highlights();
        state.pivot = None;
        state.sorted.push(i);
        timeline.push(
            state.clone(),
            "Sorted",
            format!(
                "Index {i} ({}) is now locked in its final sorted position.",
                state.value_at(i)
            ),
            Some(5),
        );
    }
}

fn run_merge(state: &mut SortState, timeline: &mut Timeline<SortState>) {
    let n = state.items.len();
    merge_sort_rec(state, timeline, 0, n);
}

fn merge_sort_rec(state: &mut SortState, timeline: &mut Timeline<SortState>, lo: usize, hi: usize) {
    if hi.saturating_sub(lo) <= 1 {
        return;
    }

    let mid = lo + (hi - lo) / 2;
    state.clear_step_highlights();
    state.active_range = Some((lo, hi - 1));
    state.pivot = Some(mid);
    timeline.push(
        state.clone(),
        "Divide",
        format!(
            "Split range [{lo}..={}] into left [{lo}..={}] and right [{mid}..={}].",
            hi - 1,
            mid - 1,
            hi - 1
        ),
        Some(2),
    );

    merge_sort_rec(state, timeline, lo, mid);
    merge_sort_rec(state, timeline, mid, hi);

    let left_half: Vec<BarItem> = state.items[lo..mid].to_vec();
    let right_half: Vec<BarItem> = state.items[mid..hi].to_vec();
    let mut merged: Vec<BarItem> = Vec::with_capacity(hi - lo);
    let mut l = 0;
    let mut r = 0;

    while l < left_half.len() && r < right_half.len() {
        let left_item = left_half[l];
        let right_item = right_half[r];

        state.clear_step_highlights();
        state.active_range = Some((lo, hi - 1));
        state.pivot = Some(mid);
        state.comparing = vec![lo + l, mid + r];
        state.comparisons += 1;
        timeline.push(
            state.clone(),
            "Compare",
            format!(
                "Merge [{lo}..={}]: compare left {} vs right {}.",
                hi - 1,
                left_item.value,
                right_item.value
            ),
            Some(4),
        );

        if left_item.value <= right_item.value {
            merged.push(left_item);
            l += 1;
        } else {
            merged.push(right_item);
            r += 1;
        }
    }

    while l < left_half.len() {
        merged.push(left_half[l]);
        l += 1;
    }
    while r < right_half.len() {
        merged.push(right_half[r]);
        r += 1;
    }

    for (offset, item) in merged.into_iter().enumerate() {
        let k = lo + offset;
        if let Some(slot) = state.items.get_mut(k) {
            *slot = item;
        }
        state.clear_step_highlights();
        state.active_range = Some((lo, hi - 1));
        state.swapping = vec![k];
        state.writes += 1;
        timeline.push(
            state.clone(),
            "Merge",
            format!("Write merged value {} into index {k}.", item.value),
            Some(5),
        );
    }
}

fn run_quick(state: &mut SortState, timeline: &mut Timeline<SortState>) {
    let n = state.items.len();
    if n > 0 {
        quick_sort_rec(state, timeline, 0, n - 1);
    }
}

fn quick_sort_rec(state: &mut SortState, timeline: &mut Timeline<SortState>, lo: usize, hi: usize) {
    if lo > hi {
        return;
    }
    if lo == hi {
        if !state.sorted.contains(&lo) {
            state.sorted.push(lo);
        }
        return;
    }

    let pivot_val = state.value_at(hi);
    state.clear_step_highlights();
    state.active_range = Some((lo, hi));
    state.pivot = Some(hi);
    timeline.push(
        state.clone(),
        "Pivot",
        format!("Partition [{lo}..={hi}] using pivot a[{hi}] ({pivot_val})."),
        Some(1),
    );

    let mut store = lo;
    for j in lo..hi {
        let val = state.value_at(j);
        state.clear_step_highlights();
        state.active_range = Some((lo, hi));
        state.pivot = Some(hi);
        state.comparing = vec![j, hi];
        state.comparisons += 1;
        timeline.push(
            state.clone(),
            "Compare",
            format!("Compare a[{j}] ({val}) against pivot ({pivot_val})."),
            Some(3),
        );

        if val <= pivot_val {
            if store != j {
                let displaced = state.value_at(store);
                state.items.swap(store, j);
                state.clear_step_highlights();
                state.active_range = Some((lo, hi));
                state.pivot = Some(hi);
                state.swapping = vec![store, j];
                state.swap_motion = Some(SwapMotion { from: store, to: j });
                state.writes += 1;
                timeline.push(
                    state.clone(),
                    "Swap",
                    format!(
                        "{val} <= {pivot_val}, so swap a[{j}] ({val}) left with a[{store}] ({displaced})."
                    ),
                    Some(3),
                );
            }
            store += 1;
        }
    }

    if store != hi {
        state.items.swap(store, hi);
        state.clear_step_highlights();
        state.active_range = Some((lo, hi));
        state.swapping = vec![store, hi];
        state.swap_motion = Some(SwapMotion {
            from: store,
            to: hi,
        });
        state.pivot = Some(store);
        state.writes += 1;
        timeline.push(
            state.clone(),
            "Pivot",
            format!("Move pivot ({pivot_val}) into its final partition index {store}."),
            Some(4),
        );
    }

    state.clear_step_highlights();
    state.pivot = None;
    if !state.sorted.contains(&store) {
        state.sorted.push(store);
    }
    timeline.push(
        state.clone(),
        "Sorted",
        format!("Pivot {pivot_val} is now locked at index {store}; recurse on sub-partitions."),
        Some(5),
    );

    if store > lo {
        quick_sort_rec(state, timeline, lo, store - 1);
    }
    if store < hi {
        quick_sort_rec(state, timeline, store + 1, hi);
    }
}

/// Deterministic, dependency-free PRNG for repeatable presets & tests.
#[derive(Clone, Debug)]
struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    const fn new(seed: u64) -> Self {
        let safe_seed = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Self { state: safe_seed }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn assert_timeline_invariants(algorithm: SortAlgorithm, input: &[u16]) {
        let timeline = build_sort_timeline(algorithm, input);
        assert!(
            !timeline.is_empty(),
            "{:?} produced an empty timeline",
            algorithm
        );
        assert!(
            timeline.len() <= 2_500,
            "{:?} exceeded frame budget ({} > 2500) for n={}",
            algorithm,
            timeline.len(),
            input.len()
        );

        let n = input.len();
        let code_len = algorithm.pseudocode().len();
        let mut expected_sorted = input.to_vec();
        expected_sorted.sort_unstable();

        let mut prev_comparisons = 0;
        let mut prev_writes = 0;
        let swap_only = !matches!(algorithm, SortAlgorithm::Merge);

        for (step_idx, frame) in timeline.frames().iter().enumerate() {
            assert_eq!(
                frame.state.items.len(),
                n,
                "{:?} step {step_idx} changed array length",
                algorithm
            );
            assert!(
                !frame.narration.trim().is_empty(),
                "{:?} step {step_idx} has empty narration",
                algorithm
            );
            if let Some(line) = frame.pseudocode_line {
                assert!(
                    line < code_len,
                    "{:?} step {step_idx} has out-of-bounds pseudocode line {line} >= {code_len}",
                    algorithm
                );
            }
            for &idx in frame
                .state
                .comparing
                .iter()
                .chain(frame.state.swapping.iter())
                .chain(frame.state.sorted.iter())
            {
                assert!(
                    idx < n,
                    "{:?} step {step_idx} has out-of-bounds index {idx} >= {n}",
                    algorithm
                );
            }
            if let Some(p) = frame.state.pivot {
                assert!(p < n, "{:?} step {step_idx} pivot {p} >= {n}", algorithm);
            }
            if let Some((lo, hi)) = frame.state.active_range {
                assert!(
                    lo <= hi && hi < n,
                    "{:?} invalid range ({lo}, {hi})",
                    algorithm
                );
            }
            if let Some(m) = frame.state.swap_motion {
                assert!(
                    m.from < n && m.to < n,
                    "{:?} invalid swap_motion {:?}",
                    algorithm,
                    m
                );
            }

            assert!(
                frame.state.comparisons >= prev_comparisons,
                "{:?} comparisons decreased at step {step_idx}",
                algorithm
            );
            assert!(
                frame.state.writes >= prev_writes,
                "{:?} writes decreased at step {step_idx}",
                algorithm
            );
            prev_comparisons = frame.state.comparisons;
            prev_writes = frame.state.writes;

            if swap_only {
                let mut current_vals: Vec<u16> =
                    frame.state.items.iter().map(|b| b.value).collect();
                current_vals.sort_unstable();
                assert_eq!(
                    current_vals, expected_sorted,
                    "{:?} lost permutation invariant at step {step_idx}",
                    algorithm
                );
            }
        }

        if let Some(last) = timeline.frames().last() {
            let final_vals: Vec<u16> = last.state.items.iter().map(|b| b.value).collect();
            assert_eq!(
                final_vals, expected_sorted,
                "{:?} final output is not sorted permutation of input",
                algorithm
            );
        }
    }

    #[test]
    fn parse_custom_values_validates_bounds_and_tokens() {
        assert_eq!(
            parse_custom_values("9, 1, 5, 5, 2"),
            Ok(vec![9, 1, 5, 5, 2])
        );
        assert_eq!(parse_custom_values("10  20\t30"), Ok(vec![10, 20, 30]));
        assert_eq!(parse_custom_values(" 7, , 3 , "), Ok(vec![7, 3]));
        assert!(parse_custom_values("").is_err());
        assert!(parse_custom_values("42").is_err());
        assert!(parse_custom_values("0, 5").is_err());
        assert!(parse_custom_values("1, 1000").is_err());
        assert!(parse_custom_values("1, abc, 3").is_err());
        assert!(parse_custom_values("1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19").is_err());
    }

    #[test]
    fn algorithm_and_preset_slugs_round_trip() {
        for &algo in SortAlgorithm::ALL {
            assert_eq!(SortAlgorithm::from_slug(algo.slug()), Some(algo));
        }
        assert_eq!(SortAlgorithm::from_slug("unknown"), None);
        for &preset in DatasetPreset::ALL {
            assert_eq!(DatasetPreset::from_slug(preset.slug()), Some(preset));
        }
        assert_eq!(DatasetPreset::from_slug("unknown"), None);
    }

    #[test]
    fn all_algorithms_pass_presets_and_edge_cases() {
        let edge_cases: Vec<Vec<u16>> = vec![
            vec![],
            vec![42],
            vec![5, 5, 5, 5],
            vec![1, 2, 3, 4, 5],
            vec![9, 7, 5, 3, 1],
        ];
        for &algo in SortAlgorithm::ALL {
            for case in &edge_cases {
                assert_timeline_invariants(algo, case);
            }
            for &preset in DatasetPreset::ALL {
                let data = preset.generate(12, 1337);
                assert_timeline_invariants(algo, &data);
            }
        }
    }

    fn parse_narrated_compare(narration: &str) -> Option<(u16, u16)> {
        let (_, rest) = narration.split_once("compare left ")?;
        let (left, right) = rest.split_once(" vs right ")?;
        let left = left.parse::<u16>().ok()?;
        let right = right.trim_end_matches('.').parse::<u16>().ok()?;
        Some((left, right))
    }

    #[test]
    fn bubble_early_exit_marks_all_indices_sorted() {
        let timeline = build_sort_timeline(SortAlgorithm::Bubble, &[1, 2, 3, 4, 5]);
        let early_exit = timeline
            .frames()
            .iter()
            .find(|frame| frame.phase == "Sorted" && frame.narration.contains("Zero swaps"));
        assert!(early_exit.is_some());
        if let Some(frame) = early_exit {
            assert_eq!(frame.state.sorted, (0..5).collect::<Vec<_>>());
        }
    }

    #[test]
    fn merge_compare_highlights_match_narrated_values() {
        let timeline = build_sort_timeline(SortAlgorithm::Merge, &[9, 1, 7, 3, 5, 2]);
        let mut compare_frames = 0usize;
        let mut verified_frames = 0usize;

        for frame in timeline.frames() {
            if frame.phase != "Compare" {
                continue;
            }
            compare_frames += 1;
            let Some((left_value, right_value)) = parse_narrated_compare(&frame.narration) else {
                continue;
            };
            let (Some(&left_idx), Some(&right_idx)) =
                (frame.state.comparing.first(), frame.state.comparing.get(1))
            else {
                continue;
            };
            assert_eq!(
                frame.state.items.get(left_idx).map(|bar| bar.value),
                Some(left_value),
                "left highlight mismatch in {:?}",
                frame.narration
            );
            assert_eq!(
                frame.state.items.get(right_idx).map(|bar| bar.value),
                Some(right_value),
                "right highlight mismatch in {:?}",
                frame.narration
            );
            verified_frames += 1;
        }

        assert!(compare_frames > 0);
        assert_eq!(verified_frames, compare_frames);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn proptest_all_algorithms_preserve_invariants(
            values in prop::collection::vec(1u16..100u16, 0..24)
        ) {
            for &algo in SortAlgorithm::ALL {
                assert_timeline_invariants(algo, &values);
            }
        }

        #[test]
        fn proptest_parse_custom_values_never_panics_and_respects_bounds(raw in ".*") {
            if let Ok(values) = parse_custom_values(&raw) {
                prop_assert!((2..=18).contains(&values.len()));
                prop_assert!(values.iter().all(|v| (1..=999).contains(v)));
            }
        }
    }

    #[test]
    fn sorting_timeline_max_size_completes_quickly() {
        let start = std::time::Instant::now();
        let data = DatasetPreset::Reversed.generate(18, 42);
        for &algo in SortAlgorithm::ALL {
            let tl = build_sort_timeline(algo, &data);
            assert!(!tl.is_empty());
        }
        assert!(
            start.elapsed() < std::time::Duration::from_millis(500),
            "sorting timelines for n=18 took too long: {:?}",
            start.elapsed()
        );
    }
}
