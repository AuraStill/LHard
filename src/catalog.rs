use crate::course::S;
use std::{ops::Range, sync::LazyLock};

const INDEX: &str = include_str!("../data/generated/index.txt");
pub const COUNT: usize = {
    let (mut i, mut count) = (0, 0);
    while i < INDEX.len() {
        if INDEX.as_bytes()[i] == b'\n' {
            count += 1
        }
        i += 1;
    }
    count
};

pub struct Sweep {
    pub a: S,
    pub x: [S; 4],
    pub b: S,
    pub y: [S; 3],
    pub result: S,
    pub unit: S,
    pub values: [f64; 12],
}
impl Sweep {
    pub fn result_at(&self, x: usize, y: usize) -> f64 {
        self.values[y * 4 + x]
    }
    pub fn trend(&self, x: usize, y: usize) -> usize {
        let base = self.result_at(0, y);
        let current = self.result_at(x, y);
        if current < base {
            0
        } else if current > base {
            2
        } else {
            1
        }
    }
}
pub struct Topic {
    pub key: S,
    pub stage: usize,
    pub unit: S,
    pub artifact: S,
    pub experiment: Option<Sweep>,
}
pub static TOPICS: LazyLock<Vec<Topic>> = LazyLock::new(|| {
    fn list<const N: usize>(s: S) -> [S; N] {
        crate::dataset::fixed(s.split(','))
    }
    INDEX
        .lines()
        .map(|row| {
            let mut fields = row.split('|');
            let mut get = || fields.next().unwrap();
            let key = get();
            let stage = get().parse::<usize>().unwrap() - 1;
            let unit = get();
            let artifact = get();
            let a = get();
            let experiment = (a != "-").then(|| Sweep {
                a,
                x: list(get()),
                b: get(),
                y: list(get()),
                result: get(),
                unit: get(),
                values: list(get()).map(|s| s.parse().unwrap()),
            });
            Topic {
                key,
                stage,
                unit,
                artifact,
                experiment,
            }
        })
        .collect()
});
pub fn span(stage: usize) -> Range<usize> {
    TOPICS.partition_point(|t| t.stage < stage)..TOPICS.partition_point(|t| t.stage <= stage)
}
pub fn code(i: usize) -> String {
    let stage = TOPICS[i].stage;
    format!("{:02}.{:02}", stage + 1, i + 1 - span(stage).start)
}

pub static FIGURES: LazyLock<Vec<[S; 3]>> = LazyLock::new(|| {
    let figures = include_str!("../data/figures.txt")
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let [key, drawing, prompt, reason] = crate::dataset::fixed(line.split('|'));
            assert_eq!(key, TOPICS[i].key);
            [drawing, prompt, reason]
        })
        .collect::<Vec<_>>();
    assert_eq!(figures.len(), COUNT);
    figures
});

/// Ask for every feasible input on a different row, including ties at the boundary.
pub struct Inverse {
    pub row: usize,
    pub limit: f64,
    pub upper: bool,
    pub feasible: u8,
}
impl Sweep {
    pub fn inverse(&self, active_y: usize, seed: usize) -> Inverse {
        for shift in 1..=3 {
            let row = (active_y + shift) % 3;
            let mut values = std::array::from_fn::<_, 4, _>(|x| self.result_at(x, row));
            values.sort_by(f64::total_cmp);
            let upper = seed.is_multiple_of(2);
            let cuts: Vec<_> = (0..3).filter(|k| values[*k] < values[*k + 1]).collect();
            if cuts.is_empty() {
                continue;
            }
            let i = cuts[(seed / 2) % cuts.len()];
            let limit = values[i + usize::from(!upper)];
            let mut feasible = 0;
            for k in 0..4 {
                let v = self.result_at(k, row);
                if if upper { v <= limit } else { v >= limit } {
                    feasible |= 1 << k;
                }
            }
            return Inverse {
                row,
                limit,
                upper,
                feasible,
            };
        }
        unreachable!("validated sweep must vary with x")
    }
}

/// A counterfactual tied to this exact figure. Reveal the reasoning after the learner predicts.
pub struct Transfer {
    pub question: S,
    pub path: [S; 3],
    pub trap: S,
    pub why: S,
}
pub static TRANSFERS: LazyLock<Vec<Transfer>> = LazyLock::new(|| {
    let rows: Vec<_> = include_str!("../data/transfer.txt")
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let [key, question, path, trap, why] = crate::dataset::fixed(line.split('|'));
            assert_eq!(key, TOPICS[i].key);
            let path = crate::dataset::fixed(path.split('>'));
            Transfer {
                question,
                path,
                trap,
                why,
            }
        })
        .collect();
    assert_eq!(rows.len(), COUNT);
    rows
});
