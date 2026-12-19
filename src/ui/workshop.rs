use super::*;

impl Studio {
    pub(super) fn workshop(&self, i: usize, cx: &Cx) -> Div {
        let g = self.green();
        let steps = &self.book.work[i];
        let j = self.progress.station[i].min(steps.len() - 1);
        let [title, task, figure, ok, why] = steps[j];
        let status = self.progress.work[i];
        let mut menu = row().gap(px(6.)).flex_wrap();
        for k in 0..steps.len() {
            let active = j == k;
            let done = status & (1 << k) != 0;
            menu = menu.child(
                tap(
                    ("work", k),
                    row()
                        .justify_center()
                        .w(px(40.))
                        .h(px(33.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(rgb(if active { g } else { EDGE }))
                        .bg(rgb(if active { self.tint() } else { PANEL }))
                        .child(mono(
                            format!("{:02}", k + 1),
                            14.,
                            if done || active { g } else { SUB },
                        ))
                        .when(done, |v| v.child(ic("check", 11., g))),
                    Station(k),
                    cx,
                )
                .hover(|s| s.bg(rgb(HI))),
            );
        }
        let mut panel = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(badge(format!("STEP  {:02}", j + 1), g))
                    .child(bold(title, 18., INK).flex_1().min_w_0()),
            )
            .child(self.para(task))
            .child(
                col()
                    .p(px(13.))
                    .bg(rgb(self.dim()))
                    .rounded(px(6.))
                    .child(mono(figure, 14., g).line_height(px(23.))),
            )
            .child(rule())
            .child(bold("怎样确认", 15., g))
            .child(self.para(ok))
            .child(bold("结果不符时", 15., GOLD))
            .child(self.para(why));
        if i == 0 && j == 1 {
            panel = panel.child(self.breadboard(cx));
        }
        if i == 6 && j == 3 {
            panel =
                panel.child(row().child(self.primary("pcb", "去布线", "chip", Go(Layout(0)), cx)));
        }
        if (i == 5 && j == 2) || (i == 6 && j == 6) || (i == 7 && j == 4) {
            panel = panel.child(self.pinout(i, cx));
        }
        let lab = match (i, j) {
            (0, 0 | 2) => "divider",
            (1, 1) => "rc",
            (1, _) => "adc",
            (2, _) => "adder",
            (3, _) => "timing",
            (4, _) => "cpu",
            (5, 3) => "led",
            (6, 9) => "pitch",
            (7, 0) => "robot",
            (7, 6) => "encoder",
            (7, 7) => "track",
            (7, 10) => "brake",
            _ => "",
        };
        if let Some(n) = LABS.iter().position(|l| l.key == lab) {
            panel = panel.child(self.heading("lab", "对照实验", LABS[n].title, Go(Lab(n)), cx));
        }
        panel = panel.child(self.check(
            0,
            "已把本步结果和证据写入工程包，注明了实测、推算或仿真。",
            status & (1 << j) != 0,
            WorkDone(j),
            cx,
        ));
        col()
            .gap(px(14.))
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        bold(self.book.projects[i].name, 19., INK)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(btn("kit", "打开工程包", "folder", Kit(i), cx)),
            )
            .child(menu)
            .child(panel)
            .child(
                row()
                    .gap(px(12.))
                    .when(j > 0, |v| {
                        v.child(btn("prev", "上一步", "back", Station(j - 1), cx))
                    })
                    .child(spacer())
                    .child(if j + 1 < steps.len() {
                        self.primary("next", "下一步", "arrow", Station(j + 1), cx)
                    } else {
                        self.primary("go", "项目验收", "cube", Go(Project(i)), cx)
                    }),
            )
    }
}
