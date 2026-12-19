use super::*;
use crate::catalog::Sweep;

impl Studio {
    pub(super) fn evidence_panel(&self, i: usize, cx: &Cx) -> Div {
        let t = &TOPICS[i];
        let record = &self.progress.records[i];
        let mut marks = row().flex_wrap().gap(px(8.));
        for (k, name) in ["设计与推算", "仿真记录", "实物测量"].iter().enumerate() {
            let n = (k + 1) as u8;
            marks = marks.child(btn(
                ("mark", k),
                *name,
                if record.evidence == n { "check" } else { "" },
                Mark(n),
                cx,
            ));
        }
        pad()
            .child(
                row()
                    .gap(px(8.))
                    .child(bold("本课交付", 17., self.green()))
                    .child(spacer())
                    .child(btn(
                        "pack",
                        format!("P{:02} 工程包", t.stage + 1),
                        "folder",
                        Kit(t.stage),
                        cx,
                    )),
            )
            .child(self.para(t.artifact))
            .child(label(
                "先在笔记或工程包中保存证据，再标记已实际完成的类型。再次点击可取消。",
                14.,
                SUB,
            ))
            .child(marks)
    }
    pub(super) fn sweep_view(&self, e: &Sweep, cx: &Cx) -> Div {
        let (x, y) = self.practice.sweep;
        let g = self.green();
        let mut form = pad().child(
            row()
                .gap(px(10.))
                .child(ic("wave", 19., g))
                .child(bold(e.result, 17., INK))
                .child(spacer())
                .child(badge("参数实验", g)),
        );
        let i = self.progress.current;
        form = form
            .child(label(BRIDGES[i].steps[1].1, 14., SUB).line_height(px(23.)))
            .child(mono(self.book.lessons[i].formula, 14., g));
        for (k, (title, values)) in [(e.a, &e.x[1..]), (e.b, &e.y[..])].into_iter().enumerate() {
            let mut buttons = row().gap(px(7.)).flex_wrap();
            for (n, v) in values.iter().enumerate() {
                let (on, a) = if k == 0 {
                    (x == n + 1, SelectX(n + 1))
                } else {
                    (y == n, SelectY(n))
                };
                buttons = buttons.child(btn(
                    ("param", k * 4 + n),
                    *v,
                    if on { "check" } else { "" },
                    a,
                    cx,
                ));
            }
            form = form.child(
                row()
                    .gap(px(12.))
                    .flex_wrap()
                    .child(label(title, 15., SUB))
                    .child(buttons),
            );
        }
        let intro = format!(
            "保持 y（{}）为 {}，把 x（{}）从 {} 调到 {}。预测{}的变化，再换一组条件验证。",
            e.b, e.y[y], e.a, e.x[0], e.x[x], e.result
        );
        form = form.child(self.para(intro)).child(
            row()
                .gap(px(10.))
                .children(
                    ["下降", "持平", "上升"]
                        .into_iter()
                        .enumerate()
                        .map(|(j, s)| {
                            btn(
                                ("trend", j),
                                s,
                                if self.practice.prediction == Some(j) {
                                    "check"
                                } else {
                                    ""
                                },
                                Predict(j),
                                cx,
                            )
                        }),
                ),
        );
        if let Some(guess) = self.practice.prediction {
            let first = e.result_at(0, y);
            let value = e.result_at(x, y);
            let ok = e.trend(x, y) == guess;
            form = form.child(rule()).child(
                row()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(badge(
                        if ok {
                            "预测一致"
                        } else {
                            "重新检查方向"
                        },
                        if ok { g } else { GOLD },
                    ))
                    .child(mono(format!("{} → {} {}", first, value, e.unit), 16., INK)),
            );
            let vals = &e.values[y * 4..y * 4 + 4];
            let lo = vals.iter().copied().fold(0f64, f64::min);
            let hi = vals.iter().copied().fold(0f64, f64::max);
            let width = (hi - lo).max(1e-8);
            for (k, v) in vals.iter().enumerate() {
                let color = if k == x {
                    g
                } else if k == 0 {
                    GOLD
                } else {
                    SUB
                };
                let zero = (-lo / width) as f32;
                let left = ((v.min(0.) - lo) / width) as f32;
                let len = (v.abs() / width) as f32;
                let bar = div()
                    .flex_1()
                    .min_w(px(50.))
                    .relative()
                    .h(px(16.))
                    .bg(rgb(BG))
                    .rounded(px(3.))
                    .child(
                        div()
                            .absolute()
                            .left(relative(left))
                            .w(relative(len))
                            .h_full()
                            .rounded(px(3.))
                            .bg(rgb(color)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(zero))
                            .w(px(1.))
                            .h_full()
                            .bg(rgb(INK)),
                    );
                form = form.child(
                    row()
                        .gap(px(10.))
                        .child(mono(format!("x = {}", e.x[k]), 13., color).w(px(100.)))
                        .child(bar)
                        .child(mono(format!("{v}"), 14., color).text_right().w(px(100.))),
                );
            }
            let caption = format!(
                "横条表示{}（{}）· 白线为零，黄色为基准，主题色为选中值。显示最多三位小数。",
                e.result, e.unit
            );
            let save = if self.practice.logged {
                badge("已写入参数实验.csv", self.green())
                    .w(px(141.))
                    .h(px(35.))
                    .justify_center()
                    .into_any_element()
            } else {
                btn("record-sweep", "保存预测与结果", "save", LogSweep, cx).into_any_element()
            };
            form = form.child(label(caption, 13., SUB)).child(
                row().gap(px(10.)).child(save).child(btn(
                    "again-sweep",
                    "重做",
                    "review",
                    SelectX(x),
                    cx,
                )),
            );
            form = form.child(self.inverse_view(e, cx));
        } else {
            form = form.child(label(
                "先预测再显示四组对照。每次改变参数都可重新预测。",
                14.,
                DIM,
            ));
        }
        form
    }
}
impl Studio {
    pub(super) fn design_review(&self, d: usize, cx: &Cx) -> Div {
        let review = &crate::design::DESIGNS[d];
        let pick = self.design[d];
        let g = self.green();
        let mut panel = pad()
            .child(bold(review.title, 17., g))
            .child(self.para(review.task))
            .child(label(review.assumptions, 14., SUB).line_height(px(22.)));
        for (j, (name, options)) in review.controls.iter().enumerate() {
            let mut choices = row().flex_wrap().gap(px(7.));
            for (k, value) in options.iter().enumerate() {
                choices = choices.child(btn(
                    ("part", j * 10 + k),
                    value.to_string(),
                    if pick[j] == k { "check" } else { "" },
                    Choose(d, j, k),
                    cx,
                ));
            }
            panel = panel.child(
                row()
                    .gap(px(8.))
                    .flex_wrap()
                    .child(label(*name, 14., INK).w(px(110.)))
                    .child(choices),
            );
        }
        let mut ok = true;
        for check in review.evaluate(pick) {
            let pass = check.passed();
            ok &= pass;
            let c = if pass { g } else { WARN };
            panel = panel
                .child(rule())
                .child(
                    row()
                        .gap(px(8.))
                        .flex_wrap()
                        .child(badge(if pass { "通过" } else { "超出" }, c))
                        .child(bold(check.0, 14., INK))
                        .child(spacer())
                        .child(mono(
                            format!("{:.3} {}  /  上限 {}", check.1, check.2, check.3),
                            14.,
                            c,
                        )),
                )
                .when(!pass, |v| v.child(label(check.4, 14., SUB)));
        }
        panel.child(label(
            if ok {
                "模型约束已满足。请保存参数，逐条列出还需要测量的假设。实物验收仍待完成。"
            } else {
                "保留一组失败参数。只改一个条件，判断受影响的指标及方向。"
            },
            15.,
            if ok { g } else { GOLD },
        ))
    }
}

impl Studio {
    fn inverse_view(&self, e: &Sweep, cx: &Cx) -> Div {
        let (mask, graded, seed) = self.practice.inverse;
        let q = e.inverse(self.practice.sweep.1, seed);
        let g = self.green();
        let ok = mask == q.feasible;
        let mut controls = row().gap(px(8.)).flex_wrap();
        for (k, x) in e.x.iter().enumerate() {
            controls = controls.child(btn(
                ("inverse-x", k),
                format!("x = {x}"),
                if mask & (1 << k) != 0 { "check" } else { "" },
                ToggleInput(k),
                cx,
            ));
        }
        let mut panel=col().gap(px(12.)).child(rule()).child(bold("反推设计  /  选出所有可行输入",16.,g))
            .child(self.para(format!("把 y（{}）改为 {}。若要求{}{} {} {}，哪些 x（{}）可用？按显示的三位小数判断，包含等号。",e.b,e.y[q.row],e.result,if q.upper{"不超过"}else{"不低于"},q.limit,e.unit,e.a)))
            .child(controls).child(row().gap(px(8.)).child(btn("verify-range","核对集合","check",CheckInputs,cx)).child(btn("another-range","换一题","review",NextInputs,cx)));
        if graded {
            let extra = (mask & !q.feasible).count_ones();
            let missed = (!mask & q.feasible).count_ones();
            panel=panel.child(label(if ok{"全部满足。对照三种 y，找一个刚好在边界的点，解释改变条件会不会让它越界。".to_owned()}else{format!("选多 {extra} 项，漏选 {missed} 项。检查等号、负号和取整，再用一个极端值排除错误方向。")},14.,if ok{g}else{GOLD}));
        }
        if graded && ok {
            for n in 0..4 {
                let mut line = row().gap(px(5.)).child(
                    mono(
                        if n == 0 {
                            "y / x".to_owned()
                        } else {
                            e.y[n - 1].into()
                        },
                        13.,
                        if n == q.row + 1 { g } else { SUB },
                    )
                    .w(px(65.)),
                );
                for k in 0..4 {
                    let (caption, tint, bg) = if n == 0 {
                        (e.x[k].to_owned(), SUB, HI)
                    } else {
                        let value = e.result_at(k, n - 1);
                        let allowed = if q.upper {
                            value <= q.limit
                        } else {
                            value >= q.limit
                        };
                        (
                            format!("{}{value}", if allowed { "✓ " } else { "" }),
                            if allowed { g } else { DIM },
                            if allowed { self.dim() } else { BG },
                        )
                    };
                    line = line.child(
                        mono(caption, 13., tint)
                            .flex_1()
                            .min_w_0()
                            .py(px(6.))
                            .rounded(px(5.))
                            .bg(rgb(bg))
                            .text_center(),
                    );
                }
                panel = panel.child(line);
            }
            panel=panel.child(label(format!("列为 x，行为 y。✓ 表示该格{}满足本题数值限制。模型保留三位小数，实物设计须另核查公差。",e.result),13.,SUB));
        }
        panel
    }
}
