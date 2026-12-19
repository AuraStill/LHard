use crate::course::{COUNT, S, TOPICS};
use std::sync::LazyLock;

/// A pair of explanations that agree on one observation and disagree on another.
pub struct Inquiry {
    pub title: S,
    pub lesson: S,
    pub setup: S,
    pub causes: [S; 2],
    pub common: (S, S),
    pub test: S,
    pub results: [S; 2],
    pub reasoning: S,
}

pub static INQUIRIES: LazyLock<Vec<Inquiry>> = LazyLock::new(|| {
    let items: Vec<_> = include_str!("../data/inquiry.txt")
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let [
                key,
                title,
                lesson,
                setup,
                a,
                b,
                common,
                value,
                test,
                x,
                y,
                reasoning,
            ] = crate::dataset::fixed(line.split('|'));
            assert_eq!(key, TOPICS[i].key);
            assert!(a != b && common != test && x != y);
            Inquiry {
                title,
                lesson,
                setup,
                causes: [a, b],
                common: (common, value),
                test,
                results: [x, y],
                reasoning,
            }
        })
        .collect();
    assert_eq!(items.len(), COUNT);
    items
});

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Phase {
    #[default]
    Plan,
    Predict,
    Explain,
    Review(bool),
}
#[derive(Default)]
pub struct Run {
    pub phase: Phase,
    pub common_seen: bool,
    pub target: usize,
    pub test_order: usize,
    pub reading_order: usize,
    pub forecast: Option<usize>,
}
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Same,
    Distinct,
    Predict(usize),
    Infer(usize),
    Restart,
}
impl Run {
    pub fn start(seed: usize) -> Self {
        Self {
            target: seed & 1,
            test_order: seed >> 1 & 1,
            reading_order: seed >> 2 & 1,
            ..Self::default()
        }
    }
    pub fn fresh() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        Self::start((seed >> 6) as usize)
    }
    pub fn step(&mut self, action: Action) -> bool {
        use Phase::*;
        match (self.phase, action) {
            (Plan, Action::Same) => self.common_seen = true,
            (Plan, Action::Distinct) => self.phase = Predict,
            (Predict, Action::Predict(n)) if n < 2 => {
                self.forecast = Some(n);
                self.phase = Explain;
            }
            (Explain, Action::Infer(n)) if n < 2 => {
                let ok = n == self.target && self.forecast == Some(0);
                self.phase = Review(ok);
                return ok;
            }
            (Review(_), Action::Restart) => *self = Self::fresh(),
            _ => {}
        }
        false
    }
}
