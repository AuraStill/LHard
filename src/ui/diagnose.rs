use super::*;

impl Studio {
    pub(super) fn diagnose(&self, i: usize, cx: &Cx) -> Div {
        let case = &self.cases[i];
        let trial = self.trial;
        let actual = &case.faults[trial.target];
        let g = self.green();
        let mut probes = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(ic("wave", 19., g))
                    .child(bold(case.title, 18., INK))
                    .child(spacer())
                    .child(badge(
                        format!("已定位  {} / 3", (self.progress.solved[i] & 7).count_ones()),
                        g,
                    )),
            )
            .child(self.para(case.prompt))
            .child(label(
                "故障模拟   /   三种原因中只有一种成立。先预测，再点选测点，尽量少测。",
                14.,
                SUB,
            ));
        for (n, name) in case.probes.iter().enumerate() {
            let measured = trial.revealed[n];
            let color = if measured { g } else { SUB };
            let line = row()
                .gap(px(12.))
                .rounded(px(6.))
                .p(px(11.))
                .bg(rgb(BG))
                .child(mono(format!("T{}", n + 1), 13., color))
                .child(label(*name, 15., INK).flex_1().min_w_0())
                .child(if measured {
                    bold(actual.readings[n], 15., g)
                } else {
                    label("测量  ›", 14., color)
                });
            probes = probes.child(tap(("probe", n), line, Probe(n), cx).hover(|s| s.bg(rgb(HI))));
        }
        let mut panel = pad().child(bold("哪一种原因符合证据？", 16., INK));
        match trial.verdict {
            Verdict::Solved => {
                panel = panel
                    .child(bold(format!("定位成功   /   {}", actual.cause), 16., g))
                    .child(self.para(actual.remedy))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(btn("leave", "返回项目", "back", Back, cx))
                            .child(self.primary("again", "换一个故障", "review", NextFault, cx)),
                    );
            }
            verdict => {
                let message = match verdict {
                    Verdict::Conflict(n) => {
                        format!("与 T{} 的读数矛盾。这个假设下应该测到什么？", n + 1)
                    }
                    Verdict::Ambiguous => {
                        "现有证据还不能排除其他原因。补测一个能区分它们的量。".into()
                    }
                    _ => "选择原因后核对推理。要排除其余两项才能通过。".into(),
                };
                panel = panel.child(label(
                    message,
                    14.,
                    if verdict == Verdict::Pending {
                        SUB
                    } else {
                        GOLD
                    },
                ));
                for (k, f) in case.faults.iter().enumerate() {
                    let line = row()
                        .p(px(11.))
                        .gap(px(12.))
                        .rounded(px(6.))
                        .bg(rgb(BG))
                        .child(mono(["A", "B", "C"][k], 14., g))
                        .child(label(f.cause, 15., INK).flex_1().min_w_0())
                        .child(ic("chev", 15., DIM));
                    panel = panel
                        .child(tap(("judge", k), line, Diagnose(k), cx).hover(|s| s.bg(rgb(HI))));
                }
            }
        }
        col().gap(px(14.)).child(probes).child(panel)
    }
}
