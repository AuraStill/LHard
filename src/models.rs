use crate::{course::S, labs::Simulator};
use std::f64::consts::TAU;
pub const SAMPLES: [S; 3] = ["101111000", "110110000", "111000111"];
pub fn debounce(x: usize, n: usize) -> (Vec<bool>, Vec<usize>) {
    let mut pressed = false;
    let mut run = 0;
    let mut edges = Vec::new();
    let mut states = Vec::new();
    for (i, v) in SAMPLES[x].bytes().enumerate() {
        let active = v == b'1';
        run = if active == pressed { 0 } else { run + 1 };
        if run == n {
            pressed = active;
            if pressed {
                edges.push(i + 1);
            }
            run = 0;
        }
        states.push(pressed);
    }
    (states, edges)
}
/// Eight accesses alternate between addresses 0 and B on a cold direct-mapped
/// cache. Equal blocks hit immediately, different blocks may occupy the same line.
pub fn cache(size: usize, block: usize, other: usize) -> [bool; 8] {
    let number = other / block;
    let conflict = number.is_multiple_of(size / block);
    std::array::from_fn(|i| i > 0 && (number == 0 || (i >= 2 && !conflict)))
}
pub fn road(x: f64) -> f64 {
    2.0 * (x / 8.).sin()
}
pub struct Track {
    pub trace: Vec<(f64, f64)>,
    pub status: S,
    pub error: f64,
    pub stops_at: f64,
}
pub fn track([base, k, time, fault]: [f64; 4]) -> Track {
    let (mut x, mut y, mut heading) = (0f64, 0f64, 0f64);
    let last = (time * 50.) as usize;
    let mut trace = Vec::with_capacity(last + 1);
    trace.push((x, y));
    let mut error = 0f64;
    let mut status = "跟踪";
    let mut stops_at = time;
    for i in 0..=last {
        let read = |offset: f64| {
            let sx = x + 4. * heading.cos() - offset * heading.sin();
            let sy = y + 4. * heading.sin() + offset * heading.cos();
            (-0.5 * (sy - road(sx)).powi(2)).exp()
        };
        let (l, r) = (read(0.85), read(-0.85));
        if i >= 100 && fault != 0. {
            status = ["跟踪", "丢线锁停", "超时锁停", "障碍锁停"][fault as usize];
        } else if l + r < 0.18 {
            status = "丢线锁停";
        }
        if status != "跟踪" {
            stops_at = i as f64 / 50.;
            break;
        }
        if i == last {
            break;
        }
        let turn = k * (l - r);
        let left = (base - turn).clamp(0., 15.);
        let right = (base + turn).clamp(0., 15.);
        let delta = (right - left) / 12. * 0.02;
        heading += delta * 0.5;
        x += 0.01 * (right + left) * heading.cos();
        y += 0.01 * (right + left) * heading.sin();
        heading += delta * 0.5;
        error = error.max((y - road(x)).abs());
        trace.push((x, y));
    }
    Track {
        trace,
        status,
        error,
        stops_at,
    }
}
fn units(v: f64, u: S) -> String {
    format!("{v:.3} {u}")
}
impl Simulator {
    pub fn more_readings(&self) -> [(S, String); 3] {
        let [a, b, c, _] = self.values();
        let x = self.positions()[0];
        let v = |x| units(x, "V");
        let ma = |x| units(x, "mA");
        let ms = |x| units(x, "ms");
        let cm = |x| units(x, "cm");
        let mw = |x| units(x, "mW");
        match self.lab().key {
            "meter" => [("红笔电位", v(a)), ("黑笔电位", v(b)), ("显示", v(a - b))],
            "led" => {
                let i = (a - b).max(0.) * 1000. / c;
                [
                    ("正向电流", ma(i)),
                    ("电阻功率", mw(i * i * c / 1000.)),
                    ("灯功率", mw(i * b)),
                ]
            }
            "filter" => [
                ("截止频率", units(1000. / (TAU * a * b), "Hz")),
                (
                    "输出峰值",
                    v(1. / (1. + (TAU * c * a * b / 1000.).powi(2)).sqrt()),
                ),
                ("升到 2 V", ms(a * b * 3f64.ln())),
            ],
            "mos" => {
                let i = 5. * c / (a + b);
                [
                    ("漏极电流", ma(i * 1000.)),
                    ("开关压降", v(5. - a * i)),
                    ("导通损耗", mw(i * i * b * 1000.)),
                ]
            }
            "amp" => {
                let goal = a * (1. + b / c);
                let out = goal.min(3.3);
                [
                    ("目标输出", v(goal)),
                    ("实际模型", v(out)),
                    ("负端", v(out * c / (b + c))),
                ]
            }
            "debounce" => {
                let (_, e) = debounce(x, b as usize);
                [
                    ("按下事件", e.len().to_string()),
                    (
                        "首次确认拍",
                        e.first().map_or("无".to_owned(), |i| i.to_string()),
                    ),
                    ("确认窗口跨度", ms((b - 1.) * c)),
                ]
            }
            "cache" => {
                let h = cache(a as usize, b as usize, c as usize)
                    .iter()
                    .filter(|t| **t)
                    .count();
                [
                    ("总行数", (a / b).to_string()),
                    ("失效次数", (8 - h).to_string()),
                    ("命中率", format!("{} %", 12.5 * h as f64)),
                ]
            }
            "pull" => {
                let u = 3.3 * b / (a + b) * (1. - c);
                [
                    ("引脚", v(u)),
                    ("上拉电流", ma((3.3 - u) / a)),
                    (
                        "输入",
                        if u <= 0.8 {
                            "低"
                        } else if u >= 2. {
                            "高"
                        } else {
                            "未保证"
                        }
                        .into(),
                    ),
                ]
            }
            "bypass" => [
                ("电容掉压", units(10. / a, "mV")),
                ("电感压差", units(10. * b / c, "mV")),
                ("保持段电荷", "10 nC".into()),
            ],
            "pitch" => [
                ("实际跨度", units((a - 1.) * 2.54, "mm")),
                ("图纸跨度", units((a - 1.) * b, "mm")),
                ("末孔偏移", units((a - 1.) * (b - 2.54), "mm")),
            ],
            "encoder" => [
                ("位移", cm(0.03 * a)),
                ("速度", units(30. * a / b, "cm/s")),
                ("一格对应", units(30. / b, "cm/s")),
            ],
            "track" => {
                let t = self.trajectory();
                [
                    ("状态", t.status.into()),
                    ("最大偏差", cm(t.error)),
                    ("运动时长", units(t.stops_at, "s")),
                ]
            }
            "brake" => [
                ("延迟距离", cm(a * b / 1000.)),
                ("减速距离", cm(a * a / (2. * c))),
                ("总距离", cm(a * b / 1000. + a * a / (2. * c))),
            ],
            "yield" => {
                let pass = (a * b / 100.).floor();
                [
                    ("直通率", format!("{} %", 100. - 2.5 * a)),
                    ("返修合格", format!("{pass} 块")),
                    ("最终良率", format!("{} %", 100. - 2.5 * (a - pass))),
                ]
            }
            _ => unreachable!(),
        }
    }
    pub fn more_goal(&self) -> (S, bool) {
        let [a, b, c, d] = self.values();
        match self.lab().key {
            "meter" => ("红笔放到中点，得到 −1.5 V。", a == 1.5 && b == 3.),
            "led" => (
                "3.3 V、灯压降 1.8 V，找出可使正向电流不超过 4 mA 的最小可选阻值。",
                a == 3.3 && b == 1.8 && c == 470.,
            ),
            "filter" => (
                "1 kHz 下输出幅度小于 20%，且升到 2 V 用时低于 1.1 ms。",
                c == 1000. && (0.8..1.001).contains(&(a * b)),
            ),
            "mos" => (
                "让导通电流为 500 mA 且开关损耗 50 mW。",
                a == 9.8 && b == 0.2 && c == 1.,
            ),
            "amp" => ("输入 1.5 V，让线性输出为 3 V。", a == 1.5 && b == c),
            "debounce" => (
                "第一组序列，采样周期 2 ms，首次按下在第 5 拍且只触发一次。",
                a == 0. && b == 3. && c == 2.,
            ),
            "cache" => (
                "容量 64 B，地址 B 为 80，找出让八次访问全部失效的块长。",
                a == 64. && c == 80. && b == 32.,
            ),
            "pull" => (
                "模拟按键松开但被误判为低，漏电路径为 10 kΩ。",
                b == 10. && c == 0. && 3.3 * b / (a + b) <= 0.8,
            ),
            "bypass" => (
                "上升用 1 ns，使电容掉压和电感压差各自不超过 20 mV。",
                c == 1. && a >= 0.5 && b <= 2.,
            ),
            "pitch" => ("画一排 20 针，让末孔偏移为零。", a == 20. && b == 2.54),
            "encoder" => (
                "用 50 ms 窗口得到 −6 cm/s 反向速度。",
                b == 50. && a == -10.,
            ),
            "track" => (
                "无故障，基速 6 cm/s，连续跟踪 8 秒且最大偏差小于 1 cm。",
                a == 6. && c == 8. && d == 0. && {
                    let t = self.trajectory();
                    t.error < 1. && t.status == "跟踪"
                },
            ),
            "brake" => (
                "初速 20 cm/s、减速度 40 cm/s²，让模型停距恰好为 8 cm。",
                a == 20. && c == 40. && b == 150.,
            ),
            "yield" => ("首次通过率 85%，最终良率 100%。", a == 6. && b == 100.),
            _ => unreachable!(),
        }
    }
}
