// The compiler resolves prerequisite keys to the current syllabus order.
use crate::course::{COUNT, S, code};
pub struct Bridge {
    pub prior: Option<usize>,
    pub title: S,
    pub steps: [(S, S); 3],
    pub problem: S,
    pub unit: S,
    pub expected: f64,
    pub solution: S,
}
pub static BRIDGES: std::sync::LazyLock<Vec<Bridge>> = std::sync::LazyLock::new(|| {
    let items: Vec<_> = include_str!("../data/generated/bridges.txt")
        .trim()
        .split("\n\n")
        .enumerate()
        .map(|(i, b)| {
            let [head, x, y, z, q] = crate::dataset::fixed(b.lines());
            let [id, pr, title] = crate::dataset::fixed(head.split('|'));
            let [problem, unit, result, solution] = crate::dataset::fixed(q.split('|'));
            let prior = pr.parse::<usize>().unwrap().checked_sub(1);
            assert_eq!(code(i), id);
            assert!(prior.is_none_or(|n| n < i));
            Bridge {
                prior,
                title,
                steps: [x, y, z].map(|s| s.split_once('|').unwrap()),
                problem,
                unit,
                expected: result.parse().unwrap(),
                solution,
            }
        })
        .collect();
    assert_eq!(items.len(), COUNT);
    items
});
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    #[default]
    Editing,
    Incomplete,
    Correct,
    Wrong,
}

#[derive(Default)]
pub struct Entry {
    pub input: String,
    pub result: CheckResult,
    pub show: bool,
}
impl Entry {
    pub fn edit(&mut self, ch: char, answer: f64) -> bool {
        if ch == '=' {
            self.result = match self.input.parse::<f64>() {
                Err(_) => CheckResult::Incomplete,
                Ok(x) if (x - answer).abs() < 0.000_500_001 => CheckResult::Correct,
                Ok(_) => CheckResult::Wrong,
            };
            return self.result == CheckResult::Correct && !self.show;
        }
        if ch == '?' {
            self.show = true;
            return false;
        }
        if ch == 'C' {
            *self = Self::default();
            return false;
        }
        // Typing a new value replaces a correct answer. Backspace and ±
        // always edit the displayed value, even just after checking it.
        if self.result == CheckResult::Correct && matches!(ch, '0'..='9' | '.') {
            self.input.clear();
        }
        self.result = CheckResult::Editing;
        match ch {
            '<' => {
                self.input.pop();
            }
            '-' => {
                if self.input.starts_with('-') {
                    self.input.remove(0);
                } else {
                    self.input.insert(0, '-');
                }
            }
            '.' if !self.input.contains('.') => self.input.push('.'),
            '0'..='9' if self.input.len() < 12 => self.input.push(ch),
            _ => {}
        }
        false
    }
}
