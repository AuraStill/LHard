//! Lab contracts and numerical models. All positions belong to one simulator.
use crate::course::S;
use std::{cell::OnceCell, rc::Rc};

pub struct Knob {
    pub name: S,
    pub values: &'static [f64],
    pub unit: S,
}
pub struct Lab {
    pub key: S,
    pub title: S,
    pub intro: S,
    pub knobs: &'static [Knob],
    pub init: [usize; 4],
}
macro_rules! lab{
($key:literal,$name:literal,$hint:literal,$init:expr,$($label:literal:$unit:literal[$($v:expr),+]),*)=>{
Lab{key:$key,title:$name,intro:$hint,init:$init,knobs:&[$(Knob{name:$label,values:&[$($v as f64),+],unit:$unit}),*]}}
}
pub const LABS: &[Lab] = &[
    lab!("ohm","欧姆定律","改变电压和电阻，观察电流与发热功率。断开开关后，电源仍维持端电压。",[2,4,1,0],"电源":"V"[1,1.5,3,3.3,5,9,12],"电阻":"Ω"[100,220,330,470,1000,2000,3300,4700,10000],"开关":""[0,1]),
    lab!("divider","带载分压","理想 3 V 电源，上臂 R1、下臂 R2。负载 RL 与下臂并联。比较空载和带载输出。",[1,1,0,0],"上臂 R1":"kΩ"[0.5,1,2,5,10,20],"下臂 R2":"kΩ"[0.5,1,2,5,10,20],"负载 RL":"kΩ"[0,1,2,5,10,100]),
    lab!("rc","RC 充电曲线","3 V 阶跃输入，电容初始电压为零。横轴为 0 至 5τ，纵轴为 0 至 3 V，黄点为观测时刻。",[2,1,3,0],"电阻":"kΩ"[0.1,0.5,1,2,5,10],"电容":"μF"[0.1,1,2,10,100],"观测时间":"τ"[0,0.25,0.5,1,2,3,4,5]),
    lab!("adc","ADC 量化","理想单极性转换器，参考电压 3.3 V，向下取整并饱和。输出为整数码，重建取格子下沿。",[4,3,0,0],"模拟输入":"V"[0,0.1,0.3,0.8,1,1.65,1.8,2,2.5,3,3.3],"分辨率":"bit"[3,4,8,10,12,16]),
    lab!("logic","逻辑门与真值表","切换 A、B、S。MUX 用 S 选通 A 或 B，MAJ 对三位做多数表决。高亮行与当前输入一致。",[1,0,0,0],"输入 A":""[0,1],"输入 B":""[0,1],"控制 S":""[0,1],"门类型":""[0,1,2,3,4,5]),
    lab!("adder","四位加法器","同时观察无符号进位 C 和补码溢出 V。输出只保留低四位，最低位的输入进位为 0。",[7,1,0,0],"操作数 A":""[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],"操作数 B":""[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]),
    lab!("timing","静态时序检查","同钟零偏斜模型。固定最大 tCQ 为 1 ns，建立要求 1 ns，保持要求 0.5 ns。最短延迟含 tCQ。",[2,3,2,0],"时钟周期":"ns"[5,8,10,12,16,20,40],"最长组合":"ns"[1,2,4,7,8,9,12,18],"最短总延迟":"ns"[0.1,0.3,0.5,0.8,1]),
    lab!("cpu","八位 CPU 单步机","每次执行一条指令。高亮行指示当前 PC，A 是累加器，OUT 是独立输出寄存器。",[0;4],"程序":""[0,1]),
    lab!("pwm","PWM 脉冲发生器","0 至 3.3 V 理想输出，图中始终显示两个周期。观察频率、脉宽和平均值之间的关系。",[2,3,0,0],"频率":"Hz"[50,100,1000,2000,10000,20000],"占空比":"%"[0,10,25,50,75,90,100]),
    lab!("rail","线性稳压与散热","假设输出恒为 3.3 V，环境 35 °C，忽略静态电流。仅用于估算，未模拟过温保护和实际封装。",[1,1,1,0],"输入电压":"V"[4.2,5,6,9,12],"负载":"mA"[10,100,200,300,500,800],"热阻":"°C/W"[50,100,150,200]),
    lab!("line","传输线反射","无损 50 Ω 线，1 V 入射阶跃，传播速度 20 cm/ns。只计算首次到达和首个回波时间。",[3,2,0,0],"负载":"Ω"[0,25,50,100,150,-1],"线长":"cm"[5,10,20,40,80,100]),
    lab!("robot","差速小车轨迹","初始车头向右，轮距 12 cm。图中每格 10 cm，黄色箭头为终点朝向。模型假设无打滑、恒定轮速。",[3,4,2,0],"左轮速度":"cm/s"[-12,-6,0,6,12],"右轮速度":"cm/s"[-12,-6,0,6,12],"行驶时间":"s"[0.5,1,2,3,4,5,6]),
    lab!("control","PI 轮速闭环","目标为 0.6，图中黄线为目标，另一条线为归一化轮速。采样 20 ms，共 4 s。一阶模型仅用于比较趋势。",[2,0,0,0],"比例 Kp":""[0,0.5,1,2,4,8],"积分 Ki":"/s"[0,0.5,1,2,4,8],"反馈延迟":"ms"[0,20,60,100,200]),
    lab!("quality","零失败置信上限","只适用于独立、同分布、零失败的二项试验。零失败不意味着零风险，重复同一次仿真不满足前提。",[1,0,0,0],"独立试验":"次"[10,30,100,299,300,1000,3000,10000],"置信度":"%"[90,95,99]),
    lab!("meter","万用表与节点","两只相等电阻跨 3 V。A 是正端，B 为中点，C 为负端。移动两支表笔，模拟理想直流电压档。",[1,2,0,0],"红表笔":""[3,1.5,0],"黑表笔":""[3,1.5,0]),
    lab!("led","限流与功率","正向 LED 采用固定压降近似。忽略引脚内阻，只用来检查电流上界，不推算亮度。",[2,1,2,0],"电源":"V"[1.5,3,3.3,5],"正向压降":"V"[1.8,1.9,2.1,2.8],"电阻":"Ω"[220,330,470,680,1000,2000]),
    lab!("filter","低通的两种代价","输入正弦的峰值为 1 V。黄线为输入，主题色为稳态输出。另测 3 V 阶跃到 2 V 的时间。",[2,1,2,0],"电阻":"kΩ"[0.1,0.5,1,2,5],"电容":"μF"[0.1,1,2,5,10],"频率":"Hz"[10,100,159,500,1000,5000]),
    lab!("mos","低侧开关损耗","5 V 理想电源、纯电阻负载。只比较开路和指定导通电阻。未模拟开关过渡、感性负载或温升。",[3,2,1,0],"负载":"Ω"[1,5,9.8,100,1000],"导通电阻":"Ω"[0.02,0.1,0.2,0.5],"开关":""[0,1]),
    lab!("amp","反馈与饱和","理想同相放大器，输出限在 0 至 3.3 V。观察输出限幅后，反馈端能否继续跟随输入。",[1,2,1,0],"正端":"V"[0.1,0.6,0.9,1.1,1.5,2,3],"反馈 Rf":"kΩ"[0.5,1,2,3,5,10],"接地 Rg":"kΩ"[0.5,1,2,5]),
    lab!("debounce","按键消抖时序","高表示按下。上轨是原始样本，下轨是确认状态。初始松开，连续 N 个相反样本才改变状态。",[0,0,1,0],"输入序列":""[0,1,2],"连续 N":"次"[1,2,3,4],"采样周期":"ms"[1,2,5,10]),
    lab!("cache","直接映射缓存","冷启动。交替读取地址 0 和 B 共 8 次。每格是一次访存，H 为命中，M 为失效。地址按字节计。",[1,1,1,0],"容量":"B"[32,64,128],"块长":"B"[8,16,32],"地址 B":"B"[4,16,32,64,80,144]),
    lab!("pull","按键上拉与漏电","3.3 V 经上拉电阻到输入。以对地电阻模拟漏电，按下时理想接地。低门槛 0.8 V，高门槛 2.0 V。",[1,3,0,0],"上拉":"kΩ"[1,10,47,100],"漏电路径":"kΩ"[1,10,100,1000],"按键":""[0,1]),
    lab!("bypass","去耦电容的瞬态","10 mA 负载从零匀升至峰值，随后保持 1 μs。比较保持段理想电容掉压与上升段电感压差，分别估算。",[1,2,1,0],"电容":"μF"[0.01,0.1,1,10],"回路电感":"nH"[1,2,5,10,20],"上升时间":"ns"[1,2,5,10]),
    lab!("pitch","排针封装校核","实物针距 2.54 mm。将第一孔对齐，比较最后一孔的中心偏移。图中上下两排分别是实物与图纸，固定为同一比例。",[2,1,0,0],"引脚":"个"[4,8,10,20],"设计间距":"mm"[1.27,2,2.5,2.54,2.6]),
    lab!("encoder","编码器计数窗口","每轮 600 计数，有效轮周 18 cm，向前为正。用正负计数与窗口长度观察量化和延迟。",[4,2,0,0],"增量":"次"[-30,-10,-1,0,1,5,10,30],"窗口":"ms"[10,20,50,100,200]),
    lab!("track","双探头循迹闭环","轮距 12 cm，前视 4 cm。每 20 ms 根据左右模拟黑度差修正轮速。黄线为弯道，主题色为车体轨迹。选择故障会在 2 s 时触发锁停，不计惯性。",[1,0,2,0],"基速":"cm/s"[4,6,9,12],"转向增益":""[0,2,4,6,8,12],"观察时长":"s"[1,2,4,6,8],"故障":""[0,1,2,3]),
    lab!("brake","延迟与停车距离","先匀速等待，再匀减速至静止。图中黄段表示延迟，主题色为减速段。参数为假设，禁止直接当作实车安全距离。",[2,2,1,0],"初速度":"cm/s"[5,10,20,30],"总延迟":"ms"[0,50,100,150,300],"减速度":"cm/s²"[20,40,50,100]),
    lab!("yield","生产批次与复测","固定投入 40 块，返修成功数按首次失败数的比例向下取整。区分原始故障与最终交付。",[2,1,0,0],"首次失败":"块"[0,2,4,6,8,10],"返修成功率":"%"[0,25,50,75,100]),
];
type Pose = (f64, f64, f64);

/// Share numerical samples with the plot, meters and grading code. Only the
/// active model initializes its cell. GPUI canvases may outlive a knob change.
#[derive(Default)]
struct Samples {
    response: OnceCell<Rc<[f64; 201]>>,
    trajectory: OnceCell<Rc<crate::models::Track>>,
    poses: OnceCell<Rc<[Pose; 181]>>,
}

pub struct Simulator {
    pub id: usize,
    pos: [usize; 4],
    samples: Samples,
}
pub const GATES: [S; 6] = ["AND", "OR", "XOR", "NAND", "MUX", "MAJ"];
pub fn gate(k: usize, a: usize, b: usize, s: usize) -> usize {
    match k {
        0 => a & b,
        1 => a | b,
        2 => a ^ b,
        3 => 1 - (a & b),
        4 => {
            if s == 0 {
                a
            } else {
                b
            }
        }
        _ => usize::from(a + b + s >= 2),
    }
}
pub const PROGRAM: [&[S]; 2] = [
    &["LDI  3", "DEC", "JNZ  1", "OUT", "HALT"],
    &["LDI  250", "ADD  10", "OUT", "LDI  0", "HALT"],
];
#[derive(Default, Debug, PartialEq)]
pub struct Cpu {
    pub pc: usize,
    pub a: u8,
    pub output: u8,
    pub halt: bool,
}
impl Cpu {
    pub fn run(program: usize, steps: usize) -> Self {
        let mut x = Self::default();
        for _ in 0..steps {
            match PROGRAM[program][x.pc] {
                "LDI  3" => x.a = 3,
                "LDI  250" => x.a = 250,
                "LDI  0" => x.a = 0,
                "DEC" => x.a = x.a.wrapping_sub(1),
                "ADD  10" => x.a = x.a.wrapping_add(10),
                "JNZ  1" if x.a != 0 => {
                    x.pc = 1;
                    continue;
                }
                "JNZ  1" => {}
                "OUT" => x.output = x.a,
                "HALT" => {
                    x.halt = true;
                    break;
                }
                _ => unreachable!(),
            }
            x.pc += 1;
        }
        x
    }
}
pub fn pose(vl: f64, vr: f64, t: f64) -> (f64, f64, f64) {
    let (v, w) = ((vl + vr) / 2., (vr - vl) / 12.);
    let theta = w * t;
    if w == 0. {
        (v * t, 0., 0.)
    } else {
        (v / w * theta.sin(), v / w * (1. - theta.cos()), theta)
    }
}
pub fn response(kp: f64, ki: f64, lag: f64) -> [f64; 201] {
    let mut y = [0.; 201];
    let mut integral = 0.;
    for t in 0usize..200 {
        let e = 0.6 - y[t.saturating_sub((lag / 20.) as usize)];
        let u = kp * e + integral;
        if (0.0..=1.).contains(&u) || (u > 1. && e < 0.) || (u < 0. && e > 0.) {
            integral += e * ki * 0.02;
        }
        y[t + 1] = y[t] + 0.1 * (u.clamp(0., 1.) - y[t]);
    }
    y
}
impl Simulator {
    pub fn new(id: usize) -> Self {
        Self {
            id,
            pos: LABS[id].init,
            samples: Samples::default(),
        }
    }
    pub fn positions(&self) -> [usize; 4] {
        self.pos
    }

    fn change_positions(&mut self) -> &mut [usize; 4] {
        self.samples = Samples::default();
        &mut self.pos
    }
    #[cfg(test)]
    pub fn set(&mut self, index: usize, value: usize) {
        self.change_positions()[index] = value;
    }

    pub fn step_cpu(&mut self) {
        if self.lab().key == "cpu" && !Cpu::run(self.pos[0], self.pos[1]).halt {
            self.pos[1] += 1;
        }
    }

    pub fn control_response(&self) -> Rc<[f64; 201]> {
        self.samples
            .response
            .get_or_init(|| {
                let [a, b, c, _] = self.values();
                Rc::new(response(a, b, c))
            })
            .clone()
    }
    pub fn trajectory(&self) -> Rc<crate::models::Track> {
        self.samples
            .trajectory
            .get_or_init(|| Rc::new(crate::models::track(self.values())))
            .clone()
    }
    pub fn poses(&self) -> Rc<[Pose; 181]> {
        self.samples
            .poses
            .get_or_init(|| {
                let [a, b, c, _] = self.values();
                Rc::new(std::array::from_fn(|i| pose(a, b, c * i as f64 / 180.)))
            })
            .clone()
    }
    pub fn lab(&self) -> &'static Lab {
        &LABS[self.id]
    }
    pub fn values(&self) -> [f64; 4] {
        let mut out = [0.; 4];
        for (i, k) in self.lab().knobs.iter().enumerate() {
            out[i] = k.values[self.pos[i]];
        }
        out
    }
    pub fn change(&mut self, i: usize, plus: bool) {
        let n = self.lab().knobs[i].values.len();
        self.change_positions()[i] = if plus {
            (self.pos[i] + 1) % n
        } else {
            (self.pos[i] + n - 1) % n
        };
        if self.lab().key == "cpu" {
            self.pos[1] = 0
        }
    }
    pub fn label(&self, i: usize) -> String {
        let k = &self.lab().knobs[i];
        let x = k.values[self.pos[i]];
        match (k.name, x as i32) {
            ("红表笔" | "黑表笔", _) => ["A 正端", "B 中点", "C 负端"][self.pos[i]].into(),
            ("按键", _) => ["松开", "按下"][self.pos[i]].into(),
            ("故障", _) => ["无", "丢线", "超时", "障碍"][self.pos[i]].into(),
            ("输入序列", _) => crate::models::SAMPLES[self.pos[i]].into(),
            ("开关", _) => ["断开", "闭合"][self.pos[i]].into(),
            ("负载 RL", 0) | ("负载", -1) => "开路".into(),
            ("门类型", _) => GATES[self.pos[i]].into(),
            ("程序", _) => ["倒计时", "回绕加法"][self.pos[i]].into(),
            ("电阻", _) if x >= 1000. => format!("{} kΩ", x / 1000.),
            _ => format!("{x} {}", k.unit),
        }
    }
    pub fn readings(&self) -> [(S, String); 3] {
        let [a, b, c, _] = self.values();
        let [x, y, z, k] = self.pos;
        match self.lab().key {
            "ohm" => [
                ("回路电流", format!("{:.2} mA", 1000. * a / b * c)),
                ("电阻功率", format!("{:.2} mW", 1000. * a * a / b * c)),
                ("开关压降", format!("{:.2} V", a * (1. - c))),
            ],
            "divider" => {
                let r = if c == 0. { b } else { b * c / (b + c) };
                [
                    ("中点电压", format!("{:.3} V", 3. * r / (a + r))),
                    ("总电流", format!("{:.3} mA", 3. / (a + r))),
                    ("空载输出", format!("{:.3} V", 3. * b / (a + b))),
                ]
            }
            "rc" => [
                ("电容电压", format!("{:.3} V", 3. * (1. - (-c).exp()))),
                ("观测时间", format!("{:.3} ms", a * b * c)),
                (
                    "截止频率",
                    format!("{:.2} Hz", 1000. / (std::f64::consts::TAU * a * b)),
                ),
            ],
            "adc" => {
                let n = 2f64.powf(b);
                let code = (a / 3.3 * n).floor().min(n - 1.);
                [
                    ("输出码", format!("{code:.0}")),
                    ("量化步长", format!("{:.3} mV", 3300. / n)),
                    ("重建电压", format!("{:.4} V", code * 3.3 / n)),
                ]
            }
            "logic" => [
                ("输出 Y", gate(k, x, y, z).to_string()),
                ("输入 A B S", format!("{x} {y} {z}")),
                ("逻辑函数", GATES[k].into()),
            ],
            "adder" => {
                let s = (x + y) & 15;
                [
                    ("低四位", format!("{s:04b}")),
                    ("进位 C", ((x + y) >> 4).to_string()),
                    ("溢出 V", (((x ^ s) & (y ^ s)) >> 3).to_string()),
                ]
            }
            "timing" => [
                ("建立裕量", format!("{:.1} ns", a - b - 2.)),
                ("保持裕量", format!("{:.1} ns", c - 0.5)),
                (
                    "检查结果",
                    if a >= b + 2. && c >= 0.5 {
                        "通过"
                    } else {
                        "违反时序"
                    }
                    .into(),
                ),
            ],
            "cpu" => {
                let s = Cpu::run(x, y);
                [
                    ("PC", s.pc.to_string()),
                    ("累加器 A", s.a.to_string()),
                    ("输出 OUT", s.output.to_string()),
                ]
            }
            "pwm" => [
                ("平均电压", format!("{:.3} V", 3.3 * b / 100.)),
                ("高电平时间", format!("{:.1} μs", 10000. * b / a)),
                ("周期", format!("{:.2} ms", 1000. / a)),
            ],
            "rail" => {
                let p = (a - 3.3) * b / 1000.;
                [
                    ("耗散功率", format!("{p:.3} W")),
                    ("估计温升", format!("{:.1} °C", p * c)),
                    ("估计结温", format!("{:.1} °C", 35. + p * c)),
                ]
            }
            "line" => {
                let g = if a < 0. { 1. } else { (a - 50.) / (a + 50.) };
                [
                    ("反射系数", format!("{g:.3}")),
                    ("首次电压", format!("{:.3} V", 1. + g)),
                    ("往返时间", format!("{} ns", b / 10.)),
                ]
            }
            "robot" => {
                let w = (b - a) / 12.;
                [
                    ("中心速度", format!("{} cm/s", (a + b) / 2.)),
                    ("角速度", format!("{w} rad/s")),
                    ("航向变化", format!("{:.1}°", (w * c).to_degrees())),
                ]
            }
            "control" => {
                let v = self.control_response();
                [
                    ("4 s 末值", format!("{:.3}", v[200])),
                    (
                        "峰值",
                        format!("{:.3}", v.iter().copied().fold(0., f64::max)),
                    ),
                    ("末端误差", format!("{:.3}", 0.6 - v[200])),
                ]
            }
            "quality" => [
                (
                    "失败概率上限",
                    format!("{:.4} %", 100. * (1. - (1. - b / 100.).powf(1. / a))),
                ),
                ("样本数", format!("{a}")),
                ("观察失败数", "0".into()),
            ],
            _ => self.more_readings(),
        }
    }
}

impl Simulator {
    pub fn challenge(&self) -> (S, bool) {
        let [a, b, c, _] = self.values();
        let [x, y, z, k] = self.pos;
        let approx = |v: f64, w: f64| (v - w).abs() < 1e-6;
        match self.lab().key {
            "ohm" => (
                "保持 3 V，闭合回路并将电流调到 1.50 mA。",
                a == 3. && approx(1000. * a * c / b, 1.5),
            ),
            "divider" => (
                "接上 1 kΩ 负载，使用两个相同的电阻使中点为 1 V。",
                c == 1. && a == b && approx(3. / (2. + a), 1.),
            ),
            "rc" => (
                "用 2 ms 的时间常数，找出电容首次超过 1.8 V 的最早可选时刻。",
                a * b == 2. && c == 1.,
            ),
            "adc" => (
                "10 位分辨率下，找出刚好对应第 512 号码的输入。",
                b == 10. && (a / 3.3 * 1024.).floor() == 512.,
            ),
            "logic" => (
                "选择 MAJ。让 A 为 0 且表决结果为 1。",
                k == 5 && x == 0 && gate(k, x, y, z) == 1,
            ),
            "adder" => (
                "制造一次最高位有进位、补码却没有溢出的加法。",
                x + y >= 16 && ((x ^ (x + y)) & (y ^ (x + y)) & 8) == 0,
            ),
            "timing" => (
                "让建立裕量恰好为 0，保持裕量严格大于 0。",
                a == b + 2. && c > 0.5,
            ),
            "cpu" => (
                "用回绕加法程序让输出为 4，累加器为 0，运行到停机。",
                x == 1 && Cpu::run(x, y).halt,
            ),
            "pwm" => ("设置 1 kHz、250 μs 高脉宽的波形。", a == 1000. && b == 25.),
            "rail" => (
                "输入 5 V、热阻 100 °C/W 时，找出估计结温低于 85 °C 的最大可选负载。",
                a == 5. && c == 100. && b == 200.,
            ),
            "line" => (
                "使负载没有反射，且往返传播时间为 4 ns。",
                a == 50. && b == 40.,
            ),
            "robot" => (
                "让小车以 9 cm/s 的中心速度向右转，2 秒后航向减少 1 弧度。",
                a + b == 18. && c == 2. && approx(pose(a, b, c).2, -1.),
            ),
            "control" => (
                "在无延迟下，使 4 秒末端绝对误差小于 0.02，峰值不超过 0.65。",
                {
                    let v = self.control_response();
                    c == 0. && (v[200] - 0.6).abs() < 0.02 && v.iter().all(|y| *y <= 0.65)
                },
            ),
            "quality" => (
                "选 95% 置信度，找出失败率上限小于 1% 的最小可选样本量。",
                b == 95. && a == 299.,
            ),
            _ => self.more_goal(),
        }
    }
}
