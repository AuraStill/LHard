use super::*;
use crate::practical::*;
impl Studio {
    pub(super) fn indicator(&self, cx: &Cx) -> Div {
        let g = self.green();
        let colors = [DIM, 0xffb95e, g, 0x75baff];
        let pins = self.progress.indicator;
        let mut netbar = row().flex_wrap().gap(px(8.));
        for (k, tag) in NETS.iter().enumerate() {
            netbar = netbar.child(btn(
                ("selectnet", k),
                format!(
                    "{}  ·  {}",
                    if k == 0 { "擦除" } else { tag },
                    pins.iter().filter(|p| **p == k).count()
                ),
                if k == self.net { "check" } else { "" },
                PickNet(k),
                cx,
            ));
        }
        let mut sheet = row().items_start().gap(px(8.));
        for (j, title) in ["J1 输入", "R1  1 kΩ", "D1 红灯", "J2 测量"]
            .iter()
            .enumerate()
        {
            let mut part = col()
                .flex_1()
                .min_w_0()
                .gap(px(6.))
                .child(bold(*title, 14., INK).text_center());
            for pin in [j * 2, j * 2 + 1] {
                let n = pins[pin];
                let c = colors[n];
                part = part.child(
                    tap(
                        ("terminal", pin),
                        col()
                            .items_center()
                            .p(px(8.))
                            .gap(px(3.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(rgb(if n == self.net { c } else { EDGE }))
                            .bg(rgb(BG))
                            .child(mono(
                                [
                                    "1  +", "2  -", "1  IN", "2  OUT", "1  K", "2  A", "1  TP+",
                                    "2  TP-",
                                ][pin],
                                13.,
                                SUB,
                            ))
                            .child(bold(NETS[n], 14., c)),
                        AssignNet(pin),
                        cx,
                    )
                    .hover(|v| v.bg(rgb(HI))),
                );
            }
            sheet = sheet.child(part);
        }
        let mut graph = col().gap(px(5.));
        for k in 1..4 {
            let c = colors[k];
            let mut path = row()
                .gap(px(6.))
                .flex_wrap()
                .child(mono(NETS[k], 14., c).w(px(54.)));
            for (p, n) in pins.iter().enumerate() {
                if *n == k {
                    path = path
                        .child(div().w(px(10.)).h(px(2.)).bg(rgb(c)))
                        .child(badge(
                            format!(
                                "{}.{}",
                                crate::layout::BOARDS[0][p / 2].reference,
                                p % 2 + 1
                            ),
                            c,
                        ));
                }
            }
            graph = graph.child(path);
        }
        let mut view=pad().child(row().gap(px(8.)).child(badge("P07",g)).child(bold("Indicator 指示板 · 独立工程",17.,INK)))
            .child(self.para("这里 J1.2 是负端，不能套用 Pico 载板 J1.2 的 3V3 定义。J1 正端经 R1 接灯的阳极 A，阴极 K 回到负端。J2 按极性跨接灯的两脚。先选网名，再点引脚。下图同一行表示铜线互通，排列顺序不代表实物布线。"))
            .child(netbar).child(sheet).child(rule()).child(graph).child(rule());
        if self.net_check {
            view=match check_indicator(pins){
                Err(msg)=>view.child(label(msg,15.,GOLD)),
                Ok(())=>view.child(bold("8 个端点符合指示板合同",16.,g))
                    .child(self.para("假定电源 3.3 V、灯压降 1.8 V，预计 J2 读 1.8 V，R1 电流 1.5 mA。把 J2.1 改到 3V3，重查并解释为什么灯依然会亮。"))
            };
        }
        view.child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .child(self.primary("net-check", "检查网络", "check", NetCheck, cx))
                .child(btn("blank-net", "清空", "review", ClearNets, cx))
                .child(btn(
                    "layout-start",
                    "转到焊盘布线",
                    "arrow",
                    Go(Layout(0)),
                    cx,
                )),
        )
    }

    pub(super) fn replay_panel(&self, cx: &Cx) -> Div {
        let g = self.green();
        let other = if g == GOLD || self.progress.theme == 2 {
            0x76d7ff
        } else {
            GOLD
        };
        let (scene, cursor) = self.replay;
        let data = &TRACES[scene * FRAMES..][..FRAMES];
        let f = data[cursor];
        let mut choices = row().flex_wrap().gap(px(7.));
        for (k, s) in SCENES.iter().enumerate() {
            choices = choices.child(btn(
                ("trace", k),
                *s,
                if k == scene { "check" } else { "" },
                Replay(k, 1),
                cx,
            ));
        }
        let mut panel=pad().child(row().gap(px(9.)).child(badge("P08",g)).child(bold("运动控制器 · 故障回放",17.,INK))
            .child(spacer()).child(mono(format!("{:.0} ms",f[0]),15.,g)))
            .child(self.para("从 4950 ms 开始，预测下一帧反馈、指令和轮速。故障场景在 5000 ms 注入，5500 ms 解除。授权按钮始终按住。"))
            .child(choices)
            .child(row().flex_wrap().gap(px(7.)).child(btn("earlier","前一帧","back",Replay(scene,cursor.saturating_sub(1)),cx))
              .child(self.primary("advance","后一帧","arrow",Replay(scene,(cursor+1).min(FRAMES-1)),cx))
              .child(btn("all-frames","展开全程","wave",Replay(scene,FRAMES-1),cx))
              .child(badge(STATES[f[9] as usize],if f[9]==1.{g}else{GOLD})));
        for (name, j, limit) in [
            ("计数 / 窗", 3, 16.),
            ("指令 ‰", 7, 160.),
            ("轮速 mm/s", 10, 80.),
        ] {
            let plot = canvas(
                |_, _, _| {},
                move |b, _, w, _| {
                    let width = f32::from(b.size.width) - 8.;
                    let ht = f32::from(b.size.height) - 10.;
                    let pos = |k: usize| 4. + width * k as f32 / (FRAMES - 1) as f32;
                    for n in [0, 2, 4, 12, 14, cursor] {
                        let color = if n == cursor {
                            INK
                        } else if n == 2 {
                            WARN
                        } else {
                            EDGE
                        };
                        diagram::line(w, &b, color, &[(pos(n), 2.), (pos(n), ht + 9.)], 1.);
                    }
                    for (ch, c) in [(j + 1, other), (j, g)] {
                        let mut path = vec![];
                        for (k, sample) in data.iter().enumerate().take(cursor + 1) {
                            let y = 5. + ht * (1. - sample[ch] / limit);
                            if k > 0 && j < 10 {
                                path.push((pos(k), path.last().map_or(y, |p: &(f32, f32)| p.1)));
                            }
                            path.push((pos(k), y));
                        }
                        let (x, y) = *path.last().unwrap();
                        diagram::line(w, &b, c, &path, 2.);
                        diagram::line(w, &b, c, &[(x - 3., y), (x + 3., y)], 5.);
                    }
                },
            )
            .flex_1()
            .h(px(64.));
            panel = panel.child(
                row()
                    .gap(px(10.))
                    .child(
                        col()
                            .w(px(112.))
                            .child(label(name, 13., SUB))
                            .child(mono(format!("L  {:.1}", f[j]), 13., g))
                            .child(mono(format!("R  {:.1}", f[j + 1]), 13., other)),
                    )
                    .child(row().flex_1().rounded(px(4.)).bg(rgb(BG)).child(plot)),
            );
        }
        let note = match (scene, cursor) {
            (_, 0..=1) => {
                "先读基线。图从 4900 到 5600 ms，每帧相隔 50 ms。红线为故障场景的注入时刻，白线为当前时刻。"
            }
            (0, _) => "正常弯道下两轮速度不同。计数取整时，指令仍会轻微波动。",
            (3, 2..=3) => {
                "左计数为零。左指令冻结，模型左轮仍有速度。继续一帧，找出首次撤销请求的时刻。"
            }
            (_, 12..) => {
                "外部故障输入已恢复，旧授权仍按住。检查两侧是否继续禁止输出。待命不能证明底盘已经停稳。"
            }
            _ => {
                "记录指令首次同时清零时刻。对齐下方轮速，观察惯性造成的继续运动。模型速度不能直接当作传感器读数。"
            }
        };
        panel
            .child(label(
                "L 左轮  /  R 右轮   ·   4900 至 5600 ms   ·   三图上限 16、160、80，下限为 0   ·   plant.c 仿真",
                13.,
                SUB,
            ))
            .child(self.para(note))
            .child(mono(
                format!(
                    "ADC   L {:.0}   R {:.0}     x {:.2} mm     y {:.2} mm",
                    f[1], f[2], f[12], f[13]
                ),
                14.,
                g,
            ))
    }
}

impl Studio {
    pub(super) fn course_comparison(&self, cx: &Cx) -> Div {
        let g = self.green();
        let reference = if self.progress.theme == 2 {
            0x76d7ff
        } else {
            GOLD
        };
        let (track, limit) = self.course_choice;
        let route = &ROUTES[track * 241..][..241];
        let first = route.iter().find(|r| r[3].abs() > limit as f32);
        let peak = route.iter().map(|r| r[3].abs()).fold(0f32, f32::max);
        let rms = (route.iter().map(|r| r[3].powi(2)).sum::<f32>() / route.len() as f32).sqrt();
        let traces = canvas(
            |_, _, _| {},
            move |b, _, w, _| {
                let width = f32::from(b.size.width) - 16.;
                let at = |n: usize| 8. + n as f32 / 240. * width;
                for y in [25., 45., 65., 85., 105., 158., 178., 198., 218., 238.] {
                    diagram::line(w, &b, EDGE, &[(8., y), (width + 8., y)], 1.);
                }
                for y in [198. - limit as f32 * 2., 198. + limit as f32 * 2.] {
                    diagram::line(w, &b, WARN, &[(8., y), (width + 8., y)], 1.);
                }
                for (line, c) in [(0, reference), (1, g), (2, g)] {
                    let path = route
                        .iter()
                        .enumerate()
                        .map(|(k, r)| {
                            let y = match line {
                                0 => 65. - (r[2] - r[3]) * 2.,
                                1 => 65. - r[2] * 2.,
                                _ => 198. - r[3] * 2.,
                            };
                            (at(k), y)
                        })
                        .collect::<Vec<_>>();
                    diagram::line(w, &b, c, &path, 2.);
                }
                if let Some(f) = first {
                    let x = at((f[0] / 50.) as usize);
                    diagram::line(w, &b, INK, &[(x, 5.), (x, 247.)], 1.);
                }
            },
        )
        .w_full()
        .h(px(250.));
        pad().child(bold("同一控制器，换一条赛道",17.,g))
            .child(self.para("先在训练路线选好峰值指标，再切换到留出路线。两段数据都来自 50 ms 的 C 仿真。试着解释为什么平均误差小也会超标。"))
            .child(row().flex_wrap().gap(px(7.)).children(["训练","留出"].iter().enumerate().map(|(j,name)|btn(("road",j),*name,if j==track{"check"}else{""},RoadCheck(j,limit),cx)))
                .child(label("峰值上限",14.,SUB))
                .children([3,10,20].into_iter().map(|n|btn(("road-limit",n),format!("{n} mm"),if n==limit{"check"}else{""},RoadCheck(track,n),cx))))
            .child(label("上图为车体及同一 x 处参考线的 y 坐标，主题色为车体。下图为两者之差，红线为上下限。横轴均为 0 至 12 秒，每格纵向 10 mm。",14.,SUB))
            .child(row().bg(rgb(BG)).rounded(px(6.)).child(traces))
            .child(row().gap(px(9.)).flex_wrap().child(badge(if first.is_some(){"越界"}else{"峰值符合"},if first.is_some(){WARN}else{g}))
                .child(mono(format!("MAX  {peak:.3} mm     RMS  {rms:.3} mm"),15.,INK)))
            .child(label(first.map_or_else(||"本次未越界。再比较另一条路线，不能由单一场景推断泛化能力。".into(),|r|
              format!("白线标出首次越界。第 {:.0} ms，x 为 {:.2} mm，偏差 {:.3} mm。回到日志查看前后五帧的探头和轮速。",r[0],r[1],r[3])),14.,SUB))
    }
}
