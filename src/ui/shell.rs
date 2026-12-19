//! Sidebar, breadcrumb and dashboard views.
use super::*;
impl Studio {
    pub(super) fn sidebar(&self, due: usize, cx: &Cx) -> Div {
        let g = self.green();
        let done = self.progress.done();
        let percent = (done * 100 + COUNT / 2) / COUNT;
        let w = if self.compact { 162. } else { 197. };
        let mut s = col()
            .w(px(w))
            .flex_none()
            .h_full()
            .bg(rgb(SIDE))
            .border_r_1()
            .border_color(rgb(EDGE))
            .child(
                div()
                    .h(px(43.))
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, |_, win, _| win.start_window_move()),
            )
            .child(
                row()
                    .h(px(if self.tall { 78. } else { 60. }))
                    .flex_none()
                    .pl(px(21.))
                    .gap(px(11.))
                    .pb(px(10.))
                    .child(ic("chip", 31., g))
                    .child(
                        svg()
                            .path("brand")
                            .w(px(87.))
                            .h(px(21.))
                            .text_color(rgb(INK)),
                    ),
            );
        let mut menu = col().px(px(12.)).gap(px(4.));
        for (i, (page, icon, name)) in NAV.iter().copied().enumerate().take(7) {
            let active = i == self.page.nav();
            let c = if active { g } else { SUB };
            if i == 5 {
                menu = menu.child(div().px(px(8.)).py(px(9.)).child(rule()));
            }
            let mut item = row()
                .h(px(if self.tall { 45. } else { 39. }))
                .rounded(px(6.))
                .px(px(14.))
                .gap(px(12.))
                .when(active, |v| v.bg(rgb(self.tint())))
                .child(ic(icon, 18., c))
                .child(label(name, 14., c).font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                }));

            if i == 4 && due > 0 {
                item = item.child(spacer()).child(mono(due.to_string(), 12., g));
            }
            menu = menu.child(
                tap(("nav", i), item, Go(page), cx)
                    .hover(move |v| if active { v } else { v.bg(rgb(HI)) }),
            );
        }
        s = s.child(menu).child(spacer());
        s.when(!self.compact, |s| {
            s.child(
                col()
                    .px(px(23.))
                    .mb(px(17.))
                    .gap(px(9.))
                    .child(
                        row()
                            .justify_between()
                            .child(label("课程进度", 12., DIM))
                            .child(mono(format!("{percent}%"), 12., g)),
                    )
                    .child(progress_bar(done, g))
                    .child(mono(format!("{done:02} / {COUNT} 课"), 12., SUB)),
            )
        })
        .child(rule())
        .child(
            tap(
                "prefs",
                row()
                    .h(px(53.))
                    .px(px(25.))
                    .gap(px(12.))
                    .child(ic("settings", 18., SUB))
                    .child(label("偏好设置", 14., SUB))
                    .child(spacer())
                    .child(mono("⌘ ,", 12., DIM)),
                Go(Settings),
                cx,
            )
            .hover(|v| v.bg(rgb(HI))),
        )
    }
    pub(super) fn header(&self, cx: &Cx) -> Div {
        let nav = self.page.nav();
        let title = NAV[nav].2;
        let g = self.green();
        let sub = match self.page {
            Lesson(i) => Some(code(i)),
            Stage(n) => Some(STAGES[n].to_owned()),
            Layout(_) => Some("PCB 布线台".into()),
            Lab(i) => Some(LABS[i].title.to_owned()),
            FaultTest(i) => Some(format!("P{:02}  /  故障诊断", i + 1)),
            Workshop(i) => Some(format!("P{:02}  /  逐步实作", i + 1)),
            Project(i) => Some(format!("P{:02}", i + 1)),
            Recall(_) => Some("回忆练习".to_string()),
            _ => None,
        };
        row()
            .w_full()
            .flex_none()
            .h(px(if self.tall { 74. } else { 62. }))
            .gap(px(9.))
            .when(sub.is_some(), |s| {
                s.child(
                    tap(
                        "back",
                        row()
                            .size(px(28.))
                            .justify_center()
                            .rounded(px(5.))
                            .child(ic("back", 19., SUB)),
                        Back,
                        cx,
                    )
                    .hover(|v| v.bg(rgb(HI))),
                )
            })
            .child(
                row()
                    .gap(px(9.))
                    .h_full()
                    .flex_1()
                    .child(bold(title, 20., INK))
                    .when_some(sub, |v, t| {
                        v.child(ic("chev", 15., DIM)).child(label(t, 15., SUB))
                    })
                    .child(div().bg(rgb(g)).w(px(8.)).h(px(17.)))
                    .on_mouse_down(MouseButton::Left, |_, w, _| w.start_window_move()),
            )
            .child(div().size(px(7.)).rounded_full().bg(rgb(g)))
            .child(label("本地模式", 12., DIM))
            .child(div().h(px(16.)).w(px(1.)).mx(px(6.)).bg(rgb(EDGE)))
            .child(
                tap(
                    "theme",
                    row()
                        .gap(px(7.))
                        .h(px(32.))
                        .px(px(6.))
                        .rounded(px(4.))
                        .child(ic("palette", 17., SUB))
                        .child(label(THEME[self.progress.theme].0, 13., SUB)),
                    Go(Settings),
                    cx,
                )
                .hover(|v| v.bg(rgb(HI))),
            )
    }
    pub(super) fn stage_row(&self, n: usize, current: usize, h: f32, cx: &Cx) -> Stateful<Div> {
        let d = self.progress.stage(n);
        let active = TOPICS[current].stage == n;
        let mut v = row()
            .h(px(h))
            .child(sprite(n))
            .child(mono(
                format!("{:02}", n + 1),
                13.,
                if active { self.green() } else { DIM },
            ))
            .child(bold(STAGES[n], 15., INK));
        if active && self.wide {
            v = v.child(badge("当前", self.green()));
        }
        line_item(
            ("stage", n),
            v.child(spacer()).child(mono(
                format!("{d} / {}", span(n).len()),
                12.,
                if d == span(n).len() {
                    self.green()
                } else {
                    DIM
                },
            )),
            Go(Stage(n)),
            cx,
        )
    }
    pub(super) fn dashboard(&self, cx: &Cx) -> Div {
        let i = self.progress.next();
        let l = &self.book.lessons[i];
        let g = self.green();
        let h = if self.tall {
            252.
        } else if self.compact {
            244.
        } else {
            218.
        };
        let hero = row()
            .relative()
            .flex_none()
            .h(px(h))
            .w_full()
            .bg(rgb(self.dim()))
            .rounded(px(11.))
            .border_1()
            .border_color(rgba(g << 8 | 64))
            .overflow_hidden()
            .when(!self.progress.no_grid, |v| v.child(diagram::grid(g, true)))
            .child(
                col()
                    .flex_1()
                    .pl(px(if self.compact { 20. } else { 30. }))
                    .gap(px(8.))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(ic("terminal", 18., g))
                            .child(bold("当前课程", 13., g))
                            .child(mono("/", 13., DIM))
                            .child(mono(code(i), 13., g))
                            .child(label(STAGES[TOPICS[i].stage], 13., g)),
                    )
                    .child(bold(
                        l.title,
                        if self.compact {
                            22.
                        } else if l.title.chars().count() > 12 {
                            26.
                        } else {
                            32.
                        },
                        INK,
                    ))
                    .child(label(l.hook, if self.compact { 13. } else { 15. }, SUB))
                    .child(
                        row()
                            .mt(px(13.))
                            .gap(px(16.))
                            .child(self.primary(
                                "start",
                                if self.progress.done() == COUNT {
                                    "重新学习"
                                } else if self.progress.records[i].started {
                                    "继续学习"
                                } else {
                                    "开始学习"
                                },
                                "play",
                                Go(Lesson(i)),
                                cx,
                            ))
                            .child(row().gap(px(6.)).child(ic("clock", 15., DIM)).child(label(
                                "含盲测与实算",
                                13.,
                                SUB,
                            ))),
                    ),
            )
            .child(
                img(ImageSource::Resource(Resource::Embedded(
                    "bench.png".into(),
                )))
                .w(relative(if self.compact { 0.34 } else { 0.47 }))
                .h(px(h - 10.))
                .mr(px(10.)),
            );
        let n = if self.tall { 4 } else { 3 };
        let start = TOPICS[i].stage.min(STAGES.len() - n);
        let mut stages = panel().overflow_hidden();
        for j in start..start + n {
            if j > start {
                stages = stages.child(rule())
            }
            stages = stages.child(self.stage_row(j, i, if self.tall { 73. } else { 72. }, cx));
        }
        let left = col()
            .flex_1()
            .gap(px(14.))
            .child(self.heading("route", "学习路径", "全部阶段", Go(Map), cx))
            .child(stages);
        let right = col()
            .w(if self.compact {
                relative(1.)
            } else {
                relative(0.414)
            })
            .gap(px(14.))
            .child(self.heading("wave", "电路速练", "进入实验室", Go(Lab(0)), cx))
            .child(self.preview(cx));
        let mut bottom = div().flex().items_start().gap(px(24.)).w_full();
        if self.compact {
            bottom = bottom.flex_col().child(left.w_full().flex_none());
        } else {
            bottom = bottom.child(left);
        }
        col()
            .gap(px(if self.tall { 30. } else { 24. }))
            .child(hero)
            .child(bottom.child(right))
    }
}

/// A single layout node for the twenty segments of the pixel progress bar.
fn progress_bar(done: usize, accent: u32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let pitch = (b.size.width + px(3.)) / 20.;
            for i in 0..20 {
                let origin = b.origin + point(pitch * i as f32, px(0.));
                let rect = Bounds::new(origin, size(pitch - px(3.), b.size.height));
                let color = if i * COUNT < done * 20 {
                    accent
                } else {
                    0x2a3538
                };
                w.paint_quad(fill(rect, rgb(color)));
            }
        },
    )
    .w_full()
    .h(px(6.))
    .flex_none()
}
