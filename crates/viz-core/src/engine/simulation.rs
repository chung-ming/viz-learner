use crate::engine::timeline::Timeline;

/// Outcome of applying a single command to a simulation state machine.
#[derive(Clone, Debug, PartialEq)]
pub struct StepOutcome<S> {
    pub state: S,
    pub phase: &'static str,
    pub narration: String,
    pub pseudocode_line: Option<usize>,
}

/// Pure, deterministic state machine for interactive event-driven simulations.
pub trait StateMachine {
    type State: Clone;
    type Command: Clone;

    fn initial_state(&self) -> Self::State;
    fn initial_narration(&self) -> String;
    fn apply(&self, state: &Self::State, cmd: &Self::Command) -> StepOutcome<Self::State>;
}

/// Replayable session combining command history with a scrubbable `Timeline`.
#[derive(Clone, Debug)]
pub struct SimulationSession<M: StateMachine> {
    machine: M,
    commands: Vec<M::Command>,
    timeline: Timeline<M::State>,
}

impl<M: StateMachine> SimulationSession<M> {
    #[must_use]
    pub fn new(machine: M) -> Self {
        let mut timeline = Timeline::new();
        timeline.push(
            machine.initial_state(),
            "Initial",
            machine.initial_narration(),
            Some(0),
        );
        Self {
            machine,
            commands: Vec::new(),
            timeline,
        }
    }

    /// Dispatches a command on top of the latest state.
    pub fn dispatch(&mut self, cmd: M::Command) {
        let Some(latest) = self.timeline.frames().last() else {
            return;
        };
        let outcome = self.machine.apply(&latest.state, &cmd);
        self.commands.push(cmd);
        self.timeline.push(
            outcome.state,
            outcome.phase,
            outcome.narration,
            outcome.pseudocode_line,
        );
    }

    /// Rewinds the timeline to `step_index` and branches with a new command.
    pub fn truncate_and_dispatch(&mut self, step_index: usize, cmd: M::Command) {
        let clamped = step_index.min(self.timeline.last_index());
        let mut rebuilt = Timeline::new();
        for frame in self.timeline.frames().iter().take(clamped + 1) {
            rebuilt.push(
                frame.state.clone(),
                frame.phase,
                frame.narration.clone(),
                frame.pseudocode_line,
            );
        }
        self.commands.truncate(clamped);
        self.timeline = rebuilt;
        self.dispatch(cmd);
    }

    pub fn reset(&mut self) {
        self.commands.clear();
        let mut timeline = Timeline::new();
        timeline.push(
            self.machine.initial_state(),
            "Initial",
            self.machine.initial_narration(),
            Some(0),
        );
        self.timeline = timeline;
    }

    #[must_use]
    pub fn timeline(&self) -> &Timeline<M::State> {
        &self.timeline
    }

    #[must_use]
    pub fn commands(&self) -> &[M::Command] {
        &self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[derive(Clone, Debug)]
    struct CounterMachine;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum CounterCmd {
        Add(i32),
        Sub(i32),
    }

    impl StateMachine for CounterMachine {
        type State = i32;
        type Command = CounterCmd;

        fn initial_state(&self) -> Self::State {
            0
        }

        fn initial_narration(&self) -> String {
            "Counter at 0.".to_string()
        }

        fn apply(&self, state: &Self::State, cmd: &Self::Command) -> StepOutcome<Self::State> {
            let next = match cmd {
                CounterCmd::Add(v) => state.saturating_add(*v),
                CounterCmd::Sub(v) => state.saturating_sub(*v),
            };
            StepOutcome {
                state: next,
                phase: "Update",
                narration: format!("Counter moved from {state} to {next}."),
                pseudocode_line: Some(0),
            }
        }
    }

    #[test]
    fn branching_from_historical_step_truncates_future() {
        let mut session = SimulationSession::new(CounterMachine);
        session.dispatch(CounterCmd::Add(5));
        session.dispatch(CounterCmd::Add(3));
        assert_eq!(session.timeline().len(), 3);
        session.truncate_and_dispatch(1, CounterCmd::Sub(2));
        assert_eq!(session.timeline().len(), 3);
        assert_eq!(session.commands().len(), 2);
        assert_eq!(session.timeline().frame(2).map(|f| f.state), Some(3));
        session.reset();
        assert_eq!(session.timeline().len(), 1);
    }

    proptest! {
        #[test]
        fn proptest_replay_is_deterministic(
            ops in prop::collection::vec((any::<bool>(), 0i32..50), 0..32)
        ) {
            let cmds: Vec<CounterCmd> = ops
                .into_iter()
                .map(|(add, n)| if add { CounterCmd::Add(n) } else { CounterCmd::Sub(n) })
                .collect();

            let mut a = SimulationSession::new(CounterMachine);
            let mut b = SimulationSession::new(CounterMachine);
            for cmd in &cmds {
                a.dispatch(*cmd);
                b.dispatch(*cmd);
            }
            prop_assert_eq!(a.timeline(), b.timeline());
            prop_assert_eq!(a.timeline().len(), cmds.len() + 1);
        }
    }
}
