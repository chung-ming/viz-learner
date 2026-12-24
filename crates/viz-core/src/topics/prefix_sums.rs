use std::collections::HashMap;

use crate::engine::strip::{CellStripScene, CellTone, StripCell, StripPointer};
use crate::engine::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixSumAlgorithm {
    SubarraySumK,
    ProductExceptSelf,
}

impl PrefixSumAlgorithm {
    pub const ALL: &'static [Self] = &[Self::SubarraySumK, Self::ProductExceptSelf];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SubarraySumK => "Subarray Sum Equals K",
            Self::ProductExceptSelf => "Product of Array Except Self",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::SubarraySumK => "Sum == K",
            Self::ProductExceptSelf => "Product",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::SubarraySumK => "subarray-sum-k",
            Self::ProductExceptSelf => "product-except-self",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "subarray-sum-k" => Some(Self::SubarraySumK),
            "product-except-self" => Some(Self::ProductExceptSelf),
            _ => None,
        }
    }

    #[must_use]
    pub const fn time_complexity(self) -> &'static str {
        "O(n)"
    }

    #[must_use]
    pub const fn space_complexity(self) -> &'static str {
        match self {
            Self::SubarraySumK => "O(n)",
            Self::ProductExceptSelf => "O(1) extra",
        }
    }

    #[must_use]
    pub const fn insight(self) -> &'static str {
        match self {
            Self::SubarraySumK => {
                "Maintain a running prefix sum and a map of seen prefix counts. Each prior prefix equal to (sum - k) marks a valid subarray ending here."
            }
            Self::ProductExceptSelf => {
                "Store left-prefix products on the first pass, then multiply right-suffix products on the reverse pass—no division required."
            }
        }
    }

    #[must_use]
    pub const fn pseudocode(self) -> &'static [&'static str] {
        match self {
            Self::SubarraySumK => &[
                "seen = {0: 1}; sum = 0; count = 0",
                "for x in nums:",
                "  sum += x",
                "  count += seen.get(sum - k, 0)",
                "  seen[sum] = seen.get(sum, 0) + 1",
                "return count",
            ],
            Self::ProductExceptSelf => &[
                "out = [1; n]; prefix = 1",
                "for i in 0..n: out[i] = prefix; prefix *= a[i]",
                "suffix = 1",
                "for i in (0..n).rev():",
                "  out[i] *= suffix; suffix *= a[i]",
                "return out",
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixSumState {
    pub input_strip: CellStripScene,
    pub aux_strip: CellStripScene,
    pub metrics: Vec<(&'static str, String)>,
    pub operations: usize,
    pub result: String,
}

fn make_strip(
    values: &[String],
    active: Option<usize>,
    label: &'static str,
    tone: CellTone,
) -> CellStripScene {
    let cells = values
        .iter()
        .enumerate()
        .map(|(index, val)| StripCell {
            index,
            value: val.clone(),
            tone: if active == Some(index) {
                tone
            } else {
                CellTone::Default
            },
        })
        .collect();
    let pointers = active
        .filter(|&i| i < values.len())
        .map(|index| StripPointer { label, index, tone })
        .into_iter()
        .collect();
    CellStripScene {
        cells,
        pointers,
        active_window: None,
    }
}

#[must_use]
pub fn build_prefix_sums_timeline(algo: PrefixSumAlgorithm) -> Timeline<PrefixSumState> {
    match algo {
        PrefixSumAlgorithm::SubarraySumK => build_subarray_sum_k_timeline(&[1, 2, 3, -2, 2, 1], 3),
        PrefixSumAlgorithm::ProductExceptSelf => build_product_except_self_timeline(&[1, 2, 3, 4]),
    }
}

#[must_use]
pub fn build_subarray_sum_k_timeline(nums: &[i32], k: i32) -> Timeline<PrefixSumState> {
    let mut timeline = Timeline::new();
    let mut seen: HashMap<i32, usize> = HashMap::new();
    seen.insert(0, 1);
    let mut sum = 0i32;
    let mut count = 0usize;
    let mut prefixes: Vec<String> = Vec::with_capacity(nums.len());
    let input_labels: Vec<String> = nums.iter().map(i32::to_string).collect();

    timeline.push(
        PrefixSumState {
            input_strip: make_strip(&input_labels, None, "i", CellTone::Compare),
            aux_strip: make_strip(&prefixes, None, "p", CellTone::Pivot),
            metrics: vec![("k", k.to_string()), ("Count", "0".to_string())],
            operations: 0,
            result: "0".to_string(),
        },
        "Initial",
        format!("Seed seen = {{0: 1}} and scan for subarrays summing to {k}."),
        Some(0),
    );

    for (idx, &x) in nums.iter().enumerate() {
        sum += x;
        let need = sum - k;
        let hits = seen.get(&need).copied().unwrap_or(0);
        count += hits;
        *seen.entry(sum).or_insert(0) += 1;
        prefixes.push(sum.to_string());

        timeline.push(
            PrefixSumState {
                input_strip: make_strip(&input_labels, Some(idx), "i", CellTone::Compare),
                aux_strip: make_strip(
                    &prefixes,
                    Some(idx),
                    "sum",
                    if hits > 0 {
                        CellTone::Sorted
                    } else {
                        CellTone::Pivot
                    },
                ),
                metrics: vec![
                    ("sum", sum.to_string()),
                    ("sum - k", format!("{need} ({hits} hit)")),
                    ("Count", count.to_string()),
                ],
                operations: idx + 1,
                result: count.to_string(),
            },
            if hits > 0 { "Hit" } else { "Scan" },
            format!(
                "i={idx} (val {x}): prefix={sum}, need={need} → +{hits} match(es), count={count}."
            ),
            Some(if hits > 0 { 3 } else { 4 }),
        );
    }

    let result = count.to_string();
    timeline.push(
        PrefixSumState {
            input_strip: make_strip(&input_labels, None, "i", CellTone::Sorted),
            aux_strip: make_strip(&prefixes, None, "sum", CellTone::Sorted),
            metrics: vec![("k", k.to_string()), ("Total", result.clone())],
            operations: nums.len(),
            result,
        },
        "Done",
        format!("Found {count} contiguous subarray(s) summing to {k}."),
        Some(5),
    );

    timeline
}

#[must_use]
pub fn build_product_except_self_timeline(nums: &[i32]) -> Timeline<PrefixSumState> {
    let mut timeline = Timeline::new();
    let n = nums.len();
    let mut out = vec![1i64; n];
    let input_labels: Vec<String> = nums.iter().map(i32::to_string).collect();
    let mut ops = 0usize;

    let mut prefix = 1i64;
    for (i, &val) in nums.iter().enumerate() {
        out[i] = prefix;
        prefix *= i64::from(val);
        ops += 1;
        let out_labels: Vec<String> = out.iter().map(i64::to_string).collect();
        timeline.push(
            PrefixSumState {
                input_strip: make_strip(&input_labels, Some(i), "i", CellTone::Compare),
                aux_strip: make_strip(&out_labels, Some(i), "out", CellTone::Pivot),
                metrics: vec![
                    ("Pass", "Prefix →".to_string()),
                    ("prefix", prefix.to_string()),
                ],
                operations: ops,
                result: format!("{out:?}"),
            },
            "Prefix",
            format!("Store left product {} at index {i}.", out[i]),
            Some(1),
        );
    }

    let mut suffix = 1i64;
    for i in (0..n).rev() {
        out[i] *= suffix;
        suffix *= i64::from(nums[i]);
        ops += 1;
        let out_labels: Vec<String> = out.iter().map(i64::to_string).collect();
        timeline.push(
            PrefixSumState {
                input_strip: make_strip(&input_labels, Some(i), "i", CellTone::Compare),
                aux_strip: make_strip(&out_labels, Some(i), "out", CellTone::Sorted),
                metrics: vec![
                    ("Pass", "← Suffix".to_string()),
                    ("suffix", suffix.to_string()),
                ],
                operations: ops,
                result: format!("{out:?}"),
            },
            "Suffix",
            format!("Multiply right suffix at index {i} → {}.", out[i]),
            Some(4),
        );
    }

    let result = format!("{out:?}");
    let out_labels: Vec<String> = out.iter().map(i64::to_string).collect();
    timeline.push(
        PrefixSumState {
            input_strip: make_strip(&input_labels, None, "i", CellTone::Sorted),
            aux_strip: make_strip(&out_labels, None, "out", CellTone::Sorted),
            metrics: vec![("Output", result.clone())],
            operations: ops,
            result,
        },
        "Done",
        format!("Final products: {out:?}."),
        Some(5),
    );

    timeline
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn brute_subarray_sum_k(nums: &[i32], k: i32) -> usize {
        let mut count = 0usize;
        for i in 0..nums.len() {
            let mut s = 0i32;
            for &val in nums.iter().skip(i) {
                s += val;
                if s == k {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn representative_prefix_sum_results() {
        assert_eq!(
            build_prefix_sums_timeline(PrefixSumAlgorithm::SubarraySumK)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("5")
        );
        assert_eq!(
            build_prefix_sums_timeline(PrefixSumAlgorithm::ProductExceptSelf)
                .frames()
                .last()
                .map(|f| f.state.result.as_str()),
            Some("[24, 12, 8, 6]")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(40))]
        #[test]
        fn proptest_subarray_sum_k_matches_brute_force(
            nums in prop::collection::vec(-5i32..5i32, 0..10),
            k in -6i32..6i32
        ) {
            let expected = brute_subarray_sum_k(&nums, k).to_string();
            let tl = build_subarray_sum_k_timeline(&nums, k);
            for frame in tl.frames() {
                prop_assert!(frame.state.input_strip.validate());
                prop_assert!(frame.state.aux_strip.validate());
            }
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected.as_str())
            );
        }

        #[test]
        fn proptest_product_except_self_matches_naive(
            nums in prop::collection::vec(-4i32..5i32, 1..8)
        ) {
            let expected: Vec<i64> = (0..nums.len())
                .map(|skip| {
                    nums.iter()
                        .enumerate()
                        .filter(|&(i, _)| i != skip)
                        .map(|(_, &v)| i64::from(v))
                        .product()
                })
                .collect();
            let expected_str = format!("{expected:?}");
            let tl = build_product_except_self_timeline(&nums);
            for frame in tl.frames() {
                prop_assert!(frame.state.input_strip.validate());
                prop_assert!(frame.state.aux_strip.validate());
            }
            prop_assert_eq!(
                tl.frames().last().map(|f| f.state.result.as_str()),
                Some(expected_str.as_str())
            );
        }
    }
}
