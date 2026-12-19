use super::*;
impl Studio {
    pub(super) fn bridge_panel(&self, i: usize, cx: &Cx) -> Div {
        let b = &BRIDGES[i];
        let g = self.green();
        let mut flow = row().gap(px(6.)).items_center();
        for (j, (title, _)) in b.steps.iter().enumerate() {
            let active = self.practice.node == j;
            if j > 0 {
                flow = flow.child(ic("arrow", 14., DIM));
            }
            let card = col()
                .flex_1()
                .min_w_0()
                .p(px(11.))
                .gap(px(3.))
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(if active { g } else { EDGE }))
                .bg(rgb(if active { self.dim() } else { BG }))
                .child(mono(
                    format!("0{}", j + 1),
                    12.,
                    if active { g } else { DIM },
                ))
                .child(bold(*title, 15., if active { g } else { SUB }));
            flow = flow.child(tap(("node", j), card, Node(j), cx).hover(|v| v.bg(rgb(HI))));
        }
        let mut lesson = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(ic("route", 18., g))
                    .child(bold(b.title, 17., INK).flex_1().min_w_0())
                    .child(badge(format!("{} / 3", self.practice.node + 1), g)),
            )
            .child(flow)
            .child(self.para(b.steps[self.practice.node].1));
        let original = TOPICS[i].key;
        if original == "01.01" {
            let [(_, current), _, (_, voltage)] = self.sim.readings();
            lesson = lesson.child(
                row()
                    .justify_center()
                    .flex_wrap()
                    .rounded(px(6.))
                    .bg(rgb(BG))
                    .gap(px(8.))
                    .child(tap(
                        "flip",
                        diagram::circuit(&self.sim, g, 142.),
                        Adjust(2, true),
                        cx,
                    ))
                    .child(
                        col()
                            .gap(px(6.))
                            .p(px(10.))
                            .child(mono(self.sim.label(1), 14., SUB))
                            .child(mono(current, 18., g))
                            .child(mono(format!("A − B   {voltage}"), 14., GOLD))
                            .child(btn("toggle", "切换开关", "bolt", Adjust(2, true), cx)),
                    ),
            );
        } else if original == "01.02" {
            lesson = lesson.child(diagram::scope(&self.sim, g)).child(label(
                "从上到下为 A、B、C。红线和灰线表示两支表笔，在动手验证中可以移动。",
                14.,
                SUB,
            ));
        } else if matches!(original, "01.03" | "01.04") {
            lesson = lesson.child(diagram::divider(&self.sim, g));
        } else if matches!(original, "08.03" | "08.05") {
            lesson = lesson.child(diagram::chassis(g));
        }
        if original == "01.03" {
            lesson = lesson.child(self.breadboard(cx));
        }
        let mut actions = row().gap(px(9.));
        if let Some(n) = b.prior {
            actions = actions.child(btn(
                "prior",
                if self.compact {
                    format!("先修  {}", code(n))
                } else {
                    format!("先修  {}  {}", code(n), self.book.lessons[n].title)
                },
                "back",
                Go(Lesson(n)),
                cx,
            ));
        }
        actions = actions.child(spacer());
        if self.practice.node < 2 {
            actions = actions.child(btn(
                "nextnode",
                b.steps[self.practice.node + 1].0,
                "arrow",
                Node(self.practice.node + 1),
                cx,
            ));
        } else {
            actions = actions.child(label("继续向下阅读", 13., DIM));
        }
        lesson = lesson.child(actions);
        lesson
    }
    pub(super) fn numeric(&self, i: usize, cx: &Cx) -> Div {
        let b = &BRIDGES[i];
        let g = self.green();
        let e = &self.practice.entry;
        let mut card = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(ic("terminal", 18., g))
                    .child(bold("独立计算", 17., INK))
                    .child(spacer())
                    .when(self.progress.records[i].computed, |v| {
                        v.child(badge("已通过", g))
                    }),
            )
            .child(self.para(b.problem))
            .when(TOPICS[i].experiment.is_some(), |v| {
                v.child(row().child(btn(
                    "conditions",
                    if self.practice.hint == 2 {
                        "隐藏模型条件"
                    } else {
                        "回看模型条件"
                    },
                    "book",
                    Hint(if self.practice.hint == 2 { 0 } else { 2 }),
                    cx,
                )))
                .when(self.practice.hint == 2, |v| {
                    v.child(self.para(b.steps[0].1))
                        .child(self.para(b.steps[1].1))
                        .child(self.para(self.book.lessons[i].formula))
                })
            })
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        row()
                            .gap(px(10.))
                            .flex_1()
                            .min_w_0()
                            .bg(rgb(BG))
                            .p(px(12.))
                            .rounded(px(5.))
                            .child(mono(
                                if e.input.is_empty() {
                                    "_".to_string()
                                } else {
                                    e.input.clone()
                                },
                                18.,
                                g,
                            ))
                            .child(spacer())
                            .child(label(b.unit, 14., SUB)),
                    )
                    .child(btn("erase", "退格", "", KeyIn('<'), cx))
                    .child(btn("clear", "重算", "", KeyIn('C'), cx))
                    .child(self.primary("submit", "核对", "check", KeyIn('='), cx)),
            );
        let mut nums = row().flex_wrap().gap(px(6.));
        for (n, k) in "1234567890.-".chars().enumerate() {
            nums = nums.child(btn(
                ("digit", n),
                if k == '-' { "±".into() } else { k.to_string() },
                "",
                KeyIn(k),
                cx,
            ));
        }
        card = card.child(nums);
        use crate::bridge::CheckResult::*;
        let (msg, c) = match e.result {
            Correct => ("结果正确。再用单位或极端输入交叉检查。", g),
            Wrong => ("结果还不对。核对正负号、单位换算与题设的边界。", GOLD),
            Incomplete => ("请先输入完整数字，例如 0.5 或 −2，再核对。", GOLD),
            Editing => ("直接键入数字，回车核对。先独立算，再看推导。", DIM),
        };
        card = card.child(label(msg, 14., c));
        if e.show || e.result == Correct {
            card = card
                .child(rule())
                .child(bold(format!("{} {}", b.expected, b.unit), 16., g))
                .child(self.para(b.solution));
            if e.show {
                card = card.child(label("查看推导后请点「重算」独立作答。", 13., GOLD));
            }
        } else if e.result == Wrong {
            card = card.child(row().child(btn("solution", "查看推导", "book", KeyIn('?'), cx)));
        }
        card
    }
}

impl Studio {
    pub(super) fn figure_plot(&self, i: usize) -> Div {
        let drawing = crate::catalog::FIGURES[i][0];
        let plot = col().gap(px(2.)).children(
            drawing
                .split('~')
                .map(|line| mono(line, if self.compact { 14. } else { 16. }, self.green())),
        );
        row()
            .justify_center()
            .p(px(14.))
            .bg(rgb(BG))
            .rounded(px(6.))
            .child(plot)
    }

    pub(super) fn read_figure(&self, i: usize, cx: &Cx) -> Div {
        let [_, question, answer] = crate::catalog::FIGURES[i];
        let g = self.green();
        let reveal = self.practice.hint == 1;
        pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(badge("读图", g))
                    .child(bold(TOPICS[i].unit, 16., INK)),
            )
            .child(self.figure_plot(i))
            .child(self.para(question))
            .child(row().child(btn(
                "interpret",
                if reveal {
                    "收起解析"
                } else {
                    "先口述，再核对"
                },
                "book",
                Hint(usize::from(!reveal)),
                cx,
            )))
            .when(reveal, |v| v.child(self.para(answer)))
            .child(self.transfer_card(i, cx))
    }
}
