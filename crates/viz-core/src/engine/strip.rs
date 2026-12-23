#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTone {
    Default,
    Compare,
    Swap,
    Pivot,
    Sorted,
}

impl CellTone {
    #[must_use]
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Default => "strip-cell-default",
            Self::Compare => "strip-cell-compare",
            Self::Swap => "strip-cell-swap",
            Self::Pivot => "strip-cell-pivot",
            Self::Sorted => "strip-cell-sorted",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripCell {
    pub index: usize,
    pub value: String,
    pub tone: CellTone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripPointer {
    pub label: &'static str,
    pub index: usize,
    pub tone: CellTone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellStripScene {
    pub cells: Vec<StripCell>,
    pub pointers: Vec<StripPointer>,
    pub active_window: Option<(usize, usize)>,
}

impl CellStripScene {
    /// Checks pointer indices, window bounds, and cell index ordering.
    #[must_use]
    pub fn validate(&self) -> bool {
        let len = self.cells.len();
        if let Some((lo, hi)) = self.active_window
            && (len == 0 || lo > hi || hi >= len)
        {
            return false;
        }
        if self.pointers.iter().any(|p| p.index >= len) {
            return false;
        }
        self.cells.iter().enumerate().all(|(i, c)| c.index == i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn validate_catches_invalid_bounds() {
        let valid = CellStripScene {
            cells: vec![
                StripCell {
                    index: 0,
                    value: "3".to_string(),
                    tone: CellTone::Compare,
                },
                StripCell {
                    index: 1,
                    value: "7".to_string(),
                    tone: CellTone::Default,
                },
            ],
            pointers: vec![StripPointer {
                label: "L",
                index: 0,
                tone: CellTone::Pivot,
            }],
            active_window: Some((0, 1)),
        };
        assert!(valid.validate());

        let mut bad_ptr = valid.clone();
        bad_ptr.pointers[0].index = 2;
        assert!(!bad_ptr.validate());

        let mut bad_win = valid;
        bad_win.active_window = Some((1, 0));
        assert!(!bad_win.validate());
    }

    proptest! {
        #[test]
        fn proptest_valid_strip_invariants(
            values in prop::collection::vec(0i32..100, 1..20),
            lo_raw in 0usize..20,
            hi_raw in 0usize..20,
            ptr_raw in 0usize..20,
        ) {
            let n = values.len();
            let lo = (lo_raw % n).min(hi_raw % n);
            let hi = (lo_raw % n).max(hi_raw % n);
            let ptr = ptr_raw % n;
            let scene = CellStripScene {
                cells: values
                    .into_iter()
                    .enumerate()
                    .map(|(index, v)| StripCell {
                        index,
                        value: v.to_string(),
                        tone: CellTone::Default,
                    })
                    .collect(),
                pointers: vec![StripPointer {
                    label: "i",
                    index: ptr,
                    tone: CellTone::Pivot,
                }],
                active_window: Some((lo, hi)),
            };
            prop_assert!(scene.validate());
        }
    }
}
