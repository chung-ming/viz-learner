use crate::topics::backtracking::BacktrackingAlgorithm;
use crate::topics::binary_search::BinarySearchAlgorithm;
use crate::topics::dynamic_programming::DpAlgorithm;
use crate::topics::graphs::GraphAlgorithm;
use crate::topics::heaps::HeapAlgorithm;
use crate::topics::intervals::IntervalAlgorithm;
use crate::topics::linked_lists::LinkedListAlgorithm;
use crate::topics::monotonic_stack::MonotonicStackAlgorithm;
use crate::topics::prefix_sums::PrefixSumAlgorithm;
use crate::topics::sorting::SortAlgorithm;
use crate::topics::trie::TrieAlgorithm;
use crate::topics::two_pointers::TwoPointerAlgorithm;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLanguage {
    Rust,
    Java,
    Python,
}

impl CodeLanguage {
    pub const ALL: &'static [Self] = &[Self::Rust, Self::Java, Self::Python];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Java => "Java",
            Self::Python => "Python",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeLine {
    pub text: &'static str,
    pub step: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeBundle {
    pub rust: &'static [CodeLine],
    pub java: &'static [CodeLine],
    pub python: &'static [CodeLine],
}

impl CodeBundle {
    #[must_use]
    pub const fn lines(self, lang: CodeLanguage) -> &'static [CodeLine] {
        match lang {
            CodeLanguage::Rust => self.rust,
            CodeLanguage::Java => self.java,
            CodeLanguage::Python => self.python,
        }
    }
}

macro_rules! cl {
    ($text:expr, $step:expr $(,)?) => {
        CodeLine {
            text: $text,
            step: $step,
        }
    };
}

// ---------------------------------------------------------------------------
// Sorting (5 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn sorting_code(algo: SortAlgorithm) -> CodeBundle {
    match algo {
        SortAlgorithm::Bubble => CodeBundle {
            rust: &[
                cl!("for pass in 0..a.len() {", Some(0)),
                cl!("    let mut swapped = false;", Some(1)),
                cl!("    for i in 0..a.len() - 1 - pass {", Some(2)),
                cl!("        if a[i] > a[i + 1] {", Some(3)),
                cl!("            a.swap(i, i + 1); swapped = true;", Some(4)),
                cl!("        }", None),
                cl!("    }", None),
                cl!("    if !swapped { break; }", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("for (int pass = 0; pass < a.length; pass++) {", Some(0)),
                cl!("    boolean swapped = false;", Some(1)),
                cl!(
                    "    for (int i = 0; i < a.length - 1 - pass; i++) {",
                    Some(2),
                ),
                cl!("        if (a[i] > a[i + 1]) {", Some(3)),
                cl!(
                    "            int t = a[i]; a[i] = a[i + 1]; a[i + 1] = t;",
                    Some(4),
                ),
                cl!("            swapped = true;", Some(4)),
                cl!("        }", None),
                cl!("    }", None),
                cl!("    if (!swapped) break;", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("for p in range(len(a)):", Some(0)),
                cl!("    swapped = False", Some(1)),
                cl!("    for i in range(len(a) - 1 - p):", Some(2)),
                cl!("        if a[i] > a[i + 1]:", Some(3)),
                cl!(
                    "            a[i], a[i + 1] = a[i + 1], a[i]; swapped = True",
                    Some(4),
                ),
                cl!("    if not swapped: break", Some(5)),
            ],
        },
        SortAlgorithm::Insertion => CodeBundle {
            rust: &[
                cl!("for i in 1..a.len() {", Some(1)),
                cl!("    let mut j = i;", Some(2)),
                cl!("    while j > 0 && a[j - 1] > a[j] {", Some(3)),
                cl!("        a.swap(j - 1, j);", Some(4)),
                cl!("        j -= 1;", Some(4)),
                cl!("    }", None),
                cl!("    // a[0..=i] is sorted", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("for (int i = 1; i < a.length; i++) {", Some(1)),
                cl!("    int j = i;", Some(2)),
                cl!("    while (j > 0 && a[j - 1] > a[j]) {", Some(3)),
                cl!(
                    "        int t = a[j - 1]; a[j - 1] = a[j]; a[j] = t;",
                    Some(4),
                ),
                cl!("        j--;", Some(4)),
                cl!("    }", None),
                cl!("    // a[0..i] is sorted", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("for i in range(1, len(a)):", Some(1)),
                cl!("    j = i", Some(2)),
                cl!("    while j > 0 and a[j - 1] > a[j]:", Some(3)),
                cl!("        a[j - 1], a[j] = a[j], a[j - 1]", Some(4)),
                cl!("        j -= 1", Some(4)),
                cl!("    # a[:i + 1] is sorted", Some(5)),
            ],
        },
        SortAlgorithm::Selection => CodeBundle {
            rust: &[
                cl!("for i in 0..a.len() {", Some(0)),
                cl!("    let mut min_idx = i;", Some(1)),
                cl!("    for j in (i + 1)..a.len() {", Some(2)),
                cl!("        if a[j] < a[min_idx] { min_idx = j; }", Some(3)),
                cl!("    }", None),
                cl!("    a.swap(i, min_idx);", Some(4)),
                cl!("    // a[i] is now sorted", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("for (int i = 0; i < a.length; i++) {", Some(0)),
                cl!("    int minIdx = i;", Some(1)),
                cl!("    for (int j = i + 1; j < a.length; j++) {", Some(2)),
                cl!("        if (a[j] < a[minIdx]) minIdx = j;", Some(3)),
                cl!("    }", None),
                cl!(
                    "    int t = a[i]; a[i] = a[minIdx]; a[minIdx] = t;",
                    Some(4),
                ),
                cl!("    // a[i] is now sorted", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("for i in range(len(a)):", Some(0)),
                cl!("    min_idx = i", Some(1)),
                cl!("    for j in range(i + 1, len(a)):", Some(2)),
                cl!("        if a[j] < a[min_idx]: min_idx = j", Some(3)),
                cl!("    a[i], a[min_idx] = a[min_idx], a[i]", Some(4)),
                cl!("    # a[i] is now sorted", Some(5)),
            ],
        },
        SortAlgorithm::Merge => CodeBundle {
            rust: &[
                cl!("fn merge_sort(a: &mut [i32]) {", Some(0)),
                cl!("    if a.len() <= 1 { return; }", Some(1)),
                cl!("    let mid = a.len() / 2;", Some(2)),
                cl!(
                    "    merge_sort(&mut a[..mid]); merge_sort(&mut a[mid..]);",
                    Some(3),
                ),
                cl!("    // compare left[l] <= right[r]", Some(4)),
                cl!("    merge_into(a, mid);", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("void mergeSort(int[] a, int lo, int hi) {", Some(0)),
                cl!("    if (hi - lo <= 1) return;", Some(1)),
                cl!("    int mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    mergeSort(a, lo, mid); mergeSort(a, mid, hi);", Some(3)),
                cl!("    // compare left[l] <= right[r]", Some(4)),
                cl!("    merge(a, lo, mid, hi);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("def merge_sort(a):", Some(0)),
                cl!("    if len(a) <= 1: return a", Some(1)),
                cl!("    mid = len(a) // 2", Some(2)),
                cl!(
                    "    left = merge_sort(a[:mid]); right = merge_sort(a[mid:])",
                    Some(3),
                ),
                cl!("    # compare left[l] <= right[r]", Some(4)),
                cl!("    return merge(left, right)", Some(5)),
            ],
        },
        SortAlgorithm::Quick => CodeBundle {
            rust: &[
                cl!(
                    "fn quick_sort(a: &mut [i32], lo: usize, hi: usize) {",
                    Some(0),
                ),
                cl!("    let pivot = a[hi]; let mut i = lo;", Some(1)),
                cl!("    for j in lo..hi {", Some(2)),
                cl!(
                    "        if a[j] <= pivot { a.swap(i, j); i += 1; }",
                    Some(3),
                ),
                cl!("    }", None),
                cl!("    a.swap(i, hi);", Some(4)),
                cl!(
                    "    quick_sort(a, lo, i.saturating_sub(1)); quick_sort(a, i + 1, hi);",
                    Some(5),
                ),
                cl!("}", None),
            ],
            java: &[
                cl!("void quickSort(int[] a, int lo, int hi) {", Some(0)),
                cl!("    int pivot = a[hi], i = lo;", Some(1)),
                cl!("    for (int j = lo; j < hi; j++) {", Some(2)),
                cl!(
                    "        if (a[j] <= pivot) { swap(a, i, j); i++; }",
                    Some(3),
                ),
                cl!("    }", None),
                cl!("    swap(a, i, hi);", Some(4)),
                cl!(
                    "    quickSort(a, lo, i - 1); quickSort(a, i + 1, hi);",
                    Some(5),
                ),
                cl!("}", None),
            ],
            python: &[
                cl!("def quick_sort(a, lo, hi):", Some(0)),
                cl!("    pivot, i = a[hi], lo", Some(1)),
                cl!("    for j in range(lo, hi):", Some(2)),
                cl!(
                    "        if a[j] <= pivot: a[i], a[j] = a[j], a[i]; i += 1",
                    Some(3),
                ),
                cl!("    a[i], a[hi] = a[hi], a[i]", Some(4)),
                cl!(
                    "    quick_sort(a, lo, i - 1); quick_sort(a, i + 1, hi)",
                    Some(5),
                ),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Two Pointers & Sliding Window (7 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn two_pointers_code(algo: TwoPointerAlgorithm) -> CodeBundle {
    match algo {
        TwoPointerAlgorithm::LongestSubstring => CodeBundle {
            rust: &[
                cl!(
                    "let (mut seen, mut l, mut best) = (HashMap::new(), 0, 0);",
                    Some(0),
                ),
                cl!("for (r, ch) in s.chars().enumerate() {", Some(1)),
                cl!("    *seen.entry(ch).or_insert(0) += 1;", Some(2)),
                cl!("    while seen[&ch] > 1 {", Some(3)),
                cl!(
                    "        *seen.get_mut(&chars[l]).unwrap() -= 1; l += 1;",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("    best = best.max(r - l + 1);", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Map<Character, Integer> seen = new HashMap<>(); int l = 0, best = 0;",
                    Some(0),
                ),
                cl!("for (int r = 0; r < s.length(); r++) {", Some(1)),
                cl!(
                    "    char c = s.charAt(r); seen.merge(c, 1, Integer::sum);",
                    Some(2),
                ),
                cl!("    while (seen.get(c) > 1) {", Some(3)),
                cl!(
                    "        seen.merge(s.charAt(l++), -1, Integer::sum);",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("    best = Math.max(best, r - l + 1);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("seen, l, best = {}, 0, 0", Some(0)),
                cl!("for r, ch in enumerate(s):", Some(1)),
                cl!("    seen[ch] = seen.get(ch, 0) + 1", Some(2)),
                cl!("    while seen[ch] > 1:", Some(3)),
                cl!("        seen[s[l]] -= 1; l += 1", Some(4)),
                cl!("    best = max(best, r - l + 1)", Some(5)),
            ],
        },
        TwoPointerAlgorithm::MinWindow => CodeBundle {
            rust: &[
                cl!("let (need, mut have, mut l) = (counts(t), 0, 0);", Some(0)),
                cl!("for (r, ch) in s.iter().enumerate() {", Some(1)),
                cl!("    add_char(&mut win, *ch, &need, &mut have);", Some(2)),
                cl!("    while have == need.len() {", Some(3)),
                cl!("        best = pick_shorter(best, (l, r));", Some(4)),
                cl!(
                    "        remove_char(&mut win, s[l], &need, &mut have); l += 1;",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Map<Character, Integer> need = counts(t), win = new HashMap<>(); int have = 0, l = 0;",
                    Some(0),
                ),
                cl!("for (int r = 0; r < s.length(); r++) {", Some(1)),
                cl!(
                    "    addChar(win, s.charAt(r), need); // update have",
                    Some(2),
                ),
                cl!("    while (have == need.size()) {", Some(3)),
                cl!("        best = shorter(best, l, r);", Some(4)),
                cl!(
                    "        removeChar(win, s.charAt(l++), need); // update have",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!(
                    "need, win, have, l, best = Counter(t), {}, 0, 0, None",
                    Some(0),
                ),
                cl!("for r, ch in enumerate(s):", Some(1)),
                cl!(
                    "    win[ch] = win.get(ch, 0) + 1; have += (win[ch] == need[ch])",
                    Some(2),
                ),
                cl!("    while have == len(need):", Some(3)),
                cl!(
                    "        best = min(best, (l, r)) if best else (l, r)",
                    Some(4),
                ),
                cl!(
                    "        c = s[l]; win[c] -= 1; have -= (win[c] < need[c]); l += 1",
                    Some(5),
                ),
            ],
        },
        TwoPointerAlgorithm::MaxWater => CodeBundle {
            rust: &[
                cl!(
                    "let (mut l, mut r, mut best) = (0, h.len() - 1, 0);",
                    Some(0),
                ),
                cl!("while l < r {", Some(1)),
                cl!("    let width = r - l;", Some(2)),
                cl!("    let area = h[l].min(h[r]) * width;", Some(3)),
                cl!("    best = best.max(area);", Some(4)),
                cl!("    if h[l] < h[r] { l += 1; } else { r -= 1; }", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("int l = 0, r = h.length - 1, best = 0;", Some(0)),
                cl!("while (l < r) {", Some(1)),
                cl!("    int width = r - l;", Some(2)),
                cl!("    int area = Math.min(h[l], h[r]) * width;", Some(3)),
                cl!("    best = Math.max(best, area);", Some(4)),
                cl!("    if (h[l] < h[r]) l++; else r--;", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("l, r, best = 0, len(h) - 1, 0", Some(0)),
                cl!("while l < r:", Some(1)),
                cl!("    width = r - l", Some(2)),
                cl!("    area = min(h[l], h[r]) * width", Some(3)),
                cl!("    best = max(best, area)", Some(4)),
                cl!("    if h[l] < h[r]: l += 1", Some(5)),
                cl!("    else: r -= 1", Some(5)),
            ],
        },
        TwoPointerAlgorithm::ThreeSum => CodeBundle {
            rust: &[
                cl!("a.sort_unstable(); let mut res = vec![];", Some(0)),
                cl!("for i in 0..a.len().saturating_sub(2) {", Some(1)),
                cl!("    let (mut l, mut r) = (i + 1, a.len() - 1);", Some(2)),
                cl!("    while l < r {", Some(3)),
                cl!("        let sum = a[i] + a[l] + a[r];", Some(4)),
                cl!(
                    "        if sum == 0 { res.push([a[i], a[l], a[r]]); l += 1; r -= 1; }",
                    Some(5),
                ),
                cl!(
                    "        else if sum < 0 { l += 1; } else { r -= 1; }",
                    Some(6),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Arrays.sort(a); List<int[]> res = new ArrayList<>();",
                    Some(0),
                ),
                cl!("for (int i = 0; i < a.length - 2; i++) {", Some(1)),
                cl!("    int l = i + 1, r = a.length - 1;", Some(2)),
                cl!("    while (l < r) {", Some(3)),
                cl!("        int sum = a[i] + a[l] + a[r];", Some(4)),
                cl!(
                    "        if (sum == 0) { res.add(new int[]{a[i], a[l++], a[r--]}); }",
                    Some(5),
                ),
                cl!("        else if (sum < 0) l++; else r--;", Some(6)),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("a.sort(); res = []", Some(0)),
                cl!("for i in range(len(a) - 2):", Some(1)),
                cl!("    l, r = i + 1, len(a) - 1", Some(2)),
                cl!("    while l < r:", Some(3)),
                cl!("        s = a[i] + a[l] + a[r]", Some(4)),
                cl!(
                    "        if s == 0: res.append([a[i], a[l], a[r]]); l += 1; r -= 1",
                    Some(5),
                ),
                cl!("        elif s < 0: l += 1", Some(6)),
                cl!("        else: r -= 1", Some(6)),
            ],
        },
        TwoPointerAlgorithm::TrapRain => CodeBundle {
            rust: &[
                cl!(
                    "let (mut l, mut r, mut lm, mut rm, mut water) = (0, h.len() - 1, 0, 0, 0);",
                    Some(0),
                ),
                cl!("while l < r {", Some(1)),
                cl!("    if h[l] <= h[r] {", Some(2)),
                cl!("        lm = lm.max(h[l]);", Some(3)),
                cl!("        water += lm - h[l]; l += 1;", Some(4)),
                cl!(
                    "    } else { rm = rm.max(h[r]); water += rm - h[r]; r -= 1; }",
                    Some(5),
                ),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "int l = 0, r = h.length - 1, lm = 0, rm = 0, water = 0;",
                    Some(0),
                ),
                cl!("while (l < r) {", Some(1)),
                cl!("    if (h[l] <= h[r]) {", Some(2)),
                cl!("        lm = Math.max(lm, h[l]);", Some(3)),
                cl!("        water += lm - h[l++];", Some(4)),
                cl!(
                    "    } else { rm = Math.max(rm, h[r]); water += rm - h[r--]; }",
                    Some(5),
                ),
                cl!("}", None),
            ],
            python: &[
                cl!("l, r, lm, rm, water = 0, len(h) - 1, 0, 0, 0", Some(0)),
                cl!("while l < r:", Some(1)),
                cl!("    if h[l] <= h[r]:", Some(2)),
                cl!("        lm = max(lm, h[l])", Some(3)),
                cl!("        water += lm - h[l]; l += 1", Some(4)),
                cl!(
                    "    else: rm = max(rm, h[r]); water += rm - h[r]; r -= 1",
                    Some(5),
                ),
            ],
        },
        TwoPointerAlgorithm::FixedWindow => CodeBundle {
            rust: &[
                cl!(
                    "let mut sum: i32 = a[..k].iter().sum(); let mut best = sum;",
                    Some(0),
                ),
                cl!("for r in k..a.len() {", Some(1)),
                cl!("    sum += a[r];", Some(2)),
                cl!("    sum -= a[r - k];", Some(3)),
                cl!("    best = best.max(sum);", Some(4)),
                cl!("}", None),
                cl!("return best;", Some(5)),
            ],
            java: &[
                cl!(
                    "int sum = 0; for (int i = 0; i < k; i++) sum += a[i]; int best = sum;",
                    Some(0),
                ),
                cl!("for (int r = k; r < a.length; r++) {", Some(1)),
                cl!("    sum += a[r];", Some(2)),
                cl!("    sum -= a[r - k];", Some(3)),
                cl!("    best = Math.max(best, sum);", Some(4)),
                cl!("}", None),
                cl!("return best;", Some(5)),
            ],
            python: &[
                cl!("s = sum(a[:k]); best = s", Some(0)),
                cl!("for r in range(k, len(a)):", Some(1)),
                cl!("    s += a[r]", Some(2)),
                cl!("    s -= a[r - k]", Some(3)),
                cl!("    best = max(best, s)", Some(4)),
                cl!("return best", Some(5)),
            ],
        },
        TwoPointerAlgorithm::FastSlow => CodeBundle {
            rust: &[
                cl!("let (mut slow, mut fast) = (0, 0);", Some(0)),
                cl!("while fast + 1 < n {", Some(1)),
                cl!("    slow += 1;", Some(2)),
                cl!("    fast += 2;", Some(3)),
                cl!("}", None),
                cl!("return slow;", Some(4)),
            ],
            java: &[
                cl!("int slow = 0, fast = 0;", Some(0)),
                cl!("while (fast + 1 < n) {", Some(1)),
                cl!("    slow++;", Some(2)),
                cl!("    fast += 2;", Some(3)),
                cl!("}", None),
                cl!("return slow;", Some(4)),
            ],
            python: &[
                cl!("slow, fast = 0, 0", Some(0)),
                cl!("while fast + 1 < n:", Some(1)),
                cl!("    slow += 1", Some(2)),
                cl!("    fast += 2", Some(3)),
                cl!("return slow", Some(4)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Graphs & Trees (7 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn graphs_code(algo: GraphAlgorithm) -> CodeBundle {
    match algo {
        GraphAlgorithm::NumberOfIslands => CodeBundle {
            rust: &[
                cl!(
                    "let mut islands = 0; let mut vis = vec![false; r * c];",
                    Some(0),
                ),
                cl!("for i in 0..r { for j in 0..c {", Some(1)),
                cl!("    if grid[i][j] == 1 && !vis[i * c + j] {", Some(2)),
                cl!("        islands += 1; let mut st = vec![(i, j)];", Some(3)),
                cl!(
                    "        while let Some(pos) = st.pop() { push_land_neighbors(pos, &mut st); }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("}}", None),
                cl!("return islands;", Some(5)),
            ],
            java: &[
                cl!(
                    "int islands = 0; boolean[][] vis = new boolean[r][c];",
                    Some(0),
                ),
                cl!(
                    "for (int i = 0; i < r; i++) for (int j = 0; j < c; j++) {",
                    Some(1),
                ),
                cl!("    if (grid[i][j] == '1' && !vis[i][j]) {", Some(2)),
                cl!(
                    "        islands++; Deque<int[]> st = new ArrayDeque<>(); st.push(new int[]{i, j});",
                    Some(3),
                ),
                cl!(
                    "        while (!st.isEmpty()) { expand(st.pop(), vis, st); }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("}", None),
                cl!("return islands;", Some(5)),
            ],
            python: &[
                cl!("islands, vis = 0, set()", Some(0)),
                cl!("for i in range(rows):", Some(1)),
                cl!("    for j in range(cols):", Some(1)),
                cl!(
                    "        if grid[i][j] == '1' and (i, j) not in vis:",
                    Some(2),
                ),
                cl!("            islands += 1; st = [(i, j)]", Some(3)),
                cl!("            while st: expand(st.pop(), vis, st)", Some(4)),
                cl!("return islands", Some(5)),
            ],
        },
        GraphAlgorithm::CourseSchedule => CodeBundle {
            rust: &[
                cl!(
                    "let mut q: VecDeque<_> = (0..n).filter(|&v| indeg[v] == 0).collect();",
                    Some(0),
                ),
                cl!("while let Some(u) = q.pop_front() {", Some(1)),
                cl!("    order.push(u);", Some(2)),
                cl!("    for &v in &adj[u] {", Some(3)),
                cl!(
                    "        indeg[v] -= 1; if indeg[v] == 0 { q.push_back(v); }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("}", None),
                cl!("order.len() == n", Some(5)),
            ],
            java: &[
                cl!(
                    "Queue<Integer> q = new ArrayDeque<>(); addZeroIndegree(indeg, q);",
                    Some(0),
                ),
                cl!("while (!q.isEmpty()) {", Some(1)),
                cl!("    int u = q.poll(); order.add(u);", Some(2)),
                cl!("    for (int v : adj.get(u)) {", Some(3)),
                cl!("        if (--indeg[v] == 0) q.offer(v);", Some(4)),
                cl!("    }", None),
                cl!("}", None),
                cl!("return order.size() == n;", Some(5)),
            ],
            python: &[
                cl!("q = deque(v for v in range(n) if indeg[v] == 0)", Some(0)),
                cl!("while q:", Some(1)),
                cl!("    u = q.popleft(); order.append(u)", Some(2)),
                cl!("    for v in adj[u]:", Some(3)),
                cl!("        indeg[v] -= 1", Some(4)),
                cl!("        if indeg[v] == 0: q.append(v)", Some(4)),
                cl!("return len(order) == n", Some(5)),
            ],
        },
        GraphAlgorithm::WordLadder => CodeBundle {
            rust: &[
                cl!(
                    "let mut q = VecDeque::from([begin]); vis.insert(begin);",
                    Some(0),
                ),
                cl!("while let Some(w) = q.pop_front() {", Some(1)),
                cl!("    // dequeue frontier word", Some(2)),
                cl!(
                    "    if w == end { return build_path(&parent, end); }",
                    Some(3),
                ),
                cl!("    for next in neighbors(w) {", Some(4)),
                cl!(
                    "        if vis.insert(next) { parent.insert(next, w); q.push_back(next); }",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Queue<String> q = new ArrayDeque<>(List.of(begin)); vis.add(begin);",
                    Some(0),
                ),
                cl!("while (!q.isEmpty()) {", Some(1)),
                cl!("    String w = q.poll();", Some(2)),
                cl!(
                    "    if (w.equals(end)) return buildPath(parent, end);",
                    Some(3),
                ),
                cl!("    for (String next : neighbors(w)) {", Some(4)),
                cl!(
                    "        if (vis.add(next)) { parent.put(next, w); q.offer(next); }",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("q, vis = deque([begin]), {begin}", Some(0)),
                cl!("while q:", Some(1)),
                cl!("    w = q.popleft()", Some(2)),
                cl!("    if w == end: return build_path(parent, end)", Some(3)),
                cl!("    for nxt in neighbors(w):", Some(4)),
                cl!(
                    "        if nxt not in vis: vis.add(nxt); parent[nxt] = w; q.append(nxt)",
                    Some(5),
                ),
            ],
        },
        GraphAlgorithm::NetworkDelayTime => CodeBundle {
            rust: &[
                cl!("dist[src] = 0; heap.push(Reverse((0, src)));", Some(0)),
                cl!("while let Some(Reverse((d, u))) = heap.pop() {", Some(1)),
                cl!("    if d > dist[u] { continue; }", Some(2)),
                cl!("    for &(v, w) in &adj[u] {", Some(3)),
                cl!(
                    "        if d + w < dist[v] { dist[v] = d + w; heap.push(Reverse((dist[v], v))); }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("}", None),
                cl!("dist.into_iter().max()", Some(5)),
            ],
            java: &[
                cl!("dist[src] = 0; pq.offer(new int[]{0, src});", Some(0)),
                cl!("while (!pq.isEmpty()) {", Some(1)),
                cl!(
                    "    int[] cur = pq.poll(); if (cur[0] > dist[cur[1]]) continue;",
                    Some(2),
                ),
                cl!("    for (int[] e : adj.get(cur[1])) {", Some(3)),
                cl!(
                    "        if (cur[0] + e[1] < dist[e[0]]) { dist[e[0]] = cur[0] + e[1]; pq.offer(new int[]{dist[e[0]], e[0]}); }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("}", None),
                cl!("return maxDist(dist);", Some(5)),
            ],
            python: &[
                cl!("dist[src] = 0; pq = [(0, src)]", Some(0)),
                cl!("while pq:", Some(1)),
                cl!("    d, u = heapq.heappop(pq)", Some(2)),
                cl!("    if d > dist[u]: continue", Some(2)),
                cl!("    for v, w in adj[u]:", Some(3)),
                cl!(
                    "        if d + w < dist[v]: dist[v] = d + w; heapq.heappush(pq, (dist[v], v))",
                    Some(4),
                ),
                cl!("return max(dist.values())", Some(5)),
            ],
        },
        GraphAlgorithm::LowestCommonAncestor => CodeBundle {
            rust: &[
                cl!(
                    "fn lca(node: Option<&Node>, p: i32, q: i32) -> Option<i32> {",
                    Some(0),
                ),
                cl!("    let n = node?;", Some(0)),
                cl!(
                    "    if n.val == p || n.val == q { return Some(n.val); }",
                    Some(1),
                ),
                cl!("    let left = lca(n.left.as_deref(), p, q);", Some(2)),
                cl!("    let right = lca(n.right.as_deref(), p, q);", Some(2)),
                cl!(
                    "    if left.is_some() && right.is_some() { return Some(n.val); }",
                    Some(3),
                ),
                cl!("    left.or(right)", Some(4)),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "TreeNode lca(TreeNode root, TreeNode p, TreeNode q) {",
                    Some(0),
                ),
                cl!(
                    "    if (root == null || root == p || root == q) return root;",
                    Some(1),
                ),
                cl!("    TreeNode left = lca(root.left, p, q);", Some(2)),
                cl!("    TreeNode right = lca(root.right, p, q);", Some(2)),
                cl!(
                    "    if (left != null && right != null) return root;",
                    Some(3),
                ),
                cl!("    return left != null ? left : right;", Some(4)),
                cl!("}", None),
            ],
            python: &[
                cl!("def lca(root, p, q):", Some(0)),
                cl!("    if not root or root in (p, q): return root", Some(1)),
                cl!("    left = lca(root.left, p, q)", Some(2)),
                cl!("    right = lca(root.right, p, q)", Some(2)),
                cl!("    if left and right: return root", Some(3)),
                cl!("    return left or right", Some(4)),
            ],
        },
        GraphAlgorithm::RottingOranges => CodeBundle {
            rust: &[
                cl!(
                    "let (mut q, mut fresh, mut mins) = (rotten_cells, fresh_cnt, 0);",
                    Some(0),
                ),
                cl!("while !q.is_empty() && fresh > 0 {", Some(1)),
                cl!("    for _ in 0..q.len() {", Some(2)),
                cl!(
                    "        let (r, c) = q.pop_front().unwrap(); infect_neighbors(r, c, &mut q, &mut fresh);",
                    Some(3),
                ),
                cl!("    }", None),
                cl!("    mins += 1;", Some(4)),
                cl!("}", None),
                cl!("if fresh == 0 { mins } else { -1 }", Some(5)),
            ],
            java: &[
                cl!(
                    "Queue<int[]> q = seedRotten(grid); int fresh = countFresh(grid), mins = 0;",
                    Some(0),
                ),
                cl!("while (!q.isEmpty() && fresh > 0) {", Some(1)),
                cl!("    for (int sz = q.size(); sz > 0; sz--) {", Some(2)),
                cl!(
                    "        int[] cur = q.poll(); infectNeighbors(cur, q);",
                    Some(3),
                ),
                cl!("    }", None),
                cl!("    mins++;", Some(4)),
                cl!("}", None),
                cl!("return fresh == 0 ? mins : -1;", Some(5)),
            ],
            python: &[
                cl!(
                    "q, fresh, mins = deque(rotten), count_fresh(grid), 0",
                    Some(0),
                ),
                cl!("while q and fresh > 0:", Some(1)),
                cl!("    for _ in range(len(q)):", Some(2)),
                cl!(
                    "        r, c = q.popleft(); infect_neighbors(r, c, q)",
                    Some(3),
                ),
                cl!("    mins += 1", Some(4)),
                cl!("return mins if fresh == 0 else -1", Some(5)),
            ],
        },
        GraphAlgorithm::UnionFind => CodeBundle {
            rust: &[
                cl!(
                    "let mut parent: Vec<usize> = (0..n).collect(); let mut rank = vec![0; n];",
                    Some(0),
                ),
                cl!(
                    "fn find(p: &mut [usize], x: usize) -> usize { /* compress */ p[x] }",
                    Some(1),
                ),
                cl!("for (a, b) in edges {", Some(2)),
                cl!(
                    "    let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));",
                    Some(3),
                ),
                cl!("    if ra == rb { return true; } // cycle", Some(4)),
                cl!(
                    "    union_by_rank(&mut parent, &mut rank, ra, rb);",
                    Some(5),
                ),
                cl!("}", None),
            ],
            java: &[
                cl!("int[] parent = range(n), rank = new int[n];", Some(0)),
                cl!(
                    "int find(int x) { return parent[x] == x ? x : (parent[x] = find(parent[x])); }",
                    Some(1),
                ),
                cl!("for (int[] e : edges) {", Some(2)),
                cl!("    int ra = find(e[0]), rb = find(e[1]);", Some(3)),
                cl!("    if (ra == rb) return true; // cycle", Some(4)),
                cl!("    unionByRank(ra, rb);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("parent, rank = list(range(n)), [0] * n", Some(0)),
                cl!(
                    "def find(x): parent[x] = x if parent[x] == x else find(parent[x]); return parent[x]",
                    Some(1),
                ),
                cl!("for a, b in edges:", Some(2)),
                cl!("    ra, rb = find(a), find(b)", Some(3)),
                cl!("    if ra == rb: return True  # cycle", Some(4)),
                cl!("    union_by_rank(ra, rb)", Some(5)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Dynamic Programming (7 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn dp_code(algo: DpAlgorithm) -> CodeBundle {
    match algo {
        DpAlgorithm::CoinChangeBottomUp => CodeBundle {
            rust: &[
                cl!(
                    "let mut dp = vec![i32::MAX / 2; amt + 1]; dp[0] = 0;",
                    Some(0),
                ),
                cl!("for a in 1..=amt {", Some(1)),
                cl!("    for &c in coins { if c <= a {", Some(2)),
                cl!("        dp[a] = dp[a].min(dp[a - c] + 1);", Some(3)),
                cl!("    }}", None),
                cl!("    // dp[a] finalized", Some(4)),
                cl!("}", None),
                cl!("dp[amt]", Some(5)),
            ],
            java: &[
                cl!(
                    "int[] dp = new int[amt + 1]; Arrays.fill(dp, amt + 1); dp[0] = 0;",
                    Some(0),
                ),
                cl!("for (int a = 1; a <= amt; a++) {", Some(1)),
                cl!("    for (int c : coins) if (c <= a)", Some(2)),
                cl!("        dp[a] = Math.min(dp[a], dp[a - c] + 1);", Some(3)),
                cl!("    // dp[a] finalized", Some(4)),
                cl!("}", None),
                cl!("return dp[amt] > amt ? -1 : dp[amt];", Some(5)),
            ],
            python: &[
                cl!("dp = [0] + [float('inf')] * amt", Some(0)),
                cl!("for a in range(1, amt + 1):", Some(1)),
                cl!("    for c in coins:", Some(2)),
                cl!(
                    "        if c <= a: dp[a] = min(dp[a], dp[a - c] + 1)",
                    Some(3),
                ),
                cl!("    # dp[a] finalized", Some(4)),
                cl!("return dp[amt] if dp[amt] != float('inf') else -1", Some(5)),
            ],
        },
        DpAlgorithm::CoinChangeTopDown => CodeBundle {
            rust: &[
                cl!(
                    "fn solve(amt: usize, coins: &[usize], memo: &mut [Option<i32>]) -> i32 {",
                    Some(1),
                ),
                cl!("    if amt == 0 { return 0; }", Some(0)),
                cl!("    if let Some(v) = memo[amt] { return v; }", Some(2)),
                cl!(
                    "    let best = coins.iter().filter(|&&c| c <= amt).map(|&c| solve(amt - c, coins, memo) + 1).min().unwrap_or(INF);",
                    Some(3),
                ),
                cl!("    memo[amt] = Some(best); best", Some(4)),
                cl!("}", None),
            ],
            java: &[
                cl!("int solve(int amt, int[] coins, Integer[] memo) {", Some(1)),
                cl!("    if (amt == 0) return 0;", Some(0)),
                cl!("    if (memo[amt] != null) return memo[amt];", Some(2)),
                cl!(
                    "    int best = INF; for (int c : coins) if (c <= amt) best = Math.min(best, solve(amt - c, coins, memo) + 1);",
                    Some(3),
                ),
                cl!("    return memo[amt] = best;", Some(4)),
                cl!("}", None),
            ],
            python: &[
                cl!("def solve(amt):", Some(1)),
                cl!("    if amt == 0: return 0", Some(0)),
                cl!("    if amt in memo: return memo[amt]", Some(2)),
                cl!(
                    "    best = min((solve(amt - c) + 1 for c in coins if c <= amt), default=inf)",
                    Some(3),
                ),
                cl!("    memo[amt] = best; return best", Some(4)),
            ],
        },
        DpAlgorithm::LongestIncreasingSubsequence => CodeBundle {
            rust: &[
                cl!("let mut dp = vec![1; a.len()];", Some(0)),
                cl!("for i in 1..a.len() {", Some(1)),
                cl!("    for j in 0..i { if a[j] < a[i] {", Some(2)),
                cl!("        dp[i] = dp[i].max(dp[j] + 1);", Some(3)),
                cl!("    }}", None),
                cl!("}", None),
                cl!("dp.into_iter().max().unwrap_or(0)", Some(4)),
            ],
            java: &[
                cl!("int[] dp = new int[a.length]; Arrays.fill(dp, 1);", Some(0)),
                cl!("for (int i = 1; i < a.length; i++) {", Some(1)),
                cl!("    for (int j = 0; j < i; j++) if (a[j] < a[i])", Some(2)),
                cl!("        dp[i] = Math.max(dp[i], dp[j] + 1);", Some(3)),
                cl!("}", None),
                cl!("return Arrays.stream(dp).max().orElse(0);", Some(4)),
            ],
            python: &[
                cl!("dp = [1] * len(a)", Some(0)),
                cl!("for i in range(1, len(a)):", Some(1)),
                cl!("    for j in range(i):", Some(2)),
                cl!(
                    "        if a[j] < a[i]: dp[i] = max(dp[i], dp[j] + 1)",
                    Some(3),
                ),
                cl!("return max(dp, default=0)", Some(4)),
            ],
        },
        DpAlgorithm::LongestCommonSubsequence => CodeBundle {
            rust: &[
                cl!("let mut dp = vec![vec![0; n + 1]; m + 1];", Some(0)),
                cl!("for i in 1..=m { for j in 1..=n {", Some(1)),
                cl!(
                    "    dp[i][j] = if a[i - 1] == b[j - 1] { dp[i - 1][j - 1] + 1 }",
                    Some(2),
                ),
                cl!(
                    "               else { dp[i - 1][j].max(dp[i][j - 1]) };",
                    Some(3),
                ),
                cl!("}}", None),
                cl!("dp[m][n]", Some(4)),
            ],
            java: &[
                cl!("int[][] dp = new int[m + 1][n + 1];", Some(0)),
                cl!(
                    "for (int i = 1; i <= m; i++) for (int j = 1; j <= n; j++) {",
                    Some(1),
                ),
                cl!(
                    "    if (a.charAt(i - 1) == b.charAt(j - 1)) dp[i][j] = dp[i - 1][j - 1] + 1;",
                    Some(2),
                ),
                cl!(
                    "    else dp[i][j] = Math.max(dp[i - 1][j], dp[i][j - 1]);",
                    Some(3),
                ),
                cl!("}", None),
                cl!("return dp[m][n];", Some(4)),
            ],
            python: &[
                cl!("dp = [[0] * (n + 1) for _ in range(m + 1)]", Some(0)),
                cl!("for i in range(1, m + 1):", Some(1)),
                cl!("    for j in range(1, n + 1):", Some(1)),
                cl!(
                    "        if a[i - 1] == b[j - 1]: dp[i][j] = dp[i - 1][j - 1] + 1",
                    Some(2),
                ),
                cl!(
                    "        else: dp[i][j] = max(dp[i - 1][j], dp[i][j - 1])",
                    Some(3),
                ),
                cl!("return dp[m][n]", Some(4)),
            ],
        },
        DpAlgorithm::EditDistance => CodeBundle {
            rust: &[
                cl!("let mut dp = seed_borders(m, n);", Some(0)),
                cl!("for i in 1..=m { for j in 1..=n {", Some(1)),
                cl!("    let cost = usize::from(a[i - 1] != b[j - 1]);", Some(2)),
                cl!(
                    "    dp[i][j] = (dp[i - 1][j - 1] + cost).min(dp[i - 1][j] + 1).min(dp[i][j - 1] + 1);",
                    Some(3),
                ),
                cl!("}}", None),
                cl!("dp[m][n]", Some(4)),
            ],
            java: &[
                cl!("int[][] dp = seedBorders(m, n);", Some(0)),
                cl!(
                    "for (int i = 1; i <= m; i++) for (int j = 1; j <= n; j++) {",
                    Some(1),
                ),
                cl!(
                    "    int cost = a.charAt(i - 1) == b.charAt(j - 1) ? 0 : 1;",
                    Some(2),
                ),
                cl!(
                    "    dp[i][j] = Math.min(dp[i - 1][j - 1] + cost, Math.min(dp[i - 1][j], dp[i][j - 1]) + 1);",
                    Some(3),
                ),
                cl!("}", None),
                cl!("return dp[m][n];", Some(4)),
            ],
            python: &[
                cl!(
                    "dp = [[i if j == 0 else j if i == 0 else 0 for j in range(n + 1)] for i in range(m + 1)]",
                    Some(0),
                ),
                cl!("for i in range(1, m + 1):", Some(1)),
                cl!("    for j in range(1, n + 1):", Some(1)),
                cl!("        cost = 0 if a[i - 1] == b[j - 1] else 1", Some(2)),
                cl!(
                    "        dp[i][j] = min(dp[i - 1][j - 1] + cost, dp[i - 1][j] + 1, dp[i][j - 1] + 1)",
                    Some(3),
                ),
                cl!("return dp[m][n]", Some(4)),
            ],
        },
        DpAlgorithm::PartitionEqualSubsetSum => CodeBundle {
            rust: &[
                cl!(
                    "let target = total / 2; let mut dp = vec![vec![false; target + 1]; n + 1]; dp[0][0] = true;",
                    Some(0),
                ),
                cl!("for (r, &w) in nums.iter().enumerate() {", Some(1)),
                cl!("    for c in 0..=target {", Some(2)),
                cl!(
                    "        dp[r + 1][c] = dp[r][c] || (w <= c && dp[r][c - w]);",
                    Some(3),
                ),
                cl!("    }", None),
                cl!("}", None),
                cl!("dp[n][target]", Some(4)),
            ],
            java: &[
                cl!(
                    "int target = total / 2; boolean[][] dp = new boolean[n + 1][target + 1]; dp[0][0] = true;",
                    Some(0),
                ),
                cl!("for (int r = 0; r < n; r++) {", Some(1)),
                cl!("    for (int c = 0; c <= target; c++)", Some(2)),
                cl!(
                    "        dp[r + 1][c] = dp[r][c] || (nums[r] <= c && dp[r][c - nums[r]]);",
                    Some(3),
                ),
                cl!("}", None),
                cl!("return dp[n][target];", Some(4)),
            ],
            python: &[
                cl!(
                    "target = total // 2; dp = [[False] * (target + 1) for _ in range(n + 1)]; dp[0][0] = True",
                    Some(0),
                ),
                cl!("for r, w in enumerate(nums):", Some(1)),
                cl!("    for c in range(target + 1):", Some(2)),
                cl!(
                    "        dp[r + 1][c] = dp[r][c] or (w <= c and dp[r][c - w])",
                    Some(3),
                ),
                cl!("return dp[n][target]", Some(4)),
            ],
        },
        DpAlgorithm::Knapsack01 => CodeBundle {
            rust: &[
                cl!("let mut dp = vec![vec![0; cap + 1]; n + 1];", Some(0)),
                cl!("for r in 1..=n { for c in 0..=cap {", Some(1)),
                cl!("    let skip = dp[r - 1][c];", Some(2)),
                cl!(
                    "    let take = if w[r - 1] <= c { v[r - 1] + dp[r - 1][c - w[r - 1]] } else { 0 };",
                    Some(3),
                ),
                cl!("    dp[r][c] = skip.max(take);", Some(4)),
                cl!("}}", None),
                cl!("dp[n][cap]", Some(5)),
            ],
            java: &[
                cl!("int[][] dp = new int[n + 1][cap + 1];", Some(0)),
                cl!(
                    "for (int r = 1; r <= n; r++) for (int c = 0; c <= cap; c++) {",
                    Some(1),
                ),
                cl!("    int skip = dp[r - 1][c];", Some(2)),
                cl!(
                    "    int take = w[r - 1] <= c ? v[r - 1] + dp[r - 1][c - w[r - 1]] : 0;",
                    Some(3),
                ),
                cl!("    dp[r][c] = Math.max(skip, take);", Some(4)),
                cl!("}", None),
                cl!("return dp[n][cap];", Some(5)),
            ],
            python: &[
                cl!("dp = [[0] * (cap + 1) for _ in range(n + 1)]", Some(0)),
                cl!("for r in range(1, n + 1):", Some(1)),
                cl!("    for c in range(cap + 1):", Some(1)),
                cl!("        skip = dp[r - 1][c]", Some(2)),
                cl!(
                    "        take = v[r - 1] + dp[r - 1][c - w[r - 1]] if w[r - 1] <= c else 0",
                    Some(3),
                ),
                cl!("        dp[r][c] = max(skip, take)", Some(4)),
                cl!("return dp[n][cap]", Some(5)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Binary Search (4 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn binary_search_code(algo: BinarySearchAlgorithm) -> CodeBundle {
    match algo {
        BinarySearchAlgorithm::Classic => CodeBundle {
            rust: &[
                cl!(
                    "let (mut lo, mut hi) = (0isize, a.len() as isize - 1);",
                    Some(0),
                ),
                cl!("while lo <= hi {", Some(1)),
                cl!("    let mid = lo + (hi - lo) / 2;", Some(2)),
                cl!(
                    "    if a[mid as usize] == target { return Some(mid as usize); }",
                    Some(3),
                ),
                cl!("    if a[mid as usize] < target { lo = mid + 1; }", Some(4)),
                cl!("    else { hi = mid - 1; }", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("int lo = 0, hi = a.length - 1;", Some(0)),
                cl!("while (lo <= hi) {", Some(1)),
                cl!("    int mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if (a[mid] == target) return mid;", Some(3)),
                cl!("    if (a[mid] < target) lo = mid + 1;", Some(4)),
                cl!("    else hi = mid - 1;", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("lo, hi = 0, len(a) - 1", Some(0)),
                cl!("while lo <= hi:", Some(1)),
                cl!("    mid = lo + (hi - lo) // 2", Some(2)),
                cl!("    if a[mid] == target: return mid", Some(3)),
                cl!("    if a[mid] < target: lo = mid + 1", Some(4)),
                cl!("    else: hi = mid - 1", Some(5)),
            ],
        },
        BinarySearchAlgorithm::LowerBound => CodeBundle {
            rust: &[
                cl!("let (mut lo, mut hi) = (0, a.len());", Some(0)),
                cl!("while lo < hi {", Some(1)),
                cl!("    let mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if a[mid] < target { lo = mid + 1; }", Some(3)),
                cl!("    else { hi = mid; }", Some(4)),
                cl!("}", None),
                cl!("lo", Some(5)),
            ],
            java: &[
                cl!("int lo = 0, hi = a.length;", Some(0)),
                cl!("while (lo < hi) {", Some(1)),
                cl!("    int mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if (a[mid] < target) lo = mid + 1;", Some(3)),
                cl!("    else hi = mid;", Some(4)),
                cl!("}", None),
                cl!("return lo;", Some(5)),
            ],
            python: &[
                cl!("lo, hi = 0, len(a)", Some(0)),
                cl!("while lo < hi:", Some(1)),
                cl!("    mid = lo + (hi - lo) // 2", Some(2)),
                cl!("    if a[mid] < target: lo = mid + 1", Some(3)),
                cl!("    else: hi = mid", Some(4)),
                cl!("return lo", Some(5)),
            ],
        },
        BinarySearchAlgorithm::Rotated => CodeBundle {
            rust: &[
                cl!(
                    "let (mut lo, mut hi) = (0isize, a.len() as isize - 1);",
                    Some(0),
                ),
                cl!("while lo <= hi {", Some(1)),
                cl!("    let mid = lo + (hi - lo) / 2;", Some(2)),
                cl!(
                    "    if a[mid as usize] == target { return Some(mid as usize); }",
                    Some(3),
                ),
                cl!(
                    "    if a[lo as usize] <= a[mid as usize] { narrow_left(); }",
                    Some(4),
                ),
                cl!("    else { narrow_right(); }", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("int lo = 0, hi = a.length - 1;", Some(0)),
                cl!("while (lo <= hi) {", Some(1)),
                cl!("    int mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if (a[mid] == target) return mid;", Some(3)),
                cl!("    if (a[lo] <= a[mid]) narrowLeft();", Some(4)),
                cl!("    else narrowRight();", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("lo, hi = 0, len(a) - 1", Some(0)),
                cl!("while lo <= hi:", Some(1)),
                cl!("    mid = lo + (hi - lo) // 2", Some(2)),
                cl!("    if a[mid] == target: return mid", Some(3)),
                cl!("    if a[lo] <= a[mid]: narrow_left()", Some(4)),
                cl!("    else: narrow_right()", Some(5)),
            ],
        },
        BinarySearchAlgorithm::SearchOnAnswer => CodeBundle {
            rust: &[
                cl!(
                    "let (mut lo, mut hi) = (1, *piles.iter().max().unwrap_or(&1));",
                    Some(0),
                ),
                cl!("while lo < hi {", Some(1)),
                cl!("    let mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if hours_needed(piles, mid) <= h {", Some(3)),
                cl!("        hi = mid;", Some(4)),
                cl!("    } else { lo = mid + 1; }", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "int lo = 1, hi = Arrays.stream(piles).max().orElse(1);",
                    Some(0),
                ),
                cl!("while (lo < hi) {", Some(1)),
                cl!("    int mid = lo + (hi - lo) / 2;", Some(2)),
                cl!("    if (hoursNeeded(piles, mid) <= h)", Some(3)),
                cl!("        hi = mid;", Some(4)),
                cl!("    else lo = mid + 1;", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("lo, hi = 1, max(piles)", Some(0)),
                cl!("while lo < hi:", Some(1)),
                cl!("    mid = lo + (hi - lo) // 2", Some(2)),
                cl!(
                    "    if sum((p + mid - 1) // mid for p in piles) <= h:",
                    Some(3),
                ),
                cl!("        hi = mid", Some(4)),
                cl!("    else: lo = mid + 1", Some(5)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Heaps / Priority Queues (3 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn heaps_code(algo: HeapAlgorithm) -> CodeBundle {
    match algo {
        HeapAlgorithm::MinHeapOps => CodeBundle {
            rust: &[
                cl!("h.push(x); let mut i = h.len() - 1;", Some(0)),
                cl!("while i > 0 && h[i] < h[(i - 1) / 2] {", Some(1)),
                cl!("    h.swap(i, (i - 1) / 2); i = (i - 1) / 2;", Some(2)),
                cl!("}", None),
                cl!("let min = h.swap_remove(0);", Some(3)),
                cl!("let smallest = min_child(&h, i);", Some(4)),
                cl!("if h[smallest] < h[i] { h.swap(i, smallest); }", Some(5)),
            ],
            java: &[
                cl!("h.add(x); int i = h.size() - 1;", Some(0)),
                cl!("while (i > 0 && h.get(i) < h.get((i - 1) / 2)) {", Some(1)),
                cl!(
                    "    Collections.swap(h, i, (i - 1) / 2); i = (i - 1) / 2;",
                    Some(2),
                ),
                cl!("}", None),
                cl!("int min = popAndMoveLast(h);", Some(3)),
                cl!("int smallest = minChild(h, i);", Some(4)),
                cl!(
                    "if (h.get(smallest) < h.get(i)) Collections.swap(h, i, smallest);",
                    Some(5),
                ),
            ],
            python: &[
                cl!("h.append(x); i = len(h) - 1", Some(0)),
                cl!("while i > 0 and h[i] < h[(i - 1) // 2]:", Some(1)),
                cl!(
                    "    h[i], h[(i - 1) // 2] = h[(i - 1) // 2], h[i]; i = (i - 1) // 2",
                    Some(2),
                ),
                cl!("min_val = h[0]; h[0] = h.pop()", Some(3)),
                cl!("smallest = min_child(h, i)", Some(4)),
                cl!(
                    "if h[smallest] < h[i]: h[i], h[smallest] = h[smallest], h[i]",
                    Some(5),
                ),
            ],
        },
        HeapAlgorithm::TopK => CodeBundle {
            rust: &[
                cl!("let mut pq = BinaryHeap::new();", Some(0)),
                cl!("for x in stream {", Some(1)),
                cl!("    pq.push(Reverse(x));", Some(2)),
                cl!("    if pq.len() > k {", Some(3)),
                cl!("        pq.pop();", Some(4)),
                cl!("    }", None),
                cl!("}", None),
                cl!("pq.into_sorted_vec()", Some(5)),
            ],
            java: &[
                cl!(
                    "PriorityQueue<Integer> pq = new PriorityQueue<>();",
                    Some(0),
                ),
                cl!("for (int x : stream) {", Some(1)),
                cl!("    pq.offer(x);", Some(2)),
                cl!("    if (pq.size() > k)", Some(3)),
                cl!("        pq.poll();", Some(4)),
                cl!("}", None),
                cl!("return sorted(pq);", Some(5)),
            ],
            python: &[
                cl!("pq = []", Some(0)),
                cl!("for x in stream:", Some(1)),
                cl!("    heapq.heappush(pq, x)", Some(2)),
                cl!("    if len(pq) > k:", Some(3)),
                cl!("        heapq.heappop(pq)", Some(4)),
                cl!("return sorted(pq)", Some(5)),
            ],
        },
        HeapAlgorithm::MergeKLists => CodeBundle {
            rust: &[
                cl!(
                    "for (id, list) in lists.iter().enumerate() { push_head(&mut pq, id, list); }",
                    Some(0),
                ),
                cl!("let mut out = Vec::new();", Some(1)),
                cl!(
                    "while let Some(Reverse((val, id, idx))) = pq.pop() {",
                    Some(2),
                ),
                cl!("    // popped minimum head", Some(3)),
                cl!("    out.push(val);", Some(4)),
                cl!(
                    "    if let Some(&nxt) = lists[id].get(idx + 1) { pq.push(Reverse((nxt, id, idx + 1))); }",
                    Some(5),
                ),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "for (int id = 0; id < lists.length; id++) pushHead(pq, id, lists[id]);",
                    Some(0),
                ),
                cl!("List<Integer> out = new ArrayList<>();", Some(1)),
                cl!("while (!pq.isEmpty()) {", Some(2)),
                cl!("    int[] cur = pq.poll();", Some(3)),
                cl!("    out.add(cur[0]);", Some(4)),
                cl!(
                    "    if (cur[2] + 1 < lists[cur[1]].length) pq.offer(next(cur));",
                    Some(5),
                ),
                cl!("}", None),
            ],
            python: &[
                cl!(
                    "pq = [(lst[0], id, 0) for id, lst in enumerate(lists) if lst]; heapq.heapify(pq)",
                    Some(0),
                ),
                cl!("out = []", Some(1)),
                cl!("while pq:", Some(2)),
                cl!("    val, lid, idx = heapq.heappop(pq)", Some(3)),
                cl!("    out.append(val)", Some(4)),
                cl!(
                    "    if idx + 1 < len(lists[lid]): heapq.heappush(pq, (lists[lid][idx + 1], lid, idx + 1))",
                    Some(5),
                ),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Monotonic Stack (2 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn monotonic_stack_code(algo: MonotonicStackAlgorithm) -> CodeBundle {
    match algo {
        MonotonicStackAlgorithm::DailyTemperatures => CodeBundle {
            rust: &[
                cl!(
                    "let (mut st, mut ans) = (Vec::new(), vec![0; t.len()]);",
                    Some(0),
                ),
                cl!("for (i, &temp) in t.iter().enumerate() {", Some(1)),
                cl!(
                    "    while let Some(&p) = st.last() { if temp > t[p] {",
                    Some(2),
                ),
                cl!("        st.pop();", Some(3)),
                cl!("        ans[p] = i - p;", Some(4)),
                cl!("    } else { break; } }", None),
                cl!("    st.push(i);", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Deque<Integer> st = new ArrayDeque<>(); int[] ans = new int[t.length];",
                    Some(0),
                ),
                cl!("for (int i = 0; i < t.length; i++) {", Some(1)),
                cl!(
                    "    while (!st.isEmpty() && t[i] > t[st.peek()]) {",
                    Some(2),
                ),
                cl!("        int p = st.pop();", Some(3)),
                cl!("        ans[p] = i - p;", Some(4)),
                cl!("    }", None),
                cl!("    st.push(i);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("st, ans = [], [0] * len(t)", Some(0)),
                cl!("for i, temp in enumerate(t):", Some(1)),
                cl!("    while st and temp > t[st[-1]]:", Some(2)),
                cl!("        p = st.pop()", Some(3)),
                cl!("        ans[p] = i - p", Some(4)),
                cl!("    st.append(i)", Some(5)),
            ],
        },
        MonotonicStackAlgorithm::LargestHistogram => CodeBundle {
            rust: &[
                cl!("let (mut st, mut best) = (Vec::new(), 0i64);", Some(0)),
                cl!("for i in 0..=h.len() {", Some(1)),
                cl!("    let cur = if i < h.len() { h[i] } else { 0 };", Some(1)),
                cl!(
                    "    while let Some(&top) = st.last() { if cur < h[top] {",
                    Some(2),
                ),
                cl!(
                    "        let height = h[st.pop().unwrap_or(0)] as i64;",
                    Some(3),
                ),
                cl!(
                    "        let w = st.last().map_or(i, |&l| i - l - 1) as i64;",
                    Some(4),
                ),
                cl!("        best = best.max(height * w);", Some(5)),
                cl!("    } else { break; } }", None),
                cl!("    st.push(i);", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Deque<Integer> st = new ArrayDeque<>(); long best = 0;",
                    Some(0),
                ),
                cl!("for (int i = 0; i <= h.length; i++) {", Some(1)),
                cl!("    int cur = i < h.length ? h[i] : 0;", Some(1)),
                cl!("    while (!st.isEmpty() && cur < h[st.peek()]) {", Some(2)),
                cl!("        long height = h[st.pop()];", Some(3)),
                cl!(
                    "        long w = st.isEmpty() ? i : i - st.peek() - 1;",
                    Some(4),
                ),
                cl!("        best = Math.max(best, height * w);", Some(5)),
                cl!("    }", None),
                cl!("    st.push(i);", None),
                cl!("}", None),
            ],
            python: &[
                cl!("st, best = [], 0", Some(0)),
                cl!("for i in range(len(h) + 1):", Some(1)),
                cl!("    cur = h[i] if i < len(h) else 0", Some(1)),
                cl!("    while st and cur < h[st[-1]]:", Some(2)),
                cl!("        height = h[st.pop()]", Some(3)),
                cl!("        w = i if not st else i - st[-1] - 1", Some(4)),
                cl!("        best = max(best, height * w)", Some(5)),
                cl!("    st.append(i)", None),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Backtracking (3 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn backtracking_code(algo: BacktrackingAlgorithm) -> CodeBundle {
    match algo {
        BacktrackingAlgorithm::Subsets => CodeBundle {
            rust: &[
                cl!(
                    "fn dfs(nums: &[i32], start: usize, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>) {",
                    Some(0),
                ),
                cl!("    res.push(path.clone());", Some(1)),
                cl!("    for i in start..nums.len() {", Some(2)),
                cl!("        path.push(nums[i]);", Some(3)),
                cl!("        dfs(nums, i + 1, path, res);", Some(4)),
                cl!("        path.pop();", Some(5)),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "void dfs(int[] nums, int start, List<Integer> path, List<List<Integer>> res) {",
                    Some(0),
                ),
                cl!("    res.add(new ArrayList<>(path));", Some(1)),
                cl!("    for (int i = start; i < nums.length; i++) {", Some(2)),
                cl!("        path.add(nums[i]);", Some(3)),
                cl!("        dfs(nums, i + 1, path, res);", Some(4)),
                cl!("        path.remove(path.size() - 1);", Some(5)),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("def dfs(start, path):", Some(0)),
                cl!("    res.append(path.copy())", Some(1)),
                cl!("    for i in range(start, len(nums)):", Some(2)),
                cl!("        path.append(nums[i])", Some(3)),
                cl!("        dfs(i + 1, path)", Some(4)),
                cl!("        path.pop()", Some(5)),
            ],
        },
        BacktrackingAlgorithm::Permutations => CodeBundle {
            rust: &[
                cl!(
                    "fn dfs(nums: &[i32], used: &mut [bool], path: &mut Vec<i32>) {",
                    Some(0),
                ),
                cl!(
                    "    if path.len() == nums.len() { res.push(path.clone()); return; }",
                    Some(1),
                ),
                cl!("    for i in 0..nums.len() {", Some(2)),
                cl!("        if used[i] { continue; }", Some(3)),
                cl!("        used[i] = true; path.push(nums[i]);", Some(4)),
                cl!(
                    "        dfs(nums, used, path); path.pop(); used[i] = false;",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "void dfs(int[] nums, boolean[] used, List<Integer> path) {",
                    Some(0),
                ),
                cl!(
                    "    if (path.size() == nums.length) { res.add(new ArrayList<>(path)); return; }",
                    Some(1),
                ),
                cl!("    for (int i = 0; i < nums.length; i++) {", Some(2)),
                cl!("        if (used[i]) continue;", Some(3)),
                cl!("        used[i] = true; path.add(nums[i]);", Some(4)),
                cl!(
                    "        dfs(nums, used, path); path.remove(path.size() - 1); used[i] = false;",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("def dfs(path, used):", Some(0)),
                cl!(
                    "    if len(path) == len(nums): res.append(path.copy()); return",
                    Some(1),
                ),
                cl!("    for i in range(len(nums)):", Some(2)),
                cl!("        if used[i]: continue", Some(3)),
                cl!("        used[i] = True; path.append(nums[i])", Some(4)),
                cl!(
                    "        dfs(path, used); path.pop(); used[i] = False",
                    Some(5),
                ),
            ],
        },
        BacktrackingAlgorithm::CombinationSum => CodeBundle {
            rust: &[
                cl!(
                    "fn dfs(c: &[i32], start: usize, rem: i32, path: &mut Vec<i32>) {",
                    Some(0),
                ),
                cl!(
                    "    if rem == 0 { res.push(path.clone()); return; }",
                    Some(1),
                ),
                cl!("    if rem < 0 { return; }", Some(2)),
                cl!("    for i in start..c.len() {", Some(3)),
                cl!("        path.push(c[i]);", Some(4)),
                cl!("        dfs(c, i, rem - c[i], path); path.pop();", Some(5)),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "void dfs(int[] c, int start, int rem, List<Integer> path) {",
                    Some(0),
                ),
                cl!(
                    "    if (rem == 0) { res.add(new ArrayList<>(path)); return; }",
                    Some(1),
                ),
                cl!("    if (rem < 0) return;", Some(2)),
                cl!("    for (int i = start; i < c.length; i++) {", Some(3)),
                cl!("        path.add(c[i]);", Some(4)),
                cl!(
                    "        dfs(c, i, rem - c[i], path); path.remove(path.size() - 1);",
                    Some(5),
                ),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("def dfs(start, rem, path):", Some(0)),
                cl!("    if rem == 0: res.append(path.copy()); return", Some(1)),
                cl!("    if rem < 0: return", Some(2)),
                cl!("    for i in range(start, len(c)):", Some(3)),
                cl!("        path.append(c[i])", Some(4)),
                cl!("        dfs(i, rem - c[i], path); path.pop()", Some(5)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Intervals & Greedy (3 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn intervals_code(algo: IntervalAlgorithm) -> CodeBundle {
    match algo {
        IntervalAlgorithm::MergeIntervals => CodeBundle {
            rust: &[
                cl!("intervals.sort_unstable();", Some(0)),
                cl!(
                    "let mut merged: Vec<(i32, i32)> = vec![intervals[0]];",
                    Some(1),
                ),
                cl!("for (s, e) in intervals[1..].iter().copied() {", Some(2)),
                cl!("    if let Some(last) = merged.last_mut() {", Some(3)),
                cl!(
                    "        if s <= last.1 { last.1 = last.1.max(e); continue; }",
                    Some(4),
                ),
                cl!("    }", None),
                cl!("    merged.push((s, e));", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!(
                    "Arrays.sort(iv, Comparator.comparingInt(a -> a[0]));",
                    Some(0),
                ),
                cl!(
                    "List<int[]> merged = new ArrayList<>(); merged.add(iv[0]);",
                    Some(1),
                ),
                cl!("for (int i = 1; i < iv.length; i++) {", Some(2)),
                cl!("    int[] last = merged.get(merged.size() - 1);", Some(3)),
                cl!(
                    "    if (iv[i][0] <= last[1]) last[1] = Math.max(last[1], iv[i][1]);",
                    Some(4),
                ),
                cl!("    else merged.add(iv[i]);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!("intervals.sort()", Some(0)),
                cl!("merged = [intervals[0]]", Some(1)),
                cl!("for s, e in intervals[1:]:", Some(2)),
                cl!("    if s <= merged[-1][1]:", Some(3)),
                cl!("        merged[-1][1] = max(merged[-1][1], e)", Some(4)),
                cl!("    else: merged.append([s, e])", Some(5)),
            ],
        },
        IntervalAlgorithm::MeetingRooms => CodeBundle {
            rust: &[
                cl!(
                    "let mut events = Vec::new(); for (s, e) in iv { events.push((s, 1)); events.push((e, -1)); }",
                    Some(0),
                ),
                cl!("events.sort_unstable();", Some(1)),
                cl!("let (mut active, mut peak) = (0, 0);", Some(2)),
                cl!("for (_, d) in events {", Some(3)),
                cl!("    active += d;", Some(4)),
                cl!("    peak = peak.max(active);", Some(5)),
                cl!("}", None),
            ],
            java: &[
                cl!("List<int[]> ev = buildEvents(intervals);", Some(0)),
                cl!(
                    "ev.sort((a, b) -> a[0] != b[0] ? a[0] - b[0] : a[1] - b[1]);",
                    Some(1),
                ),
                cl!("int active = 0, peak = 0;", Some(2)),
                cl!("for (int[] e : ev) {", Some(3)),
                cl!("    active += e[1];", Some(4)),
                cl!("    peak = Math.max(peak, active);", Some(5)),
                cl!("}", None),
            ],
            python: &[
                cl!(
                    "events = [e for s, end in intervals for e in ((s, 1), (end, -1))]",
                    Some(0),
                ),
                cl!("events.sort()", Some(1)),
                cl!("active = peak = 0", Some(2)),
                cl!("for _, delta in events:", Some(3)),
                cl!("    active += delta", Some(4)),
                cl!("    peak = max(peak, active)", Some(5)),
            ],
        },
        IntervalAlgorithm::JumpGame => CodeBundle {
            rust: &[
                cl!("let mut farthest = 0;", Some(0)),
                cl!("for (i, &jump) in nums.iter().enumerate() {", Some(1)),
                cl!("    if i > farthest { return false; }", Some(2)),
                cl!("    farthest = farthest.max(i + jump);", Some(3)),
                cl!(
                    "    if farthest >= nums.len() - 1 { return true; }",
                    Some(4),
                ),
                cl!("}", None),
                cl!("true", Some(5)),
            ],
            java: &[
                cl!("int farthest = 0;", Some(0)),
                cl!("for (int i = 0; i < nums.length; i++) {", Some(1)),
                cl!("    if (i > farthest) return false;", Some(2)),
                cl!("    farthest = Math.max(farthest, i + nums[i]);", Some(3)),
                cl!("    if (farthest >= nums.length - 1) return true;", Some(4)),
                cl!("}", None),
                cl!("return true;", Some(5)),
            ],
            python: &[
                cl!("farthest = 0", Some(0)),
                cl!("for i, jump in enumerate(nums):", Some(1)),
                cl!("    if i > farthest: return False", Some(2)),
                cl!("    farthest = max(farthest, i + jump)", Some(3)),
                cl!("    if farthest >= len(nums) - 1: return True", Some(4)),
                cl!("return True", Some(5)),
            ],
        },
    }
}

// ---------------------------------------------------------------------------
// Linked Lists & LRU Cache (3 algorithms)
// ---------------------------------------------------------------------------

#[must_use]
pub const fn linked_lists_code(algo: LinkedListAlgorithm) -> CodeBundle {
    match algo {
        LinkedListAlgorithm::ReverseList => CodeBundle {
            rust: &[
                cl!("let (mut prev, mut curr) = (None, head);", Some(0)),
                cl!("while let Some(mut node) = curr {", Some(1)),
                cl!("    let next = node.next.take();", Some(2)),
                cl!("    node.next = prev;", Some(3)),
                cl!("    prev = Some(node); curr = next;", Some(4)),
                cl!("}", None),
                cl!("prev", Some(5)),
            ],
            java: &[
                cl!("ListNode prev = null, curr = head;", Some(0)),
                cl!("while (curr != null) {", Some(1)),
                cl!("    ListNode next = curr.next;", Some(2)),
                cl!("    curr.next = prev;", Some(3)),
                cl!("    prev = curr; curr = next;", Some(4)),
                cl!("}", None),
                cl!("return prev;", Some(5)),
            ],
            python: &[
                cl!("prev, curr = None, head", Some(0)),
                cl!("while curr:", Some(1)),
                cl!("    nxt = curr.next", Some(2)),
                cl!("    curr.next = prev", Some(3)),
                cl!("    prev, curr = curr, nxt", Some(4)),
                cl!("return prev", Some(5)),
            ],
        },
        LinkedListAlgorithm::CycleDetect => CodeBundle {
            rust: &[
                cl!("let (mut slow, mut fast) = (head, head);", Some(0)),
                cl!(
                    "while let (Some(f1), Some(f2)) = (fast, fast.and_then(|n| n.next)) {",
                    Some(1),
                ),
                cl!("    slow = next(slow); fast = next(next(fast));", Some(2)),
                cl!("    if slow == fast { break; }", Some(3)),
                cl!("}", None),
                cl!("let mut p = head;", Some(4)),
                cl!(
                    "while p != slow { p = next(p); slow = next(slow); }",
                    Some(5),
                ),
            ],
            java: &[
                cl!("ListNode slow = head, fast = head;", Some(0)),
                cl!("while (fast != null && fast.next != null) {", Some(1)),
                cl!("    slow = slow.next; fast = fast.next.next;", Some(2)),
                cl!("    if (slow == fast) break;", Some(3)),
                cl!("}", None),
                cl!("ListNode p = head;", Some(4)),
                cl!(
                    "while (p != slow) { p = p.next; slow = slow.next; }",
                    Some(5),
                ),
            ],
            python: &[
                cl!("slow = fast = head", Some(0)),
                cl!("while fast and fast.next:", Some(1)),
                cl!("    slow, fast = slow.next, fast.next.next", Some(2)),
                cl!("    if slow == fast: break", Some(3)),
                cl!("p = head", Some(4)),
                cl!("while p != slow: p, slow = p.next, slow.next", Some(5)),
            ],
        },
        LinkedListAlgorithm::LruCache => CodeBundle {
            rust: &[
                cl!(
                    "fn get(&mut self, k: i32) -> i32 { move_to_head(k) }",
                    Some(0),
                ),
                cl!("fn put(&mut self, k: i32, v: i32) {", Some(1)),
                cl!(
                    "    if self.map.contains_key(&k) { update_and_move_head(k, v); }",
                    Some(2),
                ),
                cl!("    else {", Some(3)),
                cl!(
                    "        if self.map.len() == self.cap { evict_tail(); }",
                    Some(4),
                ),
                cl!("        insert_head(k, v);", Some(5)),
                cl!("    }", None),
                cl!("}", None),
            ],
            java: &[
                cl!("int get(int k) { return moveToHead(k); }", Some(0)),
                cl!("void put(int k, int v) {", Some(1)),
                cl!(
                    "    if (map.containsKey(k)) updateAndMoveHead(k, v);",
                    Some(2),
                ),
                cl!("    else {", Some(3)),
                cl!("        if (map.size() == cap) evictTail();", Some(4)),
                cl!("        insertHead(k, v);", Some(5)),
                cl!("    }", None),
                cl!("}", None),
            ],
            python: &[
                cl!("def get(self, k): return self.move_to_head(k)", Some(0)),
                cl!("def put(self, k, v):", Some(1)),
                cl!(
                    "    if k in self.cache: self.update_and_move_head(k, v)",
                    Some(2),
                ),
                cl!("    else:", Some(3)),
                cl!(
                    "        if len(self.cache) == self.cap: self.evict_tail()",
                    Some(4),
                ),
                cl!("        self.insert_head(k, v)", Some(5)),
            ],
        },
    }
}

#[must_use]
pub const fn trie_code(algo: TrieAlgorithm) -> CodeBundle {
    match algo {
        TrieAlgorithm::Insert => CodeBundle {
            rust: &[
                cl!("let mut node = &mut self.root;", Some(0)),
                cl!("for ch in word.chars() {", Some(1)),
                cl!("    if !node.children.contains_key(&ch) {", Some(2)),
                cl!(
                    "        node.children.insert(ch, TrieNode::default());",
                    Some(3)
                ),
                cl!("    }", None),
                cl!("    node = node.children.get_mut(&ch).unwrap();", Some(4)),
                cl!("}", None),
                cl!("node.is_end = true;", Some(5)),
            ],
            java: &[
                cl!("TrieNode node = root;", Some(0)),
                cl!("for (char ch : word.toCharArray()) {", Some(1)),
                cl!("    if (!node.children.containsKey(ch))", Some(2)),
                cl!("        node.children.put(ch, new TrieNode());", Some(3)),
                cl!("    node = node.children.get(ch);", Some(4)),
                cl!("}", None),
                cl!("node.isEnd = true;", Some(5)),
            ],
            python: &[
                cl!("node = self.root", Some(0)),
                cl!("for ch in word:", Some(1)),
                cl!("    if ch not in node.children:", Some(2)),
                cl!("        node.children[ch] = TrieNode()", Some(3)),
                cl!("    node = node.children[ch]", Some(4)),
                cl!("node.is_end = True", Some(5)),
            ],
        },
        TrieAlgorithm::Search => CodeBundle {
            rust: &[
                cl!("let mut node = &self.root;", Some(0)),
                cl!("for ch in word.chars() {", Some(1)),
                cl!(
                    "    let Some(next) = node.children.get(&ch) else { return false; };",
                    Some(2)
                ),
                cl!("    node = next;", Some(3)),
                cl!("}", None),
                cl!("node.is_end", Some(4)),
            ],
            java: &[
                cl!("TrieNode node = root;", Some(0)),
                cl!("for (char ch : word.toCharArray()) {", Some(1)),
                cl!(
                    "    if (!node.children.containsKey(ch)) return false;",
                    Some(2)
                ),
                cl!("    node = node.children.get(ch);", Some(3)),
                cl!("}", None),
                cl!("return node.isEnd;", Some(4)),
            ],
            python: &[
                cl!("node = self.root", Some(0)),
                cl!("for ch in word:", Some(1)),
                cl!("    if ch not in node.children: return False", Some(2)),
                cl!("    node = node.children[ch]", Some(3)),
                cl!("return node.is_end", Some(4)),
            ],
        },
        TrieAlgorithm::StartsWith => CodeBundle {
            rust: &[
                cl!("let mut node = &self.root;", Some(0)),
                cl!("for ch in prefix.chars() {", Some(1)),
                cl!(
                    "    let Some(next) = node.children.get(&ch) else { return false; };",
                    Some(2)
                ),
                cl!("    node = next;", Some(3)),
                cl!("}", None),
                cl!("true", Some(4)),
            ],
            java: &[
                cl!("TrieNode node = root;", Some(0)),
                cl!("for (char ch : prefix.toCharArray()) {", Some(1)),
                cl!(
                    "    if (!node.children.containsKey(ch)) return false;",
                    Some(2)
                ),
                cl!("    node = node.children.get(ch);", Some(3)),
                cl!("}", None),
                cl!("return true;", Some(4)),
            ],
            python: &[
                cl!("node = self.root", Some(0)),
                cl!("for ch in prefix:", Some(1)),
                cl!("    if ch not in node.children: return False", Some(2)),
                cl!("    node = node.children[ch]", Some(3)),
                cl!("return True", Some(4)),
            ],
        },
    }
}

#[must_use]
pub const fn prefix_sums_code(algo: PrefixSumAlgorithm) -> CodeBundle {
    match algo {
        PrefixSumAlgorithm::SubarraySumK => CodeBundle {
            rust: &[
                cl!(
                    "let mut seen = HashMap::from([(0, 1)]); let (mut sum, mut count) = (0, 0);",
                    Some(0)
                ),
                cl!("for &x in nums {", Some(1)),
                cl!("    sum += x;", Some(2)),
                cl!(
                    "    count += seen.get(&(sum - k)).copied().unwrap_or(0);",
                    Some(3)
                ),
                cl!("    *seen.entry(sum).or_insert(0) += 1;", Some(4)),
                cl!("}", None),
                cl!("count", Some(5)),
            ],
            java: &[
                cl!(
                    "Map<Integer, Integer> seen = new HashMap<>(); seen.put(0, 1); int sum = 0, count = 0;",
                    Some(0)
                ),
                cl!("for (int x : nums) {", Some(1)),
                cl!("    sum += x;", Some(2)),
                cl!("    count += seen.getOrDefault(sum - k, 0);", Some(3)),
                cl!("    seen.merge(sum, 1, Integer::sum);", Some(4)),
                cl!("}", None),
                cl!("return count;", Some(5)),
            ],
            python: &[
                cl!("seen, s, count = {0: 1}, 0, 0", Some(0)),
                cl!("for x in nums:", Some(1)),
                cl!("    s += x", Some(2)),
                cl!("    count += seen.get(s - k, 0)", Some(3)),
                cl!("    seen[s] = seen.get(s, 0) + 1", Some(4)),
                cl!("return count", Some(5)),
            ],
        },
        PrefixSumAlgorithm::ProductExceptSelf => CodeBundle {
            rust: &[
                cl!(
                    "let mut out = vec![1; a.len()]; let mut prefix = 1;",
                    Some(0)
                ),
                cl!(
                    "for i in 0..a.len() { out[i] = prefix; prefix *= a[i]; }",
                    Some(1),
                ),
                cl!("let mut suffix = 1;", Some(2)),
                cl!("for i in (0..a.len()).rev() {", Some(3)),
                cl!("    out[i] *= suffix; suffix *= a[i];", Some(4)),
                cl!("}", None),
                cl!("out", Some(5)),
            ],
            java: &[
                cl!("int[] out = new int[a.length]; int prefix = 1;", Some(0)),
                cl!(
                    "for (int i = 0; i < a.length; i++) { out[i] = prefix; prefix *= a[i]; }",
                    Some(1),
                ),
                cl!("int suffix = 1;", Some(2)),
                cl!("for (int i = a.length - 1; i >= 0; i--) {", Some(3)),
                cl!("    out[i] *= suffix; suffix *= a[i];", Some(4)),
                cl!("}", None),
                cl!("return out;", Some(5)),
            ],
            python: &[
                cl!("out, prefix = [1] * len(a), 1", Some(0)),
                cl!(
                    "for i in range(len(a)): out[i] = prefix; prefix *= a[i]",
                    Some(1),
                ),
                cl!("suffix = 1", Some(2)),
                cl!("for i in range(len(a) - 1, -1, -1):", Some(3)),
                cl!("    out[i] *= suffix; suffix *= a[i]", Some(4)),
                cl!("return out", Some(5)),
            ],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_bundle_valid(bundle: CodeBundle, pseudo_len: usize, name: &str) {
        for &lang in CodeLanguage::ALL {
            let lines = bundle.lines(lang);
            assert!(!lines.is_empty(), "{name} ({lang:?}) has empty code");
            let mut mapped_count = 0usize;
            for line in lines {
                assert!(!line.text.is_empty(), "{name} ({lang:?}) has empty line");
                if let Some(step) = line.step {
                    assert!(
                        step < pseudo_len,
                        "{name} ({lang:?}) step {step} >= pseudocode len {pseudo_len}"
                    );
                    mapped_count += 1;
                }
            }
            assert!(
                mapped_count > 0,
                "{name} ({lang:?}) has no highlighted step mappings"
            );
        }
    }

    #[test]
    fn all_algorithms_have_valid_rust_java_python_code() {
        for &a in SortAlgorithm::ALL {
            assert_bundle_valid(sorting_code(a), a.pseudocode().len(), a.name());
        }
        for &a in TwoPointerAlgorithm::ALL {
            assert_bundle_valid(two_pointers_code(a), a.pseudocode().len(), a.name());
        }
        for &a in GraphAlgorithm::ALL {
            assert_bundle_valid(graphs_code(a), a.pseudocode().len(), a.name());
        }
        for &a in DpAlgorithm::ALL {
            assert_bundle_valid(dp_code(a), a.pseudocode().len(), a.name());
        }
        for &a in BinarySearchAlgorithm::ALL {
            assert_bundle_valid(binary_search_code(a), a.pseudocode().len(), a.name());
        }
        for &a in HeapAlgorithm::ALL {
            assert_bundle_valid(heaps_code(a), a.pseudocode().len(), a.name());
        }
        for &a in MonotonicStackAlgorithm::ALL {
            assert_bundle_valid(monotonic_stack_code(a), a.pseudocode().len(), a.name());
        }
        for &a in BacktrackingAlgorithm::ALL {
            assert_bundle_valid(backtracking_code(a), a.pseudocode().len(), a.name());
        }
        for &a in IntervalAlgorithm::ALL {
            assert_bundle_valid(intervals_code(a), a.pseudocode().len(), a.name());
        }
        for &a in LinkedListAlgorithm::ALL {
            assert_bundle_valid(linked_lists_code(a), a.pseudocode().len(), a.name());
        }
        for &a in TrieAlgorithm::ALL {
            assert_bundle_valid(trie_code(a), a.pseudocode().len(), a.name());
        }
        for &a in PrefixSumAlgorithm::ALL {
            assert_bundle_valid(prefix_sums_code(a), a.pseudocode().len(), a.name());
        }
    }
}
