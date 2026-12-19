// Linked design constraints. All limits are teaching specifications.
use crate::course::S;
pub struct Review {
    pub title: S,
    pub task: S,
    pub assumptions: S,
    pub controls: [(S, &'static [f64]); 3],
    pub calculate: fn([f64; 3]) -> [Check; 4],
}
pub struct Check(pub S, pub f64, pub S, pub f64, pub S);
impl Check {
    pub fn passed(&self) -> bool {
        self.1 <= self.3 + 1e-9
    }
}
impl Review {
    pub fn evaluate(&self, selection: [usize; 3]) -> [Check; 4] {
        (self.calculate)(std::array::from_fn(|i| self.controls[i].1[selection[i]]))
    }
}
pub const DESIGNS: [Review; 2] = [
    Review {
        title: "载板评审 · 三个外接模块",
        task: "同一 I²C 总线上必须同时挂三个模块。只允许改变载板附加上拉和 LED 限流值。找一组全部通过的参数，再解释为何只增强上拉会失败。",
        assumptions: "假设每根总线基础 100 pF，每模块增加 50 pF 并自带 4.7 kΩ 上拉。附加值 0 代表不装。电阻均 ±5%，电源固定 3.3 V，低电平验算点 0.4 V。红灯 Vf 下界 1.8 V。以下限值是本练习的设计目标。",
        controls: [
            ("模块数量", &[1., 2., 3.]),
            ("附加上拉 kΩ", &[0., 1., 2.2, 3.3, 4.7, 6.8, 10.]),
            ("LED 电阻 Ω", &[330., 680., 820., 1000.]),
        ],
        calculate: |[n, r, led]| {
            let parallel = 1. / (n / 4.7 + if r == 0. { 0. } else { 1. / r });
            [
                Check(
                    "缺少的模块",
                    3. - n,
                    "个",
                    0.,
                    "接入三个模块才满足功能，减少模块不能作为最终解。",
                ),
                Check(
                    "最慢上升",
                    0.8473 * parallel * 1.05 * (100. + 50. * n),
                    "ns",
                    300.,
                    "上拉取正偏差。缩小等效电阻能缩短 RC 上升时间。",
                ),
                Check(
                    "单线灌电流",
                    2.9 / (parallel * 0.95),
                    "mA",
                    2.5,
                    "上拉取负偏差。电阻越小，低电平所需灌电流越大。",
                ),
                Check(
                    "最大灯电流",
                    1500. / (0.95 * led),
                    "mA",
                    2.,
                    "电阻取负偏差，用电源减最小正向压降。",
                ),
            ]
        },
    },
    Review {
        title: "底盘评审 · 快速通过小弯道",
        task: "同时满足最低巡航速度、外轮限速、轮速分辨率和故障停距。换编码器或延长测速窗，比较代价。只在模型中设计，不能直接套用台架控制器的周期。",
        assumptions: "固定轮距 120 mm、弯道中心半径 90 mm、轮周 180 mm。直线故障假设连续三窗检测，额外延迟 20 ms，之后按 250 mm/s² 匀减速。未计滑移、斜坡、调度超期与传感器误差。",
        controls: [
            ("巡航 mm/s", &[40., 60., 80., 100., 120.]),
            ("窗口 ms", &[20., 50., 75., 100.]),
            ("每轮计数", &[180., 300., 600., 1200.]),
        ],
        calculate: |[v, window, ticks]| {
            [
                Check(
                    "距最低速度",
                    (80. - v).max(0.),
                    "mm/s",
                    0.,
                    "目标至少 80 mm/s。仅降低速度虽然缩短停距，却违反了任务要求。",
                ),
                Check(
                    "外轮速度",
                    v * 150. / 90.,
                    "mm/s",
                    150.,
                    "外轮半径 150 mm。按半径比反推中心速度上限。",
                ),
                Check(
                    "一格速度",
                    180000. / (ticks * window),
                    "mm/s",
                    5.,
                    "更长的采样窗提高低速分辨率，也会延长故障检测。",
                ),
                Check(
                    "直线停距",
                    v * (3. * window + 20.) / 1000. + v * v / 500.,
                    "mm",
                    28.,
                    "先算最坏检测期间的行程，再加匀减速距离。",
                ),
            ]
        },
    },
];
