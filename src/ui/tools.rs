//! Lab gallery and experiment controls.
use super::*;
impl Studio {
    pub(super) fn preview(&self, cx: &Cx) -> Div {
        let g = self.green();
        let s = &self.sim;
        let [(_, current), _, _] = s.readings();
        let h = if self.tall { 294. } else { 218. };
        panel()
            .h(px(h + 2.))
            .overflow_hidden()
            .child(
                row()
                    .h(px(47.))
                    .flex_none()
                    .px(px(17.))
                    .justify_between()
                    .child(bold("欧姆定律", 15., INK))
                    .child(mono("I = U / R", 13., g)),
            )
            .child(
                row()
                    .flex_1()
                    .relative()
                    .justify_center()
                    .bg(rgb(0x0d1618))
                    .when(!self.progress.no_grid, |v| v.child(diagram::grid(g, false)))
                    .child(tap(
                        "switch",
                        diagram::circuit(s, g, h - 113.),
                        Adjust(2, true),
                        cx,
                    )),
            )
            .child(
                row()
                    .h(px(64.))
                    .flex_none()
                    .px(px(16.))
                    .justify_between()
                    .child(
                        row()
                            .gap(px(9.))
                            .child(btn("down", "−", "", Adjust(1, false), cx))
                            .child(mono(s.label(1), 13., INK))
                            .child(btn("up", "+", "", Adjust(1, true), cx)),
                    )
                    .child(mono(current, 17., g).font_weight(FontWeight::BOLD)),
            )
    }
    pub(super) fn labs(&self, cx: &Cx) -> Div {
        let solved = self.progress.challenges.iter().filter(|c| **c).count();
        let mut list = col().gap(px(14.)).child(
            row()
                .gap(px(10.))
                .child(
                    self.para("先预测，再改一个参数。挑战通过后自动记录。")
                        .flex_1(),
                )
                .child(badge(
                    format!("挑战  {solved} / {}", LABS.len()),
                    self.green(),
                )),
        );
        list = list.child(self.heading("chip", "PCB 布线台", "两块练习板", Go(Layout(0)), cx));
        for (i, chunk) in LABS.chunks(if self.compact { 1 } else { 2 }).enumerate() {
            let mut line = row().gap(px(15.));
            for (j, l) in chunk.iter().enumerate() {
                let n = i * (if self.compact { 1 } else { 2 }) + j;
                let view = panel()
                    .flex_1()
                    .min_w_0()
                    .p(px(17.))
                    .gap(px(9.))
                    .child(
                        row()
                            .gap(px(12.))
                            .child(mono(format!("{:02}", n + 1), 13., self.green()))
                            .child(bold(l.title, 16., INK))
                            .when(self.progress.challenges[n], |v| {
                                v.child(ic("check", 16., self.green()))
                            })
                            .child(spacer())
                            .child(ic("open", 16., DIM)),
                    )
                    .child(label(l.intro, 13., SUB).line_height(px(21.)).min_h(px(63.)));
                line = line.child(tap(("lab", n), view, Go(Lab(n)), cx).hover(|s| s.bg(rgb(HI))));
            }
            list = list.child(line);
        }
        list
    }
    pub(super) fn experiment(&self, cx: &Cx) -> Div {
        let g = self.green();
        let s = &self.sim;
        let lab = s.lab();
        let [x, y, z, k] = s.positions();
        let mut output = col().gap(px(12.)).flex_1().min_w_0();
        match lab.key {
            _ if s.id >= 14 => output = output.child(diagram::scope(s, g)),
            "divider" => output = output.child(diagram::divider(s, g)),
            "ohm" => {
                output = output.child(
                    row()
                        .h(px(172.))
                        .bg(rgb(BG))
                        .rounded(px(6.))
                        .relative()
                        .justify_center()
                        .child(diagram::grid(g, false))
                        .child(tap(
                            "power",
                            diagram::circuit(s, g, 144.),
                            Adjust(2, true),
                            cx,
                        )),
                );
            }
            "rc" | "pwm" | "control" | "robot" => {
                output = output.child(diagram::plot(s, g, self.drive))
            }
            "logic" => {
                let mut table = col().p(px(12.)).bg(rgb(BG)).rounded(px(6.));
                table = table.child(mono("   A      B      S    →    Y", 14., DIM));
                for n in 0..8 {
                    let (a, b, d) = (n / 4, n / 2 % 2, n % 2);
                    let chosen = [a, b, d] == [x, y, z];
                    table = table.child(
                        mono(
                            format!("   {a}      {b}      {d}         {}", gate(k, a, b, d)),
                            14.,
                            if chosen { g } else { SUB },
                        )
                        .when(chosen, |v| v.bg(rgb(self.tint()))),
                    );
                }
                output = output.child(table);
            }
            "cpu" => {
                let cpu = Cpu::run(x, y);
                let mut table = col().p(px(12.)).bg(rgb(BG)).gap(px(3.)).rounded(px(6.));
                for (n, op) in PROGRAM[x].iter().enumerate() {
                    let active = cpu.pc == n;
                    table = table.child(
                        mono(
                            format!("  {}  {n:02}    {op}", if active { ">" } else { " " }),
                            14.,
                            if active { g } else { SUB },
                        )
                        .when(active, |v| v.bg(rgb(self.tint()))),
                    );
                }
                output = output.child(table).child(
                    row()
                        .gap(px(14.))
                        .child(mono(format!("STEP  {y:02}"), 13., SUB))
                        .when(!cpu.halt, |v| {
                            v.child(self.primary("step", "执行一步", "play", Step, cx))
                        })
                        .when(cpu.halt, |v| v.child(badge("已停机 · 复位后重跑", g))),
                );
            }
            _ => {
                let [a, b, c, _] = s.values();
                let text = match lab.key {
                    "adder" => format!(
                        "     {x:04b}    A = {x}\n   + {y:04b}    B = {y}\n   ──────\n    {:05b}    C | SUM",
                        x + y
                    ),
                    "adc" => format!(
                        "N = {b} bit     Vref = 3.3 V\n\n0 V   {}   3.3 V",
                        (0..20)
                            .map(|i| if (i as f64) < a / 3.3 * 20. {
                                '▰'
                            } else {
                                '▱'
                            })
                            .collect::<String>()
                    ),
                    "timing" => {
                        format!("建立   {a} − 1 − {b} − 1 ns\n保持   {c} − 0.5 ns\n\n两项均须 ≥ 0")
                    }
                    "line" => "Γ = (ZL − Z₀) / (ZL + Z₀)\n\nV首次 = 1 V × (1 + Γ)".into(),
                    "rail" => format!(
                        "P  = ({a} − 3.3) × {:.3} W\nTj = 35 + P × {c} °C",
                        b / 1000.
                    ),
                    _ => format!("n = {a}     α = {:.2}\n\np ≤ 1 − α ^ (1/n)", 1. - b / 100.),
                };
                output = output.child(
                    col()
                        .bg(rgb(BG))
                        .p(px(18.))
                        .rounded(px(6.))
                        .child(mono(text, 14., g).line_height(px(25.))),
                );
            }
        }
        let mut control = col()
            .w(px(if self.compact { 196. } else { 232. }))
            .gap(px(14.))
            .flex_none();
        for (i, k) in lab.knobs.iter().enumerate() {
            control = control.child(
                col().gap(px(6.)).child(label(k.name, 13., SUB)).child(
                    row()
                        .justify_between()
                        .child(btn(("sub", i), "−", "", Adjust(i, false), cx))
                        .child(mono(s.label(i), 14., INK))
                        .child(btn(("add", i), "+", "", Adjust(i, true), cx)),
                ),
            );
        }
        let meters = s.readings().into_iter().map(|(name, val)| {
            col()
                .flex_1()
                .gap(px(5.))
                .child(label(name, 12., DIM))
                .child(mono(val, if self.wide { 17. } else { 14. }, g))
        });
        let result = row()
            .gap(px(10.))
            .child(col().flex_1().child(row().children(meters)));
        let mut page = col().gap(px(14.)).child(
            pad()
                .child(
                    row()
                        .gap(px(10.))
                        .child(ic("wave", 19., g))
                        .child(bold(lab.title, 19., INK))
                        .child(spacer())
                        .when(lab.key == "robot", |v| {
                            v.child(btn(
                                "drive",
                                if self.drive.is_some() {
                                    "结束演示"
                                } else {
                                    "行驶演示"
                                },
                                "play",
                                Drive,
                                cx,
                            ))
                        })
                        .child(btn("reset", "复位", "review", Reset, cx)),
                )
                .child(self.para(lab.intro))
                .child(rule())
                .child(
                    row()
                        .items_start()
                        .gap(px(if self.compact { 10. } else { 25. }))
                        .child(control)
                        .child(output.child(result)),
                ),
        );
        let (goal, pass) = s.challenge();
        page = page.child(
            pad()
                .child(
                    row()
                        .gap(px(10.))
                        .child(ic("bolt", 18., g))
                        .child(bold("参数挑战", 16., INK))
                        .child(badge(
                            if pass {
                                "目标达成"
                            } else if self.progress.challenges[s.id] {
                                "曾通过"
                            } else {
                                "待验证"
                            },
                            if pass { g } else { DIM },
                        ))
                        .child(spacer())
                        .child(if self.practice.logged {
                            badge("已记录 CSV", g)
                                .w(px(102.))
                                .justify_center()
                                .into_any_element()
                        } else {
                            btn("logcsv", "记录读数", "save", Log, cx).into_any_element()
                        })
                        .child(btn("readcsv", "记录目录", "folder", Folder, cx)),
                )
                .child(self.para(goal)),
        );
        if matches!(self.page, Lab(_)) {
            page = page.child(bold("相关课程", 16., INK));
            for (i, l) in self
                .book
                .lessons
                .iter()
                .enumerate()
                .filter(|(_, l)| l.lab == Some(s.id))
            {
                page = page.child(line_item(
                    ("learn", i),
                    row()
                        .h(px(49.))
                        .rounded(px(6.))
                        .bg(rgb(PANEL))
                        .child(mono(code(i), 13., g))
                        .child(label(l.title, 14., INK))
                        .child(spacer()),
                    Go(Lesson(i)),
                    cx,
                ));
            }
        }
        page
    }
}
