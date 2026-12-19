use super::*;
use crate::practical::{STATES, corners, first_frame};

impl Studio {
    pub(super) fn signal_chain(&self, cx: &Cx) -> Div {
        let g = self.green();
        let (_, open) = self.practice.frame_lab;
        let [l, r, a, b, m] = self.practice.frame_lab.0;
        let mut v=pad()
          .child(row().gap(px(9.)).child(badge("P08",g)).child(bold("从反射探头到轮端请求",17.,INK)).child(spacer()).child(btn("default-frame","复位","review",ResetFrame,cx)))
          .child(self.para("两轮各自从零积分开始。ADC 是探头的数字读数，计数是这一窗里编码器报告的格数。先试左黑右白，再交换左右，最后让两只探头都看白底。预测哪只轮目标更快，哪些输入必须撤销请求。"))
          .child(label("新授权表示上一周期已松开，本周期按下。每窗 50 ms，每圈 180 mm、600 计数。白码 1000，黑码 3000。只计算首帧，不连接实车。",14.,SUB));
        let inputs: [(&str, &[&str]); 5] = [
            ("左 ADC", &["1000", "1400", "2000", "2600", "3000"]),
            ("右 ADC", &["1000", "1400", "2000", "2600", "3000"]),
            ("左计数", &["0", "5", "10", "15"]),
            ("右计数", &["0", "5", "10", "15"]),
            ("条件", &["新授权", "帧龄 61 ms", "停止触点", "开机已按住"]),
        ];
        for (k, (name, choices)) in inputs.iter().enumerate() {
            let mut opts = row()
                .gap(px(6.))
                .flex_wrap()
                .child(label(*name, 14., SUB).w(px(62.)));
            for (j, caption) in choices.iter().enumerate() {
                opts = opts.child(btn(
                    ("frame-input", k * 5 + j),
                    *caption,
                    if self.practice.frame_lab.0[k] == j {
                        "check"
                    } else {
                        ""
                    },
                    SetFrame(k, j),
                    cx,
                ));
            }
            v = v.child(opts);
        }
        if !open {
            return v.child(row().child(self.primary(
                "run-frame",
                "我已预测，执行一帧",
                "play",
                RunFrame,
                cx,
            )));
        }
        let [_, _, _, _, _, state, tl, tr, dl, dr, _] = first_frame(self.practice.frame_lab.0);
        let [xl, xr] = [l, r].map(|n| [0, 200, 500, 800, 1000][n]);
        let turn = (xl - xr) * 30 / 1000;
        let why = match state {
            6 => "帧龄超过 60 ms，拒绝用陈旧数据继续控制。",
            4 => "停止请求优先，清空控制状态。",
            0 => "没有新的按下沿。启动时已经按住不会获得授权。",
            3 => "两侧黑度之和在 250 至 1750 之外，按丢线处理。左右相等并不足以决定直行。",
            _ => "目标是希望达到的轮速。请求是给驱动器的千分比，数值不同不代表程序出错。",
        };
        v = v.child(rule()).child(
            row()
                .gap(px(8.))
                .child(badge(STATES[state], if state == 1 { g } else { GOLD }))
                .child(label(why, 14., SUB).flex_1().min_w_0()),
        );
        v = v.child(self.para(format!(
            "黑度 = (原始码 − 1000) ÷ 2，左 {xl}‰，右 {xr}‰，合计 {}‰。",
            xl + xr
        )));
        if state == 1 {
            v=v.child(self.para(format!("转向量 = ({xl} − {xr}) × 30 ÷ 1000 = {turn} mm/s。左轮用 60 减它，右轮用 60 加它。每一个计数相当于 0.3 mm ÷ 0.05 s = 6 mm/s。")));
        }
        let mut wheels = row().gap(px(10.));
        for (side, n, target, duty, c) in [("L 左轮", a, tl, dl, g), ("R 右轮", b, tr, dr, GOLD)]
        {
            let mut card = col()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .bg(rgb(BG))
                .p(px(13.))
                .rounded(px(6.))
                .child(bold(side, 15., c));
            for (s, value, limit) in [
                ("目标 mm/s", target, 90),
                ("计数换算 mm/s", n * 30, 90),
                ("请求 ‰", duty, 300),
            ] {
                card = card
                    .child(row().child(label(s, 13., SUB)).child(spacer()).child(mono(
                        value.to_string(),
                        15.,
                        c,
                    )))
                    .child(
                        div().w_full().h(px(6.)).bg(rgb(EDGE)).child(
                            div()
                                .h_full()
                                .bg(rgb(c))
                                .w(relative(value as f32 / limit as f32)),
                        ),
                    );
            }
            wheels = wheels.child(card);
        }
        v = v.child(wheels);
        if state != 1 {
            v=v.child(label("这里只看这一次输入。黑度和轮速是对所填数据的换算，控制器已拒绝驱动。请求归零无法证明车轮停稳，尤其不能用过期数据判断当前速度。",14.,GOLD));
        } else {
            let direction = if tl < tr {
                "左转。俯视车头朝上，右轮要走更长的外圈。"
            } else if tl > tr {
                "右转。俯视车头朝上，左轮要走更长的外圈。"
            } else {
                "直行。两轮目标相同，若反馈不同，请求仍可能不同。"
            };
            v = v
                .child(bold(format!("按目标应{direction}"), 15., g))
                .child(self.para(format!(
                "左轮误差 {} mm/s，右轮误差 {} mm/s。只改一个计数，观察目标和请求中哪一个会变。",
                tl as i32 - (a * 30) as i32,
                tr as i32 - (b * 30) as i32
            )));
            v=v.child(label("首帧取 e = 目标 − 反馈。请求 = 2e + e × 50 / 1000，整除向零截断，再限制到 0 至 300‰。速度条满量程 90 mm/s。",14.,SUB));
        }
        v.child(label(format!("对应工程包 v4/frame.c 行键  {l},{r},{a},{b},{m}。每次重新开始，无前一帧请求。连续断线请到 08.24 看回放。"),13.,DIM))
    }

    pub(super) fn tolerance(&self, cx: &Cx) -> Div {
        let g = self.green();
        let mut opts = row().flex_wrap().gap(px(8.));
        for (i, r) in [680, 750, 820, 910, 1000, 1200].into_iter().enumerate() {
            opts = opts.child(btn(
                ("res", i),
                format!("{r} Ω"),
                if self.practice.candidate == Some(r) {
                    "check"
                } else {
                    ""
                },
                Resistor(r),
                cx,
            ));
        }
        let mut v=pad().child(bold("Indicator 指示板 · 换一颗真实标称阻值",17.,g))
           .child(self.para("输入 3.1 至 3.3 V，红灯压降 1.8 至 2.2 V，电阻 ±5%。目标是任何组合都在 0.8 至 2 mA。先圈出可能合格的电阻，再逐颗试。"))
           .child(opts);
        if let Some(r) = self.practice.candidate {
            let [lo, hi] = corners(r as f64);
            let pass = lo >= 0.8 && hi <= 2.;
            let c = if pass { g } else { WARN };
            let mark = |left: f64, width: f64, col| {
                div()
                    .absolute()
                    .h_full()
                    .bg(rgb(col))
                    .left(relative((left / 2.5) as f32))
                    .w(relative((width / 2.5) as f32))
            };
            v = v
                .child(label(
                    format!(
                        "最暗　(3.1 − 2.2) V ÷ {:.2} Ω = {lo:.3} mA",
                        r as f64 * 1.05
                    ),
                    15.,
                    SUB,
                ))
                .child(label(
                    format!(
                        "最亮　(3.3 − 1.8) V ÷ {:.2} Ω = {hi:.3} mA",
                        r as f64 * 0.95
                    ),
                    15.,
                    SUB,
                ))
                .child(label(
                    "上条是允许区间，下条是候选范围。两条共用 0 至 2.5 mA 刻度。",
                    14.,
                    SUB,
                ))
                .child(
                    div()
                        .w_full()
                        .relative()
                        .h(px(12.))
                        .bg(rgb(BG))
                        .child(mark(0.8, 1.2, SUB)),
                )
                .child(
                    div()
                        .w_full()
                        .relative()
                        .h(px(12.))
                        .bg(rgb(BG))
                        .child(mark(lo, hi - lo, c)),
                )
                .child(bold(
                    if pass {
                        "两个端点都通过。再找另一颗可替代阻值，比较哪边余量更小。"
                    } else if lo < 0.8 {
                        "最暗时电流不足。检查最大阻值与最小压差。"
                    } else {
                        "最亮时超过上限。检查最小阻值与最大压差。"
                    },
                    15.,
                    c,
                ));
        }
        v.child(label(
            "下方只单独推导 2 mA 的限制。这里只选型，不修改布线台的 1 kΩ 参考物料。",
            14.,
            DIM,
        ))
    }
}

impl Studio {
    pub(super) fn probe_panel(&self, cx: &Cx) -> Div {
        use crate::practical::{FAULTS, PIN_NAMES};
        let g = self.green();
        let m = &self.meter;
        let mut v=pad().child(row().flex_wrap().gap(px(10.)).child(badge("Indicator",g)).child(bold("拿表找故障 · 隐藏样板",17.,INK)).child(spacer()).child(btn("new-specimen","换一块","review",SwapSpecimen,cx)))
      .child(self.para("拿到一块独立的模拟板。先点红笔，再点黑笔，读数为红减黑。候选有正常、测试口错接、灯开路。用测量排除另外两种后再提交。"))
      .child(label("固定输入 3.3 V，R1 为 1 kΩ，灯导通时压降恒为 1.8 V，电压表理想。图为预期连接，实测对象可能与它不同。",14.,SUB));
        let mut panel = row().gap(px(6.)).items_center();
        for (j, part) in ["J1 输入", "R1 电阻", "D1 灯", "J2 表口"]
            .iter()
            .enumerate()
        {
            let mut column = col()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .items_center()
                .child(bold(*part, 14., SUB));
            for p in [j * 2, j * 2 + 1] {
                let red = m.red == Some(p);
                column = column.child(
                    tap(
                        ("meter-pin", p),
                        row()
                            .justify_center()
                            .h(px(36.))
                            .w_full()
                            .rounded(px(6.))
                            .bg(rgb(if red { WARN } else { HI }))
                            .child(mono(PIN_NAMES[p], 15., if red { BG } else { INK })),
                        Touch(p),
                        cx,
                    )
                    .hover(|v| v.opacity(0.75)),
                );
            }
            panel = panel.child(column);
        }
        v = v
            .child(mono("J1.1 ── R1 ──●── A [D1] K ──●── J1.2", 15., g))
            .child(label(
                "R1.1 靠输入端，R1.2 靠第一个圆点。D1.A 为 2 脚，D1.K 为 1 脚。J2.1 应连第一个圆点，J2.2 应连第二个圆点。先在纸上预测两组读数。",
                14.,
                SUB,
            ))
            .child(panel)
            .child(bold(
                if m.red.is_none() {
                    "选红笔落点"
                } else {
                    "红笔已放好，选黑笔落点"
                },
                14.,
                if m.red.is_none() { g } else { WARN },
            ));
        if m.red.is_some() || !m.observations.is_empty() {
            v = v.child(row().child(btn(
                "undo-measurement",
                if m.red.is_some() {
                    "移开红笔"
                } else {
                    "撤去最近一组，重看证据"
                },
                "back",
                UndoProbe,
                cx,
            )));
        }
        for &(red, black, mv) in m.observations.iter().rev().take(4) {
            v = v.child(
                row()
                    .gap(px(15.))
                    .child(mono(format!("RED  {}", PIN_NAMES[red]), 14., WARN))
                    .child(mono(format!("COM  {}", PIN_NAMES[black]), 14., SUB))
                    .child(mono(format!("{:+.2} V", mv as f64 / 1000.), 15., g)),
            );
        }
        let n = m.possible();
        v = v.child(label(
            format!(
                "已测 {} 组，显示最近四组不同测量。仍有 {n} 种解释符合全部记录。",
                m.observations.len()
            ),
            14.,
            SUB,
        ));
        let mut options = row().flex_wrap().gap(px(7.));
        for (i, name) in FAULTS.iter().enumerate() {
            options = options.child(btn(
                ("specimen", i),
                *name,
                if m.answer == Some(i) { "check" } else { "" },
                Decide(i),
                cx,
            ));
        }
        v = v.child(options);
        if let Some(i) = m.answer {
            let (message, col) = if n > 1 {
                (
                    "证据还不唯一。比较 J2 和 R1 的压降，哪个能排除剩下的解释？",
                    GOLD,
                )
            } else if i != m.target {
                (
                    "与读数矛盾。先查电阻两端差，再比较 J2.1 与阳极是否等电位。",
                    WARN,
                )
            } else {
                (
                    [
                        "J2 跨灯为 1.8 V，电阻承担其余 1.5 V。",
                        "J2 读到输入的 3.3 V，但 R1 仍有 1.5 V 压降，灯支路在导电。",
                        "无电流使 R1 两端等电位，全部 3.3 V 落在断点。",
                    ][i],
                    g,
                )
            };
            v = v.child(bold(message, 15., col));
            if !m.observations.is_empty() {
                v = v
                    .child(rule())
                    .child(bold("哪一组读数排除了它？", 15., INK));
                for (k, name) in FAULTS.iter().enumerate() {
                    let (why, c) = match m.counterexample(k) {
                        Some((r, b, expected, actual)) => (
                            format!(
                                "{} − {} 应为 {:+.2} V，测得 {:+.2} V，排除。",
                                PIN_NAMES[r],
                                PIN_NAMES[b],
                                expected as f64 / 1000.,
                                actual as f64 / 1000.
                            ),
                            SUB,
                        ),
                        None => ("与现有读数相符。".to_owned(), g),
                    };
                    v = v.child(
                        row()
                            .items_start()
                            .gap(px(10.))
                            .child(bold(*name, 14., c).w(px(142.)).flex_none())
                            .child(label(why, 14., c).flex_1().min_w_0()),
                    );
                }
                v=v.child(label("试着撤去最近一次测量。若符合的解释变多，说明这次读数提供了关键证据。这里只比较题设的三种情况。",14.,DIM));
            }
        }
        v
    }
}
