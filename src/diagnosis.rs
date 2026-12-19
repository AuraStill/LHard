// Each column is a measurement. A diagnosis only counts when the disclosed
// readings rule out every alternative, even if the learner guessed correctly.
use crate::course::{S, STAGES};

pub struct Fault {
    pub cause: S,
    pub readings: [S; 3],
    pub remedy: S,
}
pub struct Case {
    pub title: S,
    pub prompt: S,
    pub probes: [S; 3],
    pub faults: [Fault; 3],
}
pub fn cases() -> Vec<Case> {
    fn split<const N: usize>(line: S) -> [S; N] {
        crate::dataset::fixed(line.split('|'))
    }
    let cases = include_str!("../data/faults.txt")
        .trim()
        .split("\n\n")
        .map(|block| {
            let mut lines = block.lines();
            let title = lines.next().unwrap();
            let prompt = lines.next().unwrap();
            let probes = split(lines.next().unwrap());
            let faults = std::array::from_fn(|_| {
                let [cause, a, b, c, remedy] = split(lines.next().unwrap());
                Fault {
                    cause,
                    readings: [a, b, c],
                    remedy,
                }
            });
            assert!(lines.next().is_none());
            Case {
                title,
                prompt,
                probes,
                faults,
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), STAGES.len());
    cases
}
#[derive(Default, Copy, Clone)]
pub struct Trial {
    pub target: usize,
    pub revealed: [bool; 3],
    pub verdict: Verdict,
}
#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub enum Verdict {
    #[default]
    Pending,
    Ambiguous,
    Conflict(usize),
    Solved,
}
impl Trial {
    pub fn new(first: usize, solved: u8) -> Self {
        let target = (first..first + 3)
            .map(|i| i % 3)
            .find(|i| solved & (1 << i) == 0)
            .unwrap_or(first % 3);
        Self {
            target,
            ..Self::default()
        }
    }
    pub fn infer(&self, case: &Case, choice: usize) -> Verdict {
        let actual = case.faults[self.target].readings;
        let mismatch = |i: usize| {
            (0..3).find(|&n| self.revealed[n] && case.faults[i].readings[n] != actual[n])
        };
        if let Some(n) = mismatch(choice) {
            Verdict::Conflict(n)
        } else if (0..3).any(|i| i != choice && mismatch(i).is_none()) {
            Verdict::Ambiguous
        } else {
            Verdict::Solved
        }
    }
}
#[test]
fn all_cases_require_and_admit_evidence() {
    for case in cases() {
        let mut solved = 0;
        for _ in 0..3 {
            let mut trial = Trial::new(1, solved);
            for mask in 0..8 {
                trial.revealed = std::array::from_fn(|i| mask & (1 << i) != 0);
                for choice in 0..3 {
                    let result = trial.infer(&case, choice);
                    if mask == 0 {
                        assert_eq!(result, Verdict::Ambiguous);
                    }
                    if result == Verdict::Solved {
                        assert_eq!(trial.target, choice);
                    }
                    if mask == 7 {
                        assert_eq!(result == Verdict::Solved, choice == trial.target);
                    }
                }
            }
            solved |= 1 << trial.target;
        }
        assert_eq!(solved, 7);
    }
}
