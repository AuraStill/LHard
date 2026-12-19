use crate::{course::S, layout};
use std::sync::LazyLock;
pub const NETS: [S; 4] = ["未分配", "3V3", "LED_A", "GND"];
pub fn check_indicator(pins: [usize; 8]) -> Result<(), S> {
    if pins.contains(&0) {
        return Err("还有悬空引脚。先给电源、返回端命名，再沿电流方向核对。");
    }
    if pins[0] == pins[1] {
        return Err("输入正负落在同一网络，形成短路。禁止接电。");
    }
    if pins[0] != 1 || pins[1] != 3 {
        return Err("J1 输入极性或网名不符合合同。先查 1 脚的观察面。");
    }
    if pins[2] == pins[3] || pins[5] == pins[0] {
        return Err("检查限流路径。阳极不能绕过 R1 直接连到输入。");
    }
    if pins[4] == pins[5] {
        return Err("灯的两个引脚等电位，跨灯没有压差。");
    }
    if pins[4] == 2 && pins[5] == 3 {
        return Err("LED 反向。按本题的物料定义核查阴极 K。");
    }
    if pins[6] != pins[5] || pins[7] != pins[4] {
        return Err("测量口没有按极性跨在 LED 上。沿 J2 的正、负端分别追线。");
    }
    if (0..8).any(|p| pins[p] != layout::net(0, p)) {
        return Err("逐段检查 J1 → R1 → D1 → 返回。R1.1 在本图中约定为输入侧。");
    }
    Ok(())
}

pub const FRAMES: usize = 15;
pub const SCENES: [S; 5] = ["正常", "丢线", "陈旧", "左轮断线", "停止触点"];
pub const STATES: [S; 7] = [
    "待命",
    "运行",
    "输入无效",
    "丢线",
    "停止请求",
    "反馈异常",
    "超时",
];
pub type Sample = [f32; 15];
pub static TRACES: LazyLock<Vec<Sample>> = LazyLock::new(|| {
    let rows: Vec<_> = include_str!("../data/generated/traces.csv")
        .lines()
        .map(|row| crate::dataset::fixed(row.split(',')).map(|s| s.parse().unwrap()))
        .collect();
    assert_eq!(rows.len(), SCENES.len() * FRAMES);
    rows
});

#[test]
fn test_contract_and_controller_traces() {
    let mut valid = 0;
    for mask in 0..65536 {
        let pins = std::array::from_fn(|p| (mask >> (2 * p)) & 3usize);
        if check_indicator(pins).is_ok() {
            assert_eq!(pins, [1, 3, 1, 2, 3, 2, 2, 3]);
            valid += 1;
        }
    }
    assert_eq!(valid, 1);
    for (scene, rows) in TRACES.chunks_exact(FRAMES).enumerate() {
        let cut = rows.iter().position(|r| r[7] == 0. && r[8] == 0.);
        assert_eq!(cut, [None, Some(2), Some(2), Some(4), Some(2)][scene]);
        for (n, f) in rows.iter().enumerate() {
            assert_eq!(f[0], (4900 + n * 50) as f32);
            if cut.is_some_and(|t| n >= t) {
                assert_eq!(f[7] + f[8], 0.);
            }
        }
        if let Some(c) = cut {
            assert!(rows[c + 1][10] > 0.);
        }
    }
}

pub static ROUTES: LazyLock<Vec<[f32; 4]>> = LazyLock::new(|| {
    let rows: Vec<_> = include_str!("../data/generated/routes.csv")
        .lines()
        .map(|row| crate::dataset::fixed(row.split(',')).map(|s| s.parse().unwrap()))
        .collect();
    assert_eq!(rows.len(), 482);
    rows
});

#[test]
fn same_controller_different_course() {
    assert!(ROUTES[..241].iter().all(|p| p[3].abs() < 3.));
    assert_eq!(
        ROUTES[241..].iter().find(|p| p[3].abs() > 10.).unwrap()[0],
        11000.
    );
    assert_eq!(ROUTES[481][3], -18.074);
}

// Precomputed on the host with the same C code as the project, not a second PI implementation.
static FIRST_FRAMES: &[u8; 1600 * 6] = include_bytes!(concat!(env!("OUT_DIR"), "/frames.bin"));

pub fn first_frame([l, r, a, b, m]: [usize; 5]) -> [usize; 11] {
    let offset = ((((l * 5 + r) * 4 + a) * 4 + b) * 4 + m) * 6;
    let [state, tl, tr, dl, dr, armed] = std::array::from_fn(|j| FIRST_FRAMES[offset + j] as usize);
    [l, r, a, b, m, state, tl, tr, dl, dr, armed]
}

pub fn corners(r: f64) -> [f64; 2] {
    [900. / (r * 1.05), 1500. / (r * 0.95)]
}

#[test]
fn independent_first_frame_oracle() {
    for line in include_str!("../data/generated/first_frame.csv").lines() {
        let row = crate::dataset::fixed(line.split(',')).map(|s| s.parse::<usize>().unwrap());
        let [l, r, a, b, m, state, tl, tr, dl, dr, armed] = row;
        assert_eq!(first_frame([l, r, a, b, m]), row);
        let [x, y] = [l, r].map(|n| [0, 200, 500, 800, 1000][n]);
        let expected = match m {
            2 => 4,
            1 => 6,
            _ if !(250..=1750).contains(&(x + y)) => 3,
            3 => 0,
            _ => 1,
        };
        assert_eq!(state, expected);
        if state == 1 {
            let turn = (x - y) * 3 / 100;
            assert_eq!([tl as i32, tr as i32], [60 - turn, 60 + turn]);
            for (speed, n, duty) in [(tl, a, dl), (tr, b, dr)] {
                let e = speed.saturating_sub(n * 30);
                assert_eq!(duty, e * 2 + e / 20);
            }
            assert_eq!(armed, 1);
        } else {
            assert_eq!([tl, tr, dl, dr, armed], [0; 5]);
        }
    }
    assert_eq!(first_frame([3, 1, 1, 1, 0])[6..10], [42, 78, 24, 98]);
}
#[test]
fn both_ends_of_resistor_tolerance() {
    for r in [680., 750., 820., 910., 1000., 1200.] {
        let [lo, hi] = corners(r);
        assert_eq!(lo >= 0.8 && hi <= 2., (820.0..=1000.0).contains(&r));
    }
}

// Ideal 3.3 V, 1 kΩ, fixed 1.8 V LED drop when conducting, infinite impedance meter.
// Each column matches BOARDS[0] pin order. The fault board never edits the learner's board.
const MILLIVOLTS: [[i32; 8]; 3] = [
    [3300, 0, 3300, 1800, 0, 1800, 1800, 0],
    [3300, 0, 3300, 1800, 0, 1800, 3300, 0],
    [3300, 0, 3300, 3300, 0, 3300, 3300, 0],
];
pub const PIN_NAMES: [S; 8] = [
    "J1.1", "J1.2", "R1.1", "R1.2", "D1.K", "D1.A", "J2.1", "J2.2",
];
pub const FAULTS: [S; 3] = ["符合图纸", "J2.1 错接输入正端", "D1 内部断路"];
pub struct Meter {
    pub red: Option<usize>,
    pub observations: Vec<(usize, usize, i32)>,
    pub answer: Option<usize>,
    pub target: usize,
}
impl Meter {
    pub fn new(seed: usize) -> Self {
        Self {
            red: None,
            observations: vec![],
            answer: None,
            target: seed % 3,
        }
    }
    pub fn touch(&mut self, pin: usize) {
        self.answer = None;
        if let Some(red) = self.red.take() {
            let row = MILLIVOLTS[self.target];
            let sample = (red, pin, row[red] - row[pin]);
            self.observations.retain(|reading| reading != &sample);
            self.observations.push(sample);
        } else {
            self.red = Some(pin)
        }
    }
    pub fn undo(&mut self) {
        self.answer = None;
        if self.red.take().is_none() {
            self.observations.pop();
        }
    }
    /// First pair of probes on which a candidate disagrees, in millivolts.
    pub fn counterexample(&self, candidate: usize) -> Option<(usize, usize, i32, i32)> {
        let net = MILLIVOLTS[candidate];
        self.observations.iter().find_map(|&(r, b, measured)| {
            let expected = net[r] - net[b];
            (expected != measured).then_some((r, b, expected, measured))
        })
    }
    pub fn possible(&self) -> usize {
        (0..FAULTS.len())
            .filter(|&k| self.counterexample(k).is_none())
            .count()
    }
}

#[test]
fn measurements_can_be_reconsidered() {
    let mut meter = Meter::new(1);
    for pin in [6, 7, 2, 3] {
        meter.touch(pin);
    }
    assert_eq!(meter.counterexample(0), Some((6, 7, 1800, 3300)));
    assert_eq!(meter.counterexample(1), None);
    assert_eq!(meter.counterexample(2), Some((2, 3, 0, 1500)));
    meter.answer = Some(1);
    meter.touch(4);
    meter.undo();
    assert_eq!(meter.possible(), 1);
    assert_eq!(meter.answer, None);
    meter.undo();
    assert_eq!(meter.possible(), 2);
    meter.undo();
    assert_eq!(meter.possible(), 3);
    for pin in [0, 1, 3, 2, 0, 1] {
        meter.touch(pin);
    }
    assert_eq!(meter.observations, vec![(3, 2, -1500), (0, 1, 3300)]);
    for target in 0..3 {
        for red in 0..8 {
            for black in 0..8 {
                let mut check = Meter::new(target);
                check.touch(red);
                check.touch(black);
                assert!(check.counterexample(target).is_none());
                check.touch(black);
                check.touch(red);
                assert_eq!(
                    check.observations[0].2,
                    -check.observations.last().unwrap().2
                );
            }
        }
    }
}
#[test]
fn meter_inference() {
    for k in 0..3 {
        let mut meter = Meter::new(k);
        for p in [0, 1, 1, 0] {
            meter.touch(p)
        }
        assert_eq!(meter.possible(), 3);
        assert_eq!(meter.observations[1].2, -3300);
        for p in [6, 7] {
            meter.touch(p)
        }
        assert_eq!(meter.possible(), if k == 0 { 1 } else { 2 });
        for p in [2, 3] {
            meter.touch(p)
        }
        assert_eq!(meter.possible(), 1);
        assert_eq!(meter.observations[3].2, if k == 2 { 0 } else { 1500 });
    }
}
