/// A single deterministic snapshot along a visualization timeline.
///
/// Storing immutable snapshots instead of mutating live DOM timers makes
/// forward/backward stepping, timeline scrubbing, and `proptest!` verification
/// straightforward and deterministic.
#[derive(Clone, Debug, PartialEq)]
pub struct StepFrame<S> {
    pub state: S,
    pub phase: &'static str,
    pub narration: String,
    pub pseudocode_line: Option<usize>,
}

/// Ordered sequence of immutable frames produced by a pure-Rust simulation.
#[derive(Clone, Debug, PartialEq)]
pub struct Timeline<S> {
    frames: Vec<StepFrame<S>>,
}

impl<S> Default for Timeline<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> Timeline<S> {
    #[must_use]
    pub fn new() -> Self {
        Self { frames: Vec::new() }
    }

    pub fn push(
        &mut self,
        state: S,
        phase: &'static str,
        narration: impl Into<String>,
        pseudocode_line: Option<usize>,
    ) {
        self.frames.push(StepFrame {
            state,
            phase,
            narration: narration.into(),
            pseudocode_line,
        });
    }

    #[must_use]
    pub fn frames(&self) -> &[StepFrame<S>] {
        &self.frames
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    #[must_use]
    pub fn last_index(&self) -> usize {
        self.frames.len().saturating_sub(1)
    }

    #[must_use]
    pub fn frame(&self, index: usize) -> Option<&StepFrame<S>> {
        self.frames.get(index)
    }

    /// Returns the frame at `index`, or the final frame when `index` is past the end.
    ///
    /// Views use this so a shorter timeline (for example, the faster side of a
    /// race) holds its final state while a longer timeline keeps playing.
    #[must_use]
    pub fn frame_clamped(&self, index: usize) -> Option<&StepFrame<S>> {
        self.frames.get(index).or_else(|| self.frames.last())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_clamped_holds_last_frame_past_the_end() {
        let mut timeline = Timeline::new();
        assert!(timeline.frame_clamped(0).is_none());

        timeline.push(10, "Initial", "first", None);
        timeline.push(20, "Done", "second", None);

        assert_eq!(timeline.frame_clamped(0).map(|f| f.state), Some(10));
        assert_eq!(timeline.frame_clamped(1).map(|f| f.state), Some(20));
        assert_eq!(timeline.frame_clamped(99).map(|f| f.state), Some(20));
        assert!(timeline.frame(2).is_none());
    }
}
