use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpAlgorithm {
    CoinChangeBottomUp,
    CoinChangeTopDown,
    LongestIncreasingSubsequence,
    LongestCommonSubsequence,
    EditDistance,
    PartitionEqualSubsetSum,
    Knapsack01,
}

impl DpAlgorithm {
    pub const ALL: &'static [Self] = &[
        Self::CoinChangeBottomUp,
        Self::CoinChangeTopDown,
        Self::LongestIncreasingSubsequence,
        Self::LongestCommonSubsequence,
        Self::EditDistance,
        Self::PartitionEqualSubsetSum,
        Self::Knapsack01,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => "Coin Change (Bottom-Up Tabulation)",
            Self::CoinChangeTopDown => "Coin Change (Top-Down Memoization)",
            Self::LongestIncreasingSubsequence => "Longest Increasing Subsequence",
            Self::LongestCommonSubsequence => "Longest Common Subsequence",
            Self::EditDistance => "Edit Distance",
            Self::PartitionEqualSubsetSum => "Partition Equal Subset Sum",
            Self::Knapsack01 => "0/1 Knapsack",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => "Coin Change ↑",
            Self::CoinChangeTopDown => "Coin Change ↓",
            Self::LongestIncreasingSubsequence => "LIS",
            Self::LongestCommonSubsequence => "LCS",
            Self::EditDistance => "Edit Distance",
            Self::PartitionEqualSubsetSum => "Partition",
            Self::Knapsack01 => "Knapsack",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => "coin-change-bottom-up",
            Self::CoinChangeTopDown => "coin-change-top-down",
            Self::LongestIncreasingSubsequence => "lis",
            Self::LongestCommonSubsequence => "lcs",
            Self::EditDistance => "edit-distance",
            Self::PartitionEqualSubsetSum => "partition",
            Self::Knapsack01 => "knapsack",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "coin-change-bottom-up" => Some(Self::CoinChangeBottomUp),
            "coin-change-top-down" => Some(Self::CoinChangeTopDown),
            "lis" => Some(Self::LongestIncreasingSubsequence),
            "lcs" => Some(Self::LongestCommonSubsequence),
            "edit-distance" => Some(Self::EditDistance),
            "partition" => Some(Self::PartitionEqualSubsetSum),
            "knapsack" => Some(Self::Knapsack01),
            _ => None,
        }
    }

    #[must_use]
    pub const fn pattern(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => "1D Tabulation · Small → Large",
            Self::CoinChangeTopDown => "Recursion + Memo Table",
            Self::LongestIncreasingSubsequence => "1D DP · Best Previous Index",
            Self::LongestCommonSubsequence => "2D Grid DP · Prefix Pairs",
            Self::EditDistance => "2D Grid DP · Insert/Delete/Replace",
            Self::PartitionEqualSubsetSum => "Subset Reachability · Boolean Table",
            Self::Knapsack01 => "2D DP · Take vs Skip",
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp | Self::CoinChangeTopDown => "O(amount × coins)",
            Self::LongestIncreasingSubsequence => "O(n²)",
            Self::LongestCommonSubsequence | Self::EditDistance => "O(m × n)",
            Self::PartitionEqualSubsetSum => "O(n × target)",
            Self::Knapsack01 => "O(n × capacity)",
        }
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => "O(amount)",
            Self::CoinChangeTopDown => "O(amount) memo + recursion",
            Self::LongestIncreasingSubsequence => "O(n)",
            Self::LongestCommonSubsequence | Self::EditDistance => "O(m × n) shown",
            Self::PartitionEqualSubsetSum | Self::Knapsack01 => "O(n × capacity) shown",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::CoinChangeBottomUp => {
                "Amount 0 needs zero coins. For every larger amount, try each coin as the last coin and reuse the already optimal answer for the remainder."
            }
            Self::CoinChangeTopDown => {
                "Ask for the largest amount first and recurse into smaller remainders. The memo table turns repeated subproblems into instant lookups, so each amount is solved once."
            }
            Self::LongestIncreasingSubsequence => {
                "dp[i] is the best increasing run ending exactly at i. Extend any earlier smaller value; remember the winning predecessor to reconstruct one optimal run."
            }
            Self::LongestCommonSubsequence => {
                "dp[i][j] covers the first i and j characters. Equal characters extend the diagonal; otherwise keep the better of dropping a character from either string."
            }
            Self::EditDistance => {
                "Each cell chooses the cheapest last operation: replace or match from the diagonal, delete from above, or insert from the left. The bottom-right cell is the minimum total cost."
            }
            Self::PartitionEqualSubsetSum => {
                "A subset reaches sum c by skipping the current item or taking it from c − weight in the previous row. Reaching half the total proves an equal partition exists."
            }
            Self::Knapsack01 => {
                "For each item and capacity, compare skipping it with taking it once from the previous row. The previous-row dependency is what guarantees every item is used at most once."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::CoinChangeBottomUp => &[
                "dp[0] = 0; dp[amount > 0] = ∞",
                "for amount in 1..=target:",
                "  for coin in coins where coin <= amount:",
                "    best = min(best, dp[amount - coin] + 1)",
                "  dp[amount] = best",
                "answer = dp[target]; backtrack chosen last coins",
            ],
            Self::CoinChangeTopDown => &[
                "solve(0) = 0",
                "solve(amount):",
                "  if memo[amount] exists: return it",
                "  best = min over coins of solve(amount - coin) + 1",
                "  memo[amount] = best; return best",
                "backtrack through memoized predecessors",
            ],
            Self::LongestIncreasingSubsequence => &[
                "for i in 0..n: dp[i] = 1; prev[i] = none",
                "for i in 1..n:",
                "  for j in 0..i where a[j] < a[i]:",
                "    if dp[j] + 1 > dp[i]: dp[i] = dp[j] + 1; prev[i] = j",
                "answer = max(dp); follow prev links backward",
            ],
            Self::LongestCommonSubsequence => &[
                "dp[0][*] = dp[*][0] = 0",
                "for i in 1..=m, j in 1..=n:",
                "  if a[i - 1] == b[j - 1]: dp[i][j] = dp[i - 1][j - 1] + 1",
                "  else dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])",
                "answer = dp[m][n]; backtrack equal-character diagonals",
            ],
            Self::EditDistance => &[
                "dp[i][0] = i; dp[0][j] = j",
                "for i in 1..=m, j in 1..=n:",
                "  cost = 0 if a[i - 1] == b[j - 1] else 1",
                "  dp[i][j] = min(diag + cost, up + 1, left + 1)",
                "answer = dp[m][n]; backtrack the winning operation",
            ],
            Self::PartitionEqualSubsetSum => &[
                "target = total / 2; dp[0][0] = true; first row/col seeded",
                "for each item with weight w:",
                "  for capacity c in 0..=target:",
                "    dp = dp[r - 1][c] OR (w <= c AND dp[r - 1][c - w])",
                "answer = dp[last][target]; backtrack taken items",
            ],
            Self::Knapsack01 => &[
                "dp[0][*] = dp[*][0] = 0",
                "for item r, capacity c:",
                "  skip = dp[r - 1][c]",
                "  take = value[r] + dp[r - 1][c - weight[r]] if it fits",
                "  dp[r][c] = max(skip, take)",
                "answer = dp[last][capacity]; backtrack taken items",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpCellTone {
    Empty,
    Current,
    Dependency,
    Path,
    Done,
}

impl DpCellTone {
    #[must_use]
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Empty => "dp-cell-empty",
            Self::Current => "dp-cell-current",
            Self::Dependency => "dp-cell-dependency",
            Self::Path => "dp-cell-path",
            Self::Done => "dp-cell-done",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DpCell {
    pub row: usize,
    pub col: usize,
    pub value: String,
    pub tone: DpCellTone,
    pub filled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DpMetricEntry {
    pub label: &'static str,
    pub value: String,
}

impl DpMetricEntry {
    #[must_use]
    pub fn new(label: &'static str, value: impl Into<String>) -> Self {
        Self {
            label,
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DpState {
    pub row_labels: Vec<String>,
    pub col_labels: Vec<String>,
    pub cells: Vec<DpCell>,
    pub active: Option<(usize, usize)>,
    pub dependencies: Vec<(usize, usize)>,
    pub path: Vec<(usize, usize)>,
    pub metrics: Vec<DpMetricEntry>,
    pub reads: usize,
    pub writes: usize,
    pub computed: usize,
    pub answer: String,
}

/// Checks table dimensions, labels, cell coordinates, and highlight bounds.
#[must_use]
pub fn dp_state_is_valid(state: &DpState) -> bool {
    let rows = state.row_labels.len();
    let cols = state.col_labels.len();
    if rows == 0 || cols == 0 || state.cells.len() != rows.saturating_mul(cols) {
        return false;
    }
    let in_bounds = |row: usize, col: usize| row < rows && col < cols;
    if state.active.is_some_and(|(r, c)| !in_bounds(r, c))
        || state.dependencies.iter().any(|&(r, c)| !in_bounds(r, c))
        || state.path.iter().any(|&(r, c)| !in_bounds(r, c))
    {
        return false;
    }
    for (idx, cell) in state.cells.iter().enumerate() {
        let expected_row = idx / cols;
        let expected_col = idx % cols;
        if cell.row != expected_row || cell.col != expected_col {
            return false;
        }
        if cell.filled && cell.value.trim().is_empty() {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn make_dp_state(
    row_labels: &[String],
    col_labels: &[String],
    values: &[Vec<Option<String>>],
    active: Option<(usize, usize)>,
    dependencies: &[(usize, usize)],
    path: &[(usize, usize)],
    metrics: Vec<DpMetricEntry>,
    reads: usize,
    writes: usize,
    answer: impl Into<String>,
) -> DpState {
    let mut cells = Vec::with_capacity(row_labels.len().saturating_mul(col_labels.len()));
    let mut computed = 0usize;
    for row in 0..row_labels.len() {
        for col in 0..col_labels.len() {
            let value = values
                .get(row)
                .and_then(|table_row| table_row.get(col))
                .cloned()
                .flatten();
            let filled = value.is_some();
            if filled {
                computed += 1;
            }
            let tone = if active == Some((row, col)) {
                DpCellTone::Current
            } else if dependencies.contains(&(row, col)) {
                DpCellTone::Dependency
            } else if path.contains(&(row, col)) {
                DpCellTone::Path
            } else if filled {
                DpCellTone::Done
            } else {
                DpCellTone::Empty
            };
            cells.push(DpCell {
                row,
                col,
                value: value.unwrap_or_else(|| "·".to_string()),
                tone,
                filled,
            });
        }
    }
    DpState {
        row_labels: row_labels.to_vec(),
        col_labels: col_labels.to_vec(),
        cells,
        active,
        dependencies: dependencies.to_vec(),
        path: path.to_vec(),
        metrics,
        reads,
        writes,
        computed,
        answer: answer.into(),
    }
}

fn empty_values(rows: usize, cols: usize) -> Vec<Vec<Option<String>>> {
    vec![vec![None; cols]; rows]
}

fn filled_values(rows: usize, cols: usize, value: &str) -> Vec<Vec<Option<String>>> {
    vec![vec![Some(value.to_string()); cols]; rows]
}

fn set_cell(values: &mut [Vec<Option<String>>], row: usize, col: usize, value: impl Into<String>) {
    if let Some(table_row) = values.get_mut(row)
        && let Some(slot) = table_row.get_mut(col)
    {
        *slot = Some(value.into());
    }
}

fn numeric_global_labels(count: usize) -> Vec<String> {
    (0..count).map(|value| value.to_string()).collect()
}

fn prefix_labels(chars: &[char]) -> Vec<String> {
    let mut labels = vec!["∅".to_string()];
    labels.extend(chars.iter().map(|ch| ch.to_string()));
    labels
}

fn normalized_coins(coins: &[u32]) -> Vec<u32> {
    let mut normalized: Vec<u32> = coins.iter().copied().filter(|coin| *coin > 0).collect();
    normalized.sort_unstable();
    normalized.dedup();
    normalized
}

const UNREACHABLE: i32 = -1;

/// Minimum number of coins needed for `amount`, or `None` when it cannot be formed.
#[must_use]
pub fn coin_change_min_coins(coins: &[u32], amount: usize) -> Option<usize> {
    let denominations = normalized_coins(coins);
    let mut dp: Vec<Option<usize>> = vec![None; amount.saturating_add(1)];
    if let Some(slot) = dp.first_mut() {
        *slot = Some(0);
    }
    for target in 1..=amount {
        let mut best: Option<usize> = None;
        for &coin in &denominations {
            let coin_usize = coin as usize;
            if coin_usize > target {
                continue;
            }
            if let Some(previous) = dp.get(target - coin_usize).copied().flatten() {
                let candidate = previous.saturating_add(1);
                best = Some(best.map_or(candidate, |current| current.min(candidate)));
            }
        }
        if let Some(slot) = dp.get_mut(target) {
            *slot = best;
        }
    }
    dp.get(amount).copied().flatten()
}

/// Length of the longest strictly increasing subsequence.
#[must_use]
pub fn longest_increasing_subsequence_len(values: &[i32]) -> usize {
    let mut dp = vec![1usize; values.len()];
    let mut best = 0usize;
    for i in 0..values.len() {
        let Some(&current) = values.get(i) else {
            continue;
        };
        for j in 0..i {
            if let (Some(&previous_value), Some(&previous_len)) = (values.get(j), dp.get(j))
                && previous_value < current
                && let Some(slot) = dp.get_mut(i)
            {
                *slot = (*slot).max(previous_len.saturating_add(1));
            }
        }
        best = best.max(dp.get(i).copied().unwrap_or(0));
    }
    best
}

/// Length of the longest common subsequence of two strings.
#[must_use]
pub fn longest_common_subsequence_len(first: &str, second: &str) -> usize {
    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();
    let mut table = vec![vec![0usize; second_chars.len() + 1]; first_chars.len() + 1];
    for i in 1..=first_chars.len() {
        for j in 1..=second_chars.len() {
            let equal = first_chars.get(i - 1) == second_chars.get(j - 1);
            let value = if equal {
                table
                    .get(i - 1)
                    .and_then(|row| row.get(j - 1))
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(1)
            } else {
                let up = table
                    .get(i - 1)
                    .and_then(|row| row.get(j))
                    .copied()
                    .unwrap_or(0);
                let left = table
                    .get(i)
                    .and_then(|row| row.get(j - 1))
                    .copied()
                    .unwrap_or(0);
                up.max(left)
            };
            if let Some(row) = table.get_mut(i)
                && let Some(slot) = row.get_mut(j)
            {
                *slot = value;
            }
        }
    }
    table
        .last()
        .and_then(|row| row.last())
        .copied()
        .unwrap_or(0)
}

/// Minimum insertions, deletions, or substitutions needed to transform one string into another.
#[must_use]
pub fn edit_distance(first: &str, second: &str) -> usize {
    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();
    let mut table = vec![vec![0usize; second_chars.len() + 1]; first_chars.len() + 1];
    for i in 0..=first_chars.len() {
        if let Some(row) = table.get_mut(i)
            && let Some(slot) = row.first_mut()
        {
            *slot = i;
        }
    }
    for j in 0..=second_chars.len() {
        if let Some(row) = table.first_mut()
            && let Some(slot) = row.get_mut(j)
        {
            *slot = j;
        }
    }
    for i in 1..=first_chars.len() {
        for j in 1..=second_chars.len() {
            let cost = usize::from(first_chars.get(i - 1) != second_chars.get(j - 1));
            let diagonal = table
                .get(i - 1)
                .and_then(|row| row.get(j - 1))
                .copied()
                .unwrap_or(0)
                .saturating_add(cost);
            let up = table
                .get(i - 1)
                .and_then(|row| row.get(j))
                .copied()
                .unwrap_or(0)
                .saturating_add(1);
            let left = table
                .get(i)
                .and_then(|row| row.get(j - 1))
                .copied()
                .unwrap_or(0)
                .saturating_add(1);
            let value = diagonal.min(up).min(left);
            if let Some(row) = table.get_mut(i)
                && let Some(slot) = row.get_mut(j)
            {
                *slot = value;
            }
        }
    }
    table
        .last()
        .and_then(|row| row.last())
        .copied()
        .unwrap_or(0)
}

/// Whether some subset sums to half of the total.
#[must_use]
pub fn partition_equal_subset_sum(values: &[u32]) -> bool {
    let total = values
        .iter()
        .copied()
        .fold(0usize, |sum, value| sum.saturating_add(value as usize));
    if total % 2 == 1 {
        return false;
    }
    let target = total / 2;
    let mut reachable = vec![false; target.saturating_add(1)];
    if let Some(slot) = reachable.first_mut() {
        *slot = true;
    }
    for &value in values {
        let weight = value as usize;
        if weight > target {
            continue;
        }
        for capacity in (weight..=target).rev() {
            if reachable.get(capacity - weight).copied().unwrap_or(false)
                && let Some(slot) = reachable.get_mut(capacity)
            {
                *slot = true;
            }
        }
    }
    reachable.get(target).copied().unwrap_or(false)
}

/// Maximum value obtainable with each item used at most once and total weight within capacity.
#[must_use]
pub fn knapsack_max_value(weights: &[u32], values: &[u32], capacity: usize) -> u32 {
    let items: Vec<(usize, u32)> = weights
        .iter()
        .zip(values.iter())
        .map(|(&weight, &value)| (weight as usize, value))
        .collect();
    let mut dp = vec![vec![0u32; capacity.saturating_add(1)]; items.len() + 1];
    for (row, &(weight, value)) in items.iter().enumerate() {
        let r = row + 1;
        for c in 0..=capacity {
            let skip = dp
                .get(r - 1)
                .and_then(|table_row| table_row.get(c))
                .copied()
                .unwrap_or(0);
            let take = if weight <= c {
                dp.get(r - 1)
                    .and_then(|table_row| table_row.get(c - weight))
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(value)
            } else {
                0
            };
            let decided = if weight <= c { skip.max(take) } else { skip };
            if let Some(table_row) = dp.get_mut(r)
                && let Some(slot) = table_row.get_mut(c)
            {
                *slot = decided;
            }
        }
    }
    dp.last().and_then(|row| row.last()).copied().unwrap_or(0)
}

fn coin_display(value: Option<i32>) -> String {
    match value {
        None => "·".to_string(),
        Some(UNREACHABLE) => "∞".to_string(),
        Some(amount) => amount.to_string(),
    }
}

fn coin_metrics(current_amount: usize, best: Option<i32>, target: usize) -> Vec<DpMetricEntry> {
    vec![
        DpMetricEntry::new("Amount", format!("{current_amount}/{target}")),
        DpMetricEntry::new(
            "Best",
            best.map_or_else(|| "∞".to_string(), |value| value.to_string()),
        ),
    ]
}

fn coin_path(dp: &[Option<i32>], denominations: &[u32], amount: usize) -> Vec<(usize, usize)> {
    let mut path = Vec::new();
    let mut remaining = amount;
    path.push((0, remaining));
    for _ in 0..=amount {
        let Some(&current) = dp.get(remaining).and_then(Option::as_ref) else {
            break;
        };
        if remaining == 0 || current == UNREACHABLE {
            break;
        }
        let mut advanced = false;
        for &coin in denominations {
            let coin_usize = coin as usize;
            if coin_usize > remaining {
                continue;
            }
            let previous = remaining - coin_usize;
            if dp
                .get(previous)
                .copied()
                .flatten()
                .is_some_and(|value| value != UNREACHABLE && current == value.saturating_add(1))
            {
                path.push((0, previous));
                remaining = previous;
                advanced = true;
                break;
            }
        }
        if !advanced {
            break;
        }
    }
    path
}

/// Builds the bottom-up tabulation timeline for Coin Change.
#[must_use]
pub fn build_coin_change_bottom_up_timeline(
    coins: &[u32],
    amount_target: usize,
) -> Timeline<DpState> {
    let denominations = normalized_coins(coins);
    let row_labels = vec!["dp".to_string()];
    let col_labels = numeric_global_labels(amount_target + 1);
    let mut timeline = Timeline::new();
    let mut dp: Vec<Option<i32>> = vec![None; amount_target + 1];
    if let Some(slot) = dp.first_mut() {
        *slot = Some(0);
    }
    let mut reads = 0usize;
    let mut writes = 1usize;
    let mut values = empty_values(1, amount_target + 1);
    set_cell(&mut values, 0, 0, "0");
    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((0, 0)),
        &[],
        &[],
        vec![
            DpMetricEntry::new("Coins", denominations.len().to_string()),
            DpMetricEntry::new("Target", amount_target.to_string()),
        ],
        reads,
        writes,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Coins {denominations:?}: seed dp[0] = 0, then fill amounts from 1 to {amount_target}."
        ),
        Some(0),
    );

    for amount in 1..=amount_target {
        let mut best: Option<i32> = None;
        for &coin in &denominations {
            let coin_usize = coin as usize;
            if coin_usize > amount {
                continue;
            }
            let previous_amount = amount - coin_usize;
            reads += 1;
            let previous = dp
                .get(previous_amount)
                .copied()
                .flatten()
                .unwrap_or(UNREACHABLE);
            let candidate = if previous == UNREACHABLE {
                None
            } else {
                Some(previous.saturating_add(1))
            };
            if candidate.is_some_and(|value| best.is_none_or(|current| value < current)) {
                best = candidate;
            }
            set_cell(&mut values, 0, amount, coin_display(best));
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &values,
                Some((0, amount)),
                &[(0, previous_amount)],
                &[],
                coin_metrics(amount, best, amount_target),
                reads,
                writes,
                best.map_or_else(|| "—".to_string(), |value| value.to_string()),
            );
            let narration = match candidate {
                Some(value) => format!(
                    "Try last coin {coin} for amount {amount}: dp[{previous_amount}] + 1 = {value}; current best is {}.",
                    best.unwrap_or(UNREACHABLE)
                ),
                None => format!(
                    "Try last coin {coin} for amount {amount}: remainder {previous_amount} is unreachable (∞)."
                ),
            };
            timeline.push(state, "Try coin", narration, Some(2));
        }
        let decided = best.unwrap_or(UNREACHABLE);
        if let Some(slot) = dp.get_mut(amount) {
            *slot = Some(decided);
        }
        writes += 1;
        set_cell(&mut values, 0, amount, coin_display(Some(decided)));
        let state = make_dp_state(
            &row_labels,
            &col_labels,
            &values,
            Some((0, amount)),
            &[],
            &[],
            coin_metrics(amount, Some(decided), amount_target),
            reads,
            writes,
            if decided == UNREACHABLE {
                "∞".to_string()
            } else {
                decided.to_string()
            },
        );
        timeline.push(
            state,
            "Fill",
            if decided == UNREACHABLE {
                format!("No coin can form amount {amount}; store ∞ in dp[{amount}].")
            } else {
                format!("Store dp[{amount}] = {decided}; every smaller amount is now solved.")
            },
            Some(4),
        );
    }

    let answer_value = dp
        .get(amount_target)
        .copied()
        .flatten()
        .unwrap_or(UNREACHABLE);
    let path = if answer_value == UNREACHABLE {
        Vec::new()
    } else {
        coin_path(&dp, &denominations, amount_target)
    };
    let answer = if answer_value == UNREACHABLE {
        "-1".to_string()
    } else {
        answer_value.to_string()
    };
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((0, amount_target)),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer.clone()),
            DpMetricEntry::new("Coins", denominations.len().to_string()),
        ],
        reads,
        writes,
        answer.clone(),
    );
    timeline.push(
        final_state,
        "Done",
        if answer_value == UNREACHABLE {
            format!("Amount {amount_target} cannot be formed with coins {denominations:?}; answer is -1.")
        } else {
            format!(
                "dp[{amount_target}] = {answer_value}; backtracking the highlighted cells reveals one optimal coin sequence."
            )
        },
        None,
    );
    timeline
}

struct CoinMemoRunner {
    timeline: Timeline<DpState>,
    row_labels: Vec<String>,
    col_labels: Vec<String>,
    values: Vec<Vec<Option<String>>>,
    memo: Vec<Option<i32>>,
    denominations: Vec<u32>,
    target: usize,
    reads: usize,
    writes: usize,
    depth: usize,
}

impl CoinMemoRunner {
    fn push_snapshot(
        &mut self,
        phase: &'static str,
        narration: String,
        pseudocode_line: Option<usize>,
        active: Option<usize>,
        dependency: Option<usize>,
        answer: &str,
    ) {
        let dependencies = dependency
            .map(|amount| (0, amount))
            .into_iter()
            .collect::<Vec<_>>();
        let current = active.unwrap_or(0);
        let best = self
            .memo
            .get(current)
            .copied()
            .flatten()
            .filter(|value| *value != UNREACHABLE);
        let state = make_dp_state(
            &self.row_labels,
            &self.col_labels,
            &self.values,
            active.map(|amount| (0, amount)),
            &dependencies,
            &[],
            coin_metrics(current, best, self.target),
            self.reads,
            self.writes,
            answer.to_string(),
        );
        self.timeline.push(state, phase, narration, pseudocode_line);
    }

    fn solve(&mut self, amount: usize) -> i32 {
        if let Some(cached) = self.memo.get(amount).copied().flatten() {
            self.reads += 1;
            let answer = coin_display(Some(cached));
            self.push_snapshot(
                "Memo hit",
                format!(
                    "Amount {amount} is already memoized as {}; reuse it without recursing.",
                    coin_display(Some(cached))
                ),
                Some(2),
                Some(amount),
                None,
                &answer,
            );
            return cached;
        }
        if amount == 0 {
            if let Some(slot) = self.memo.first_mut() {
                *slot = Some(0);
            }
            self.writes += 1;
            set_cell(&mut self.values, 0, 0, "0");
            self.push_snapshot(
                "Base",
                "Amount 0 needs zero coins; memoize dp[0] = 0.".to_string(),
                Some(0),
                Some(0),
                None,
                "0",
            );
            return 0;
        }
        if self.depth > self.target.saturating_add(2) {
            return UNREACHABLE;
        }
        self.depth += 1;
        let mut best: Option<i32> = None;
        for &coin in self.denominations.clone().iter() {
            let coin_usize = coin as usize;
            if coin_usize > amount {
                continue;
            }
            let remainder = amount - coin_usize;
            self.reads += 1;
            let subproblem = self.solve(remainder);
            let candidate = if subproblem == UNREACHABLE {
                None
            } else {
                Some(subproblem.saturating_add(1))
            };
            if candidate.is_some_and(|value| best.is_none_or(|current| value < current)) {
                best = candidate;
            }
            set_cell(&mut self.values, 0, amount, coin_display(best));
            let narration = match candidate {
                Some(value) => format!(
                    "For amount {amount}, last coin {coin} leaves remainder {remainder} costing {}; candidate total {value}.",
                    coin_display(Some(subproblem))
                ),
                None => format!(
                    "For amount {amount}, last coin {coin} leaves remainder {remainder}, which is unreachable."
                ),
            };
            self.push_snapshot(
                "Try coin",
                narration,
                Some(3),
                Some(amount),
                Some(remainder),
                &coin_display(best),
            );
        }
        self.depth = self.depth.saturating_sub(1);
        let decided = best.unwrap_or(UNREACHABLE);
        if let Some(slot) = self.memo.get_mut(amount) {
            *slot = Some(decided);
        }
        self.writes += 1;
        set_cell(&mut self.values, 0, amount, coin_display(Some(decided)));
        self.push_snapshot(
            "Memoize",
            format!(
                "Memoize amount {amount} as {}; larger calls will reuse this cell.",
                coin_display(Some(decided))
            ),
            Some(4),
            Some(amount),
            None,
            &coin_display(Some(decided)),
        );
        decided
    }
}

/// Builds the top-down memoized recursion timeline for Coin Change.
#[must_use]
pub fn build_coin_change_top_down_timeline(
    coins: &[u32],
    amount_target: usize,
) -> Timeline<DpState> {
    let denominations = normalized_coins(coins);
    let mut runner = CoinMemoRunner {
        timeline: Timeline::new(),
        row_labels: vec!["dp".to_string()],
        col_labels: numeric_global_labels(amount_target + 1),
        values: empty_values(1, amount_target + 1),
        memo: vec![None; amount_target + 1],
        denominations: denominations.clone(),
        target: amount_target,
        reads: 0,
        writes: 0,
        depth: 0,
    };
    let initial = make_dp_state(
        &runner.row_labels,
        &runner.col_labels,
        &runner.values,
        Some((0, amount_target)),
        &[],
        &[],
        vec![
            DpMetricEntry::new("Coins", denominations.len().to_string()),
            DpMetricEntry::new("Target", amount_target.to_string()),
        ],
        0,
        0,
        "asking…",
    );
    runner.timeline.push(
        initial,
        "Initial",
        format!(
            "Start from amount {amount_target} with coins {denominations:?}; recursion asks smaller questions first."
        ),
        Some(1),
    );

    let result = runner.solve(amount_target);
    let dp: Vec<Option<i32>> = runner
        .memo
        .iter()
        .map(|value| Some(value.unwrap_or(UNREACHABLE)))
        .collect();
    let path = if result == UNREACHABLE {
        Vec::new()
    } else {
        coin_path(&dp, &denominations, amount_target)
    };
    let answer = if result == UNREACHABLE {
        "-1".to_string()
    } else {
        result.to_string()
    };
    let final_state = make_dp_state(
        &runner.row_labels,
        &runner.col_labels,
        &runner.values,
        Some((0, amount_target)),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer.clone()),
            DpMetricEntry::new(
                "Memoized",
                runner
                    .memo
                    .iter()
                    .filter(|entry| entry.is_some())
                    .count()
                    .to_string(),
            ),
        ],
        runner.reads,
        runner.writes,
        answer.clone(),
    );
    runner.timeline.push(
        final_state,
        "Done",
        if result == UNREACHABLE {
            format!("Recursion exhausted every first coin; amount {amount_target} cannot be formed.")
        } else {
            format!(
                "The memoized answer for amount {amount_target} is {result}; highlighted cells backtrack one optimal sequence."
            )
        },
        None,
    );
    runner.timeline
}

/// Builds the 1D DP timeline for Longest Increasing Subsequence.
#[must_use]
pub fn build_lis_timeline(values: &[i32]) -> Timeline<DpState> {
    let row_labels = vec!["dp".to_string()];
    let col_labels: Vec<String> = values.iter().map(i32::to_string).collect();
    if col_labels.is_empty() {
        let empty_row = vec!["∅".to_string()];
        let empty_col = vec!["—".to_string()];
        let vals = empty_values(1, 1);
        let mut timeline = Timeline::new();
        let state = make_dp_state(
            &empty_row,
            &empty_col,
            &vals,
            None,
            &[],
            &[],
            vec![DpMetricEntry::new("Answer", "0")],
            0,
            0,
            "0",
        );
        timeline.push(
            state.clone(),
            "Initial",
            "Empty sequence: the longest increasing subsequence has length 0.",
            Some(0),
        );
        timeline.push(
            state,
            "Done",
            "Empty sequence: answer is 0.".to_string(),
            None,
        );
        return timeline;
    }

    let mut timeline = Timeline::new();
    let mut dp: Vec<Option<usize>> = vec![None; values.len()];
    let mut predecessor: Vec<Option<usize>> = vec![None; values.len()];
    let mut table = empty_values(1, values.len());
    let mut reads = 0usize;
    let mut writes = 0usize;

    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &table,
        Some((0, 0)),
        &[],
        &[],
        vec![
            DpMetricEntry::new("Best", "0"),
            DpMetricEntry::new("Index", "0"),
        ],
        reads,
        writes,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!("For {values:?}, dp[i] will become the longest increasing run ending at index i."),
        Some(0),
    );

    for i in 0..values.len() {
        let current_value = values.get(i).copied().unwrap_or_default();
        let mut best_len = 1usize;
        let mut best_prev: Option<usize> = None;
        for j in 0..i {
            reads += 1;
            let previous_value = values.get(j).copied().unwrap_or_default();
            let previous_len = dp.get(j).copied().flatten().unwrap_or(0);
            let extends =
                previous_value < current_value && previous_len.saturating_add(1) > best_len;
            if extends {
                best_len = previous_len.saturating_add(1);
                best_prev = Some(j);
            }
            set_cell(&mut table, 0, i, best_len.to_string());
            let dependencies = vec![(0, j)];
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &table,
                Some((0, i)),
                &dependencies,
                &[],
                vec![
                    DpMetricEntry::new("Best for i", best_len.to_string()),
                    DpMetricEntry::new("Candidate j", j.to_string()),
                ],
                reads,
                writes,
                best_len.to_string(),
            );
            timeline.push(
                state,
                "Compare",
                if previous_value < current_value {
                    format!(
                        "a[{j}] = {previous_value} < a[{i}] = {current_value}; run ending at {j} has length {previous_len}, so candidate length is {}.",
                        previous_len.saturating_add(1)
                    )
                } else {
                    format!(
                        "a[{j}] = {previous_value} is not smaller than a[{i}] = {current_value}; it cannot precede i."
                    )
                },
                Some(2),
            );
        }
        if let Some(slot) = dp.get_mut(i) {
            *slot = Some(best_len);
        }
        if let Some(slot) = predecessor.get_mut(i) {
            *slot = best_prev;
        }
        writes += 1;
        set_cell(&mut table, 0, i, best_len.to_string());
        let dependencies = best_prev.map(|j| (0, j)).into_iter().collect::<Vec<_>>();
        let state = make_dp_state(
            &row_labels,
            &col_labels,
            &table,
            Some((0, i)),
            &dependencies,
            &[],
            vec![
                DpMetricEntry::new("Best for i", best_len.to_string()),
                DpMetricEntry::new(
                    "Predecessor",
                    best_prev.map_or_else(|| "none".to_string(), |j| j.to_string()),
                ),
            ],
            reads,
            writes,
            best_len.to_string(),
        );
        timeline.push(
            state,
            "Fill",
            match best_prev {
                Some(j) => format!(
                    "Store dp[{i}] = {best_len}; extend the best run ending at index {j} (value {}).",
                    values.get(j).copied().unwrap_or_default()
                ),
                None => format!("Store dp[{i}] = 1; no smaller earlier value can extend into index {i}."),
            },
            Some(3),
        );
    }

    let mut best_index: Option<usize> = None;
    let mut best_len = 0usize;
    for (idx, value) in dp.iter().enumerate() {
        if let Some(length) = value
            && *length > best_len
        {
            best_len = *length;
            best_index = Some(idx);
        }
    }
    let mut path_indices = Vec::new();
    let mut cursor = best_index;
    while let Some(idx) = cursor {
        path_indices.push(idx);
        cursor = predecessor.get(idx).copied().flatten();
        if path_indices.len() > values.len() {
            break;
        }
    }
    path_indices.reverse();
    let path: Vec<(usize, usize)> = path_indices.iter().map(|&idx| (0, idx)).collect();
    let sequence: Vec<String> = path_indices
        .iter()
        .filter_map(|&idx| values.get(idx))
        .map(i32::to_string)
        .collect();
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &table,
        best_index.map(|idx| (0, idx)),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", best_len.to_string()),
            DpMetricEntry::new("Sequence", sequence.join(" → ")),
        ],
        reads,
        writes,
        best_len.to_string(),
    );
    timeline.push(
        final_state,
        "Done",
        format!(
            "Longest increasing subsequence has length {best_len}: {}",
            sequence.join(" → ")
        ),
        None,
    );
    timeline
}

fn table_value(table: &[Vec<usize>], row: usize, col: usize) -> usize {
    table
        .get(row)
        .and_then(|table_row| table_row.get(col))
        .copied()
        .unwrap_or(0)
}

fn grid_metrics(label: &str, reads: usize, answer: &str) -> Vec<DpMetricEntry> {
    vec![
        DpMetricEntry::new("Cell", label.to_string()),
        DpMetricEntry::new("Reads", reads.to_string()),
        DpMetricEntry::new("Answer", answer.to_string()),
    ]
}

/// Builds the 2D prefix-table timeline for Longest Common Subsequence.
#[must_use]
pub fn build_lcs_timeline(first: &str, second: &str) -> Timeline<DpState> {
    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();
    let rows = first_chars.len() + 1;
    let cols = second_chars.len() + 1;
    let row_labels = prefix_labels(&first_chars);
    let col_labels = prefix_labels(&second_chars);
    let mut numeric = vec![vec![0usize; cols]; rows];
    let mut values = empty_values(rows, cols);
    for r in 0..rows {
        set_cell(&mut values, r, 0, "0");
    }
    for c in 0..cols {
        set_cell(&mut values, 0, c, "0");
    }
    let mut reads = 0usize;
    let mut writes = rows.saturating_add(cols).saturating_sub(1);
    let mut timeline = Timeline::new();
    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((0, 0)),
        &[],
        &[],
        grid_metrics("∅,∅", reads, "0"),
        reads,
        writes,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Compare \"{first}\" with \"{second}\"; the empty-prefix row and column are all zero."
        ),
        Some(0),
    );

    for r in 1..rows {
        for c in 1..cols {
            let first_char = first_chars.get(r - 1).copied().unwrap_or('?');
            let second_char = second_chars.get(c - 1).copied().unwrap_or('?');
            let (value, dependencies, narration, line) = if first_char == second_char {
                reads += 1;
                let value = table_value(&numeric, r - 1, c - 1).saturating_add(1);
                (
                    value,
                    vec![(r - 1, c - 1)],
                    format!(
                        "Characters match ('{first_char}'); extend the diagonal for length {value}."
                    ),
                    Some(2),
                )
            } else {
                reads += 2;
                let up = table_value(&numeric, r - 1, c);
                let left = table_value(&numeric, r, c - 1);
                let value = up.max(left);
                let source = if up >= left {
                    format!("dropping '{first_char}' from the first string (up = {up})")
                } else {
                    format!("dropping '{second_char}' from the second string (left = {left})")
                };
                (
                    value,
                    vec![(r - 1, c), (r, c - 1)],
                    format!(
                        "Characters '{first_char}' and '{second_char}' differ; choose {value} by {source}."
                    ),
                    Some(3),
                )
            };
            if let Some(table_row) = numeric.get_mut(r)
                && let Some(slot) = table_row.get_mut(c)
            {
                *slot = value;
            }
            writes += 1;
            set_cell(&mut values, r, c, value.to_string());
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &values,
                Some((r, c)),
                &dependencies,
                &[],
                grid_metrics(
                    &format!("{first_char},{second_char}"),
                    reads,
                    &value.to_string(),
                ),
                reads,
                writes,
                value.to_string(),
            );
            timeline.push(state, "Fill", narration, line);
        }
    }

    let mut path = Vec::new();
    let mut r = first_chars.len();
    let mut c = second_chars.len();
    while r > 0 && c > 0 {
        let first_char = first_chars.get(r - 1).copied().unwrap_or('?');
        let second_char = second_chars.get(c - 1).copied().unwrap_or('?');
        if first_char == second_char {
            path.push((r, c));
            r -= 1;
            c -= 1;
        } else if table_value(&numeric, r - 1, c) >= table_value(&numeric, r, c - 1) {
            r -= 1;
        } else {
            c -= 1;
        }
    }
    path.reverse();
    let answer = table_value(&numeric, first_chars.len(), second_chars.len());
    let subsequence: Vec<String> = path
        .iter()
        .filter_map(|&(pr, _)| first_chars.get(pr.saturating_sub(1)))
        .map(char::to_string)
        .collect();
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((first_chars.len(), second_chars.len())),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer.to_string()),
            DpMetricEntry::new("Subsequence", subsequence.join(" → ")),
        ],
        reads,
        writes,
        answer.to_string(),
    );
    timeline.push(
        final_state,
        "Done",
        format!(
            "Longest common subsequence is \"{}\" with length {answer}; highlighted diagonal cells contributed each matched character.",
            subsequence.join("")
        ),
        None,
    );
    timeline
}

/// Builds the 2D grid timeline for Edit Distance.
#[must_use]
pub fn build_edit_distance_timeline(first: &str, second: &str) -> Timeline<DpState> {
    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();
    let rows = first_chars.len() + 1;
    let cols = second_chars.len() + 1;
    let row_labels = prefix_labels(&first_chars);
    let col_labels = prefix_labels(&second_chars);
    let mut numeric = vec![vec![0usize; cols]; rows];
    let mut values = empty_values(rows, cols);
    for i in 0..rows {
        set_cell(&mut values, i, 0, i.to_string());
        if let Some(table_row) = numeric.get_mut(i)
            && let Some(slot) = table_row.first_mut()
        {
            *slot = i;
        }
    }
    for j in 0..cols {
        set_cell(&mut values, 0, j, j.to_string());
        if let Some(table_row) = numeric.first_mut()
            && let Some(slot) = table_row.get_mut(j)
        {
            *slot = j;
        }
    }
    let mut reads = 0usize;
    let mut writes = rows.saturating_add(cols).saturating_sub(1);
    let mut timeline = Timeline::new();
    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((0, 0)),
        &[],
        &[],
        grid_metrics("∅,∅", reads, "0"),
        reads,
        writes,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Transform \"{first}\" into \"{second}\"; the first row and column count pure insertions and deletions."
        ),
        Some(0),
    );

    for r in 1..rows {
        for c in 1..cols {
            reads += 3;
            let first_char = first_chars.get(r - 1).copied().unwrap_or('?');
            let second_char = second_chars.get(c - 1).copied().unwrap_or('?');
            let substitution_cost = usize::from(first_char != second_char);
            let diagonal = table_value(&numeric, r - 1, c - 1).saturating_add(substitution_cost);
            let deletion = table_value(&numeric, r - 1, c).saturating_add(1);
            let insertion = table_value(&numeric, r, c - 1).saturating_add(1);
            let value = diagonal.min(deletion).min(insertion);
            let operation = if value == diagonal {
                if substitution_cost == 0 {
                    format!("'{first_char}' already matches")
                } else {
                    format!("replace '{first_char}' with '{second_char}'")
                }
            } else if value == deletion {
                format!("delete '{first_char}'")
            } else {
                format!("insert '{second_char}'")
            };
            if let Some(table_row) = numeric.get_mut(r)
                && let Some(slot) = table_row.get_mut(c)
            {
                *slot = value;
            }
            writes += 1;
            set_cell(&mut values, r, c, value.to_string());
            let dependencies = vec![(r - 1, c - 1), (r - 1, c), (r, c - 1)];
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &values,
                Some((r, c)),
                &dependencies,
                &[],
                grid_metrics(
                    &format!("{first_char},{second_char}"),
                    reads,
                    &value.to_string(),
                ),
                reads,
                writes,
                value.to_string(),
            );
            timeline.push(
                state,
                "Fill",
                format!(
                    "Prefix cost is {value}: diagonal {diagonal}, delete {deletion}, insert {insertion}; choose to {operation}."
                ),
                Some(3),
            );
        }
    }

    let mut path = vec![(first_chars.len(), second_chars.len())];
    let mut r = first_chars.len();
    let mut c = second_chars.len();
    while r > 0 || c > 0 {
        let current = table_value(&numeric, r, c);
        if r > 0
            && c > 0
            && current
                == table_value(&numeric, r - 1, c - 1).saturating_add(usize::from(
                    first_chars.get(r - 1).copied().unwrap_or('?')
                        != second_chars.get(c - 1).copied().unwrap_or('?'),
                ))
        {
            r -= 1;
            c -= 1;
        } else if r > 0 && current == table_value(&numeric, r - 1, c).saturating_add(1) {
            r -= 1;
        } else if c > 0 && current == table_value(&numeric, r, c - 1).saturating_add(1) {
            c -= 1;
        } else {
            break;
        }
        path.push((r, c));
        if path.len() > rows.saturating_add(cols) {
            break;
        }
    }
    path.reverse();
    let answer = table_value(&numeric, first_chars.len(), second_chars.len());
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &values,
        Some((first_chars.len(), second_chars.len())),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer.to_string()),
            DpMetricEntry::new("Path cells", path.len().to_string()),
        ],
        reads,
        writes,
        answer.to_string(),
    );
    timeline.push(
        final_state,
        "Done",
        format!(
            "Minimum edit distance from \"{first}\" to \"{second}\" is {answer}; follow the highlighted path backward to read the optimal operations."
        ),
        None,
    );
    timeline
}

fn bool_text(value: bool) -> &'static str {
    if value { "T" } else { "F" }
}

/// Builds the subset-reachability timeline for Partition Equal Subset Sum.
#[must_use]
pub fn build_partition_timeline(values: &[u32]) -> Timeline<DpState> {
    let total = values
        .iter()
        .copied()
        .fold(0usize, |sum, value| sum.saturating_add(value as usize));
    let target = total / 2;
    let rows = values.len() + 1;
    let cols = target + 1;
    let mut row_labels = vec!["none".to_string()];
    row_labels.extend(values.iter().map(u32::to_string));
    let col_labels = numeric_global_labels(cols);
    let mut reachable = vec![vec![false; cols]; rows];
    let mut table = empty_values(rows, cols);
    for c in 0..cols {
        if let Some(table_row) = reachable.first_mut()
            && let Some(slot) = table_row.get_mut(c)
        {
            *slot = c == 0;
        }
        set_cell(&mut table, 0, c, bool_text(c == 0));
    }
    for r in 1..rows {
        if let Some(table_row) = reachable.get_mut(r)
            && let Some(slot) = table_row.first_mut()
        {
            *slot = true;
        }
        set_cell(&mut table, r, 0, "T");
    }
    let mut reads = 0usize;
    let mut writes = rows.saturating_add(cols).saturating_sub(1);
    let mut timeline = Timeline::new();
    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &table,
        Some((0, 0)),
        &[],
        &[],
        vec![
            DpMetricEntry::new("Total", total.to_string()),
            DpMetricEntry::new("Target", target.to_string()),
            DpMetricEntry::new("Answer", "—"),
        ],
        reads,
        writes,
        "—",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Numbers {values:?} total {total}; prove a subset reaches target {target} using the first r items."
        ),
        Some(0),
    );

    for (item_idx, &item) in values.iter().enumerate() {
        let r = item_idx + 1;
        let weight = item as usize;
        for c in 0..cols {
            reads += 1;
            let skip = reachable
                .get(r - 1)
                .and_then(|table_row| table_row.get(c))
                .copied()
                .unwrap_or(false);
            let take = weight <= c
                && reachable
                    .get(r - 1)
                    .and_then(|table_row| table_row.get(c - weight))
                    .copied()
                    .unwrap_or(false);
            let value = skip || take;
            if let Some(table_row) = reachable.get_mut(r)
                && let Some(slot) = table_row.get_mut(c)
            {
                *slot = value;
            }
            writes += 1;
            set_cell(&mut table, r, c, bool_text(value));
            let mut dependencies = Vec::new();
            dependencies.push((r - 1, c));
            if weight <= c {
                dependencies.push((r - 1, c - weight));
            }
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &table,
                Some((r, c)),
                &dependencies,
                &[],
                vec![
                    DpMetricEntry::new("Item", format!("{} (w={item})", r - 1)),
                    DpMetricEntry::new("Capacity", c.to_string()),
                    DpMetricEntry::new("Reachable", bool_text(value)),
                ],
                reads,
                writes,
                bool_text(value),
            );
            timeline.push(
                state,
                "Fill",
                if take {
                    format!(
                        "Considering {item}, sum {c} is reachable by taking it from previous-row sum {} (skip also gives {}).",
                        c - weight,
                        bool_text(skip)
                    )
                } else if skip {
                    format!(
                        "Considering {item}, sum {c} was already reachable without it; taking it is impossible or unhelpful."
                    )
                } else {
                    format!(
                        "Sum {c} is reachable neither without {item} nor by taking it from an earlier subset."
                    )
                },
                Some(3),
            );
        }
    }

    let possible = total % 2 == 0
        && reachable
            .get(values.len())
            .and_then(|row| row.get(target))
            .copied()
            .unwrap_or(false);
    let mut path = Vec::new();
    if possible {
        let mut r = values.len();
        let mut c = target;
        path.push((r, c));
        while r > 0 && c > 0 {
            if reachable
                .get(r - 1)
                .and_then(|row| row.get(c))
                .copied()
                .unwrap_or(false)
            {
                r -= 1;
            } else {
                let weight = values.get(r - 1).copied().unwrap_or(0) as usize;
                path.push((r, c));
                c = c.saturating_sub(weight);
                r -= 1;
            }
            path.push((r, c));
            if path.len() > rows.saturating_add(cols) {
                break;
            }
        }
    }
    let answer = if possible { "true" } else { "false" };
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &table,
        Some((values.len(), target)),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer),
            DpMetricEntry::new("Total", total.to_string()),
            DpMetricEntry::new("Target", target.to_string()),
        ],
        reads,
        writes,
        answer,
    );
    timeline.push(
        final_state,
        "Done",
        if possible {
            format!(
                "The bottom-right cell is T: a subset of {values:?} sums to {target}, so the array splits into two equal halves."
            )
        } else {
            format!(
                "The bottom-right target cell is F (total {total}, target {target}); no subset has the required sum."
            )
        },
        None,
    );
    timeline
}

/// Builds the take-vs-skip timeline for 0/1 Knapsack.
#[must_use]
pub fn build_knapsack_timeline(
    weights: &[u32],
    values: &[u32],
    capacity: usize,
) -> Timeline<DpState> {
    let items: Vec<(u32, u32)> = weights
        .iter()
        .copied()
        .zip(values.iter().copied())
        .collect();
    let rows = items.len() + 1;
    let cols = capacity.saturating_add(1);
    let mut row_labels = vec!["none".to_string()];
    row_labels.extend(
        items
            .iter()
            .map(|(weight, value)| format!("{weight}/{value}")),
    );
    let col_labels = numeric_global_labels(cols);
    let mut numeric = vec![vec![0u32; cols]; rows];
    let table = filled_values(rows, cols, "0");
    let mut values_table = table;
    let mut reads = 0usize;
    let mut writes = rows.saturating_add(cols).saturating_sub(1);
    let mut timeline = Timeline::new();
    let initial = make_dp_state(
        &row_labels,
        &col_labels,
        &values_table,
        Some((0, 0)),
        &[],
        &[],
        vec![
            DpMetricEntry::new("Capacity", capacity.to_string()),
            DpMetricEntry::new("Answer", "0"),
        ],
        reads,
        writes,
        "0",
    );
    timeline.push(
        initial,
        "Initial",
        format!(
            "Items are weight/value pairs {items:?} with capacity {capacity}; row and column zero are worth 0."
        ),
        Some(0),
    );

    for (item_idx, &(weight_u32, item_value)) in items.iter().enumerate() {
        let r = item_idx + 1;
        let weight = weight_u32 as usize;
        for c in 0..cols {
            reads += 1;
            let skip = numeric
                .get(r - 1)
                .and_then(|table_row| table_row.get(c))
                .copied()
                .unwrap_or(0);
            let fits = weight <= c;
            let take = if fits {
                numeric
                    .get(r - 1)
                    .and_then(|table_row| table_row.get(c - weight))
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(item_value)
            } else {
                0
            };
            let decided = if fits { skip.max(take) } else { skip };
            if let Some(table_row) = numeric.get_mut(r)
                && let Some(slot) = table_row.get_mut(c)
            {
                *slot = decided;
            }
            writes += 1;
            set_cell(&mut values_table, r, c, decided.to_string());
            let mut dependencies = Vec::new();
            dependencies.push((r - 1, c));
            if fits {
                dependencies.push((r - 1, c - weight));
            }
            let state = make_dp_state(
                &row_labels,
                &col_labels,
                &values_table,
                Some((r, c)),
                &dependencies,
                &[],
                vec![
                    DpMetricEntry::new(
                        "Item",
                        format!("{} ({}w/{}v)", r - 1, weight_u32, item_value),
                    ),
                    DpMetricEntry::new("Capacity", c.to_string()),
                    DpMetricEntry::new("Best", decided.to_string()),
                ],
                reads,
                writes,
                decided.to_string(),
            );
            timeline.push(
                state,
                "Fill",
                if fits {
                    if take > skip {
                        format!(
                            "Item {item_idx} fits: take gives {take} from the previous row, beating skip value {skip}."
                        )
                    } else {
                        format!(
                            "Item {item_idx} fits but take gives {take}, no better than skipping for {skip}; keep {decided}."
                        )
                    }
                } else {
                    format!(
                        "Item {item_idx} weighs {weight_u32} and cannot fit in remaining capacity {c}; carry the skip value {skip}."
                    )
                },
                Some(4),
            );
        }
    }

    let answer = numeric
        .last()
        .and_then(|row| row.last())
        .copied()
        .unwrap_or(0);
    let mut path = Vec::new();
    let mut r = items.len();
    let mut c = capacity;
    path.push((r, c));
    while r > 0 && c > 0 {
        let above = numeric
            .get(r - 1)
            .and_then(|table_row| table_row.get(c))
            .copied()
            .unwrap_or(0);
        let current = numeric
            .get(r)
            .and_then(|table_row| table_row.get(c))
            .copied()
            .unwrap_or(0);
        if current == above {
            r -= 1;
        } else {
            let weight = items.get(r - 1).map_or(0, |item| item.0) as usize;
            path.push((r, c));
            c = c.saturating_sub(weight);
            r -= 1;
        }
        path.push((r, c));
        if path.len() > rows.saturating_add(cols) {
            break;
        }
    }
    let final_state = make_dp_state(
        &row_labels,
        &col_labels,
        &values_table,
        Some((items.len(), capacity)),
        &[],
        &path,
        vec![
            DpMetricEntry::new("Answer", answer.to_string()),
            DpMetricEntry::new("Capacity", capacity.to_string()),
            DpMetricEntry::new("Items", items.len().to_string()),
        ],
        reads,
        writes,
        answer.to_string(),
    );
    timeline.push(
        final_state,
        "Done",
        format!(
            "Maximum value within capacity {capacity} is {answer}; backtracking shows which items were taken."
        ),
        None,
    );
    timeline
}

/// Builds the representative timeline for the selected DP algorithm.
#[must_use]
pub fn build_dynamic_programming_timeline(algorithm: DpAlgorithm) -> Timeline<DpState> {
    match algorithm {
        DpAlgorithm::CoinChangeBottomUp => build_coin_change_bottom_up_timeline(&[1, 2, 5], 11),
        DpAlgorithm::CoinChangeTopDown => build_coin_change_top_down_timeline(&[1, 2, 5], 11),
        DpAlgorithm::LongestIncreasingSubsequence => {
            build_lis_timeline(&[10, 9, 2, 5, 3, 7, 101, 18])
        }
        DpAlgorithm::LongestCommonSubsequence => build_lcs_timeline("abcde", "ace"),
        DpAlgorithm::EditDistance => build_edit_distance_timeline("horse", "ros"),
        DpAlgorithm::PartitionEqualSubsetSum => build_partition_timeline(&[1, 5, 11, 5]),
        DpAlgorithm::Knapsack01 => build_knapsack_timeline(&[2, 3, 4, 5], &[3, 4, 5, 6], 5),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn assert_timeline_invariants(algorithm: DpAlgorithm, timeline: &Timeline<DpState>) {
        assert!(
            !timeline.is_empty(),
            "{} timeline is empty",
            algorithm.name()
        );
        assert!(
            timeline.len() <= 1_500,
            "{} produced {} frames",
            algorithm.name(),
            timeline.len()
        );
        let pseudo_len = algorithm.pseudocode().len();
        let first = timeline.frames().first();
        let rows = first.map_or(0, |frame| frame.state.row_labels.len());
        let cols = first.map_or(0, |frame| frame.state.col_labels.len());
        let mut last_reads = 0usize;
        let mut last_writes = 0usize;
        let mut last_computed = 0usize;
        for frame in timeline.frames() {
            let state = &frame.state;
            assert!(
                dp_state_is_valid(state),
                "{} produced an invalid DP table",
                algorithm.name()
            );
            assert_eq!(state.row_labels.len(), rows);
            assert_eq!(state.col_labels.len(), cols);
            assert!(!frame.narration.trim().is_empty());
            if let Some(line) = frame.pseudocode_line {
                assert!(
                    line < pseudo_len,
                    "{} pseudocode line {line} out of bounds",
                    algorithm.name()
                );
            }
            assert!(state.reads >= last_reads);
            assert!(state.writes >= last_writes);
            assert!(state.computed >= last_computed);
            last_reads = state.reads;
            last_writes = state.writes;
            last_computed = state.computed;
            assert!(!state.metrics.is_empty());
            assert!(!state.answer.trim().is_empty());
        }
        assert_eq!(
            timeline.frames().last().map(|frame| frame.phase),
            Some("Done")
        );
    }

    #[test]
    fn representative_dp_timelines_reach_expected_answers() {
        let expected = [
            (DpAlgorithm::CoinChangeBottomUp, "3"),
            (DpAlgorithm::CoinChangeTopDown, "3"),
            (DpAlgorithm::LongestIncreasingSubsequence, "4"),
            (DpAlgorithm::LongestCommonSubsequence, "3"),
            (DpAlgorithm::EditDistance, "3"),
            (DpAlgorithm::PartitionEqualSubsetSum, "true"),
            (DpAlgorithm::Knapsack01, "7"),
        ];
        for (algorithm, answer) in expected {
            let timeline = build_dynamic_programming_timeline(algorithm);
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
    }

    fn small_string(chars: Vec<char>) -> String {
        chars.into_iter().collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]

        #[test]
        fn proptest_coin_change_variants_match(
            coins in prop::collection::vec(1u32..=6, 1..5),
            amount in 0usize..20,
        ) {
            let bottom = build_coin_change_bottom_up_timeline(&coins, amount);
            assert_timeline_invariants(DpAlgorithm::CoinChangeBottomUp, &bottom);
            let top_down = build_coin_change_top_down_timeline(&coins, amount);
            assert_timeline_invariants(DpAlgorithm::CoinChangeTopDown, &top_down);
            let expected = coin_change_min_coins(&coins, amount)
                .map_or_else(|| "-1".to_string(), |value| value.to_string());
            prop_assert_eq!(
                bottom.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                expected.clone()
            );
            prop_assert_eq!(
                top_down.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                expected
            );
        }

        #[test]
        fn proptest_lis_matches_reference(
            values in prop::collection::vec(-5i32..=10, 0..10)
        ) {
            let timeline = build_lis_timeline(&values);
            assert_timeline_invariants(
                DpAlgorithm::LongestIncreasingSubsequence,
                &timeline,
            );
            prop_assert_eq!(
                timeline.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                longest_increasing_subsequence_len(&values).to_string()
            );
        }

        #[test]
        fn proptest_lcs_and_edit_match_reference(
            first_chars in prop::collection::vec(prop::sample::select(vec!['a', 'b', 'c']), 0..6),
            second_chars in prop::collection::vec(prop::sample::select(vec!['a', 'b', 'c']), 0..6),
        ) {
            let first = small_string(first_chars);
            let second = small_string(second_chars);
            let lcs = build_lcs_timeline(&first, &second);
            assert_timeline_invariants(DpAlgorithm::LongestCommonSubsequence, &lcs);
            prop_assert_eq!(
                lcs.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                longest_common_subsequence_len(&first, &second).to_string()
            );

            let edit = build_edit_distance_timeline(&first, &second);
            assert_timeline_invariants(DpAlgorithm::EditDistance, &edit);
            prop_assert_eq!(
                edit.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                edit_distance(&first, &second).to_string()
            );
        }

        #[test]
        fn proptest_partition_matches_reference(
            values in prop::collection::vec(0u32..=8, 0..8)
        ) {
            let timeline = build_partition_timeline(&values);
            assert_timeline_invariants(DpAlgorithm::PartitionEqualSubsetSum, &timeline);
            prop_assert_eq!(
                timeline.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                partition_equal_subset_sum(&values).to_string()
            );
        }

        #[test]
        fn proptest_knapsack_matches_reference(
            weights in prop::collection::vec(0u32..=6, 0..6),
            extra_values in prop::collection::vec(0u32..=9, 0..6),
            capacity in 0usize..12,
        ) {
            let item_count = weights.len().min(extra_values.len());
            let weights: Vec<u32> = weights.into_iter().take(item_count).collect();
            let values: Vec<u32> = extra_values.into_iter().take(item_count).collect();
            let timeline = build_knapsack_timeline(&weights, &values, capacity);
            assert_timeline_invariants(DpAlgorithm::Knapsack01, &timeline);
            prop_assert_eq!(
                timeline.frames().last().map(|frame| frame.state.answer.clone()).unwrap_or_default(),
                knapsack_max_value(&weights, &values, capacity).to_string()
            );
        }
    }
}
