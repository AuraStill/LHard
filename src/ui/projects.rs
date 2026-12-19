use super::*;
impl Studio {
    pub(super) fn projects(&self, cx: &Cx) -> Div {
        let mut view=col().gap(px(13.)).child(self.para("每阶段有一件可交付的作品。打开工程包可获得任务书、记录表和配套文件。验收由你和评审人依据证据完成。"));
        for (i, p) in self.book.projects.iter().enumerate() {
            let d = self.progress.checks[i].iter().filter(|x| **x).count();
            view = view.child(
                tap(
                    ("project", i),
                    pad()
                        .child(
                            row()
                                .gap(px(11.))
                                .child(sprite(i))
                                .child(mono(format!("P{:02}", i + 1), 13., self.green()))
                                .child(bold(p.name, 17., INK))
                                .child(spacer())
                                .child(badge(
                                    format!("验收  {d} / 3"),
                                    if d == 3 { self.green() } else { SUB },
                                ))
                                .child(ic("chev", 16., DIM)),
                        )
                        .child(label(p.target, 14., SUB).line_height(px(23.))),
                    Go(Project(i)),
                    cx,
                )
                .hover(|v| v.bg(rgb(HI))),
            );
        }
        view
    }
    pub(super) fn project(&self, i: usize, cx: &Cx) -> Div {
        let p = &self.book.projects[i];
        let mut v = col()
            .gap(px(16.))
            .child(
                row()
                    .gap(px(12.))
                    .child(sprite(i))
                    .child(bold(p.name, if self.compact { 18. } else { 23. }, INK))
                    .child(spacer())
                    .child(self.primary("kit", "打开工程包", "folder", Kit(i), cx)),
            )
            .child(self.para(p.target))
            .child(line_item(
                "workshop",
                row()
                    .h(px(54.))
                    .rounded(px(7.))
                    .bg(rgb(self.tint()))
                    .child(ic("route", 19., self.green()))
                    .child(bold("逐步实作", 16., self.green()))
                    .child(
                        label(
                            self.book.work[i]
                                [self.progress.station[i].min(self.book.work[i].len() - 1)][0],
                            14.,
                            INK,
                        )
                        .min_w_0()
                        .flex_1(),
                    )
                    .child(badge(
                        format!(
                            "记录 {} / {}",
                            self.progress.work[i].count_ones(),
                            self.book.work[i].len()
                        ),
                        self.green(),
                    )),
                Go(Workshop(i)),
                cx,
            ))
            .child(line_item(
                "faults",
                row()
                    .h(px(53.))
                    .rounded(px(7.))
                    .bg(rgb(self.dim()))
                    .child(ic("terminal", 19., self.green()))
                    .child(bold("故障诊断", 15., self.green()))
                    .child(label(self.cases[i].title, 14., INK).flex_1().min_w_0())
                    .child(badge(
                        format!("{} / 3", (self.progress.solved[i] & 7).count_ones()),
                        self.green(),
                    )),
                Go(FaultTest(i)),
                cx,
            ))
            .child(
                pad()
                    .child(bold("器材与边界", 16., GOLD))
                    .child(self.para(p.items)),
            );
        if i == 6 {
            v = v.child(self.indicator(cx)).child(
                self.para("打开工程包中的《首板独立试验.md》，从空白 KiCad 工程完成两轮审图。"),
            );
        } else if i == 7 {
            v =
                v.child(self.replay_panel(cx))
                    .child(self.course_comparison(cx))
                    .child(self.para(
                        "工程包 → v4 →《独立试验.md》。用自己的控制器复跑两条路线与五类工况。",
                    ));
        }
        if matches!(i, 6 | 7) {
            v = v.child(self.design_review(i - 6, cx));
        }
        if i == 6 {
            v = v.child(self.heading("chip", "从焊盘开始", "打开 PCB 布线台", Go(Layout(0)), cx));
        }
        if (5..=7).contains(&i) {
            if i == 7 {
                v = v.child(diagram::chassis(self.green()));
            }
            v = v
                .child(diagram::wiring(i, self.green()))
                .child(self.pinout(i, cx));
        }
        for (j, s) in p.steps.iter().enumerate() {
            v = v.child(
                col()
                    .flex_none()
                    .gap(px(6.))
                    .child(mono(format!("STEP  0{}", j + 1), 14., self.green()))
                    .child(self.para(*s)),
            );
        }
        let mut checks = pad().child(bold("验收记录", 17., INK)).child(label(
            "逐项检查工程包里的证据。实物未验证的项目请保留空白。",
            13.,
            DIM,
        ));
        for (k, c) in p.checks.iter().enumerate() {
            checks = checks.child(self.check(k, c, self.progress.checks[i][k], Evidence(i, k), cx));
        }
        let [title, brief, evidence, review] = self.book.redesign[i];
        let challenge = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(badge("独立改版", self.green()))
                    .child(bold(title, 17., INK).flex_1().min_w_0()),
            )
            .child(self.para(brief))
            .child(bold("请独立提交", 15., GOLD))
            .child(self.para(evidence))
            .child(row().gap(px(10.)).child(btn(
                "rubric",
                if self.practice.hint == 0 {
                    "提交后再看复核要点"
                } else {
                    "收起复核要点"
                },
                "book",
                Hint(usize::from(self.practice.hint == 0)),
                cx,
            )))
            .when(self.practice.hint > 0, |v| v.child(self.para(review)));
        v.child(checks).child(challenge).child(
            row()
                .gap(px(14.))
                .child(btn("prevstage", "查看本阶段课程", "map", Go(Stage(i)), cx))
                .when(i < 8, |v| {
                    v.child(self.primary("nextstage", "下一阶段", "arrow", Go(Stage(i + 1)), cx))
                }),
        )
    }
}
