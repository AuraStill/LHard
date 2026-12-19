use super::*;
use crate::inquiry::INQUIRIES;
impl Studio {
    pub(super) fn map(&self, cx: &Cx) -> Div {
        let mut stages = panel().overflow_hidden();
        for i in 0..STAGES.len() {
            if i > 0 {
                stages = stages.child(rule());
            }
            stages = stages.child(self.stage_row(i, 63., cx));
        }
        let mut computed = 0;
        let mut diagnosed = 0;
        let mut evidence = 0;
        let mut measured = 0;
        for record in &self.progress.records {
            computed += usize::from(record.computed);
            diagnosed += usize::from(record.diagnosed);
            evidence += usize::from(record.evidence != 0);
            measured += usize::from(record.evidence == 3);
        }
        let units = TOPICS.chunk_by(|a, b| a.unit == b.unit).count();
        let summary = row()
            .gap(px(12.))
            .child(badge(format!("{} 阶段", STAGES.len()), self.green()))
            .child(label(
                format!(
                    "{COUNT} 课   /   {} 选择题   /   实算 {computed} / {COUNT}",
                    COUNT * 2
                ),
                14.,
                SUB,
            ))
            .child(spacer())
            .child(self.primary(
                "resume",
                "继续学习",
                "play",
                Go(Lesson(self.progress.next())),
                cx,
            ));
        let status = format!(
            "{units} 个单元    ·    盲测通过 {diagnosed} 课    ·    已记证据 {evidence} 课    ·    其中实测 {measured} 课"
        );
        let tips = pad().child(bold("怎么学得扎实",17.,INK))
            .child(self.para("原理、实验、盲测、讲解、练习依次进行。实算、盲测、两题和讲解自检均通过才计完成。旧版答题和自检记录保留，实物验收另外记录。"))
            .child(self.para("从第一次学习开始就保留失败记录。每周找一位同伴，互换一个反例，口头证明你的模型在什么条件下成立。课程进度和实物验收分别记录。"));
        col()
            .gap(px(16.))
            .child(summary)
            .child(label(status, 14., SUB))
            .child(stages)
            .child(tips)
    }
    pub(super) fn stage(&self, i: usize, cx: &Cx) -> Div {
        let mut view = col().gap(px(15.)).child(
            row()
                .gap(px(13.))
                .child(sprite(i))
                .child(bold(STAGES[i], 22., INK))
                .child(spacer())
                .child(mono(
                    format!("{} / {} 课", self.progress.stage(i), span(i).len()),
                    14.,
                    self.green(),
                )),
        );
        let mut lessons = panel().overflow_hidden();
        for n in span(i) {
            let l = &self.book.lessons[n];
            let r = &self.progress.records[n];
            if n == span(i).start || TOPICS[n].unit != TOPICS[n - 1].unit {
                lessons = lessons.child(
                    row()
                        .gap(px(9.))
                        .bg(rgb(self.dim()))
                        .px(px(17.))
                        .py(px(12.))
                        .child(ic("route", 16., self.green()))
                        .child(bold(TOPICS[n].unit, 15., self.green())),
                );
            } else {
                lessons = lessons.child(rule());
            }
            lessons = lessons.child(line_item(
                ("lesson", n),
                row()
                    .h(px(72.))
                    .child(mono(code(n), 13., self.green()))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(bold(l.title, 16., INK))
                            .when(self.wide, |v| v.child(label(l.hook, 13., DIM))),
                    )
                    .when(r.evidence > 0 && self.wide, |v| {
                        v.child(badge(
                            ["", "推算", "仿真", "实测"][r.evidence as usize],
                            GOLD,
                        ))
                    })
                    .when(r.computed && !self.compact, |v| {
                        v.child(badge("实算通过", self.green()))
                    })
                    .when(r.star, |v| v.child(ic("star", 16., GOLD)))
                    .child(badge(
                        if r.done() {
                            "已完成"
                        } else if r.classroom() {
                            "待验证"
                        } else if r.started {
                            "学习中"
                        } else {
                            "未开始"
                        },
                        if r.started { self.green() } else { DIM },
                    )),
                Go(Lesson(n)),
                cx,
            ));
        }
        let [title, question, hint, proof, variant, answer] = self.book.seminars[i];
        let mut seminar = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(badge("研讨题", self.green()))
                    .child(bold(title, 16., INK).flex_1().min_w_0()),
            )
            .child(self.para(question));
        for (n, (section, body)) in [
            ("提示", hint),
            ("推导", proof),
            ("变式", variant),
            ("变式解析", answer),
        ]
        .into_iter()
        .enumerate()
        {
            if n < self.practice.hint {
                seminar = seminar
                    .child(rule())
                    .child(bold(section, 14., self.green()))
                    .child(self.para(body));
            }
        }
        let mut actions = row().gap(px(10.));
        if self.practice.hint < 4 {
            actions = actions.child(btn(
                "show",
                ["给一个提示", "核对推导", "改变条件", "核对变式"][self.practice.hint],
                "chev",
                Hint(self.practice.hint + 1),
                cx,
            ));
        }
        if self.practice.hint > 0 {
            actions = actions.child(btn("hide", "重新推导", "review", Hint(0), cx));
        }
        view = view.child(lessons).child(seminar.child(actions)).child(
            tap(
                "project",
                row()
                    .p(px(17.))
                    .gap(px(12.))
                    .rounded(px(8.))
                    .bg(rgb(self.dim()))
                    .child(ic("cube", 21., self.green()))
                    .child(bold("阶段项目", 15., self.green()))
                    .child(label(self.book.projects[i].name, 15., INK))
                    .child(spacer())
                    .child(ic("arrow", 17., self.green())),
                Go(Project(i)),
                cx,
            )
            .hover(|v| v.bg(rgb(HI))),
        );
        view
    }
    pub(super) fn check(&self, k: usize, text: S, yes: bool, a: Act, cx: &Cx) -> Stateful<Div> {
        let g = self.green();
        tap(
            ("check", k),
            row()
                .gap(px(12.))
                .w_full()
                .p(px(12.))
                .rounded(px(6.))
                .bg(rgb(if yes { self.dim() } else { BG }))
                .child(
                    row()
                        .flex_none()
                        .justify_center()
                        .size(px(18.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(rgb(if yes { g } else { DIM }))
                        .when(yes, |v| v.bg(rgb(g)).child(ic("check", 15., BG))),
                )
                .child(
                    label(text, 14., if yes { g } else { SUB })
                        .flex_1()
                        .min_w_0(),
                ),
            a,
            cx,
        )
        .hover(|v| v.bg(rgb(HI)))
    }
    pub(super) fn lesson(&self, i: usize, cx: &Cx) -> Div {
        let l = &self.book.lessons[i];
        let r = &self.progress.records[i];
        let g = self.green();
        let mut tabs = row().justify_between().gap(px(8.));
        for (position, &(n, t)) in [
            (0, "理解原理"),
            (1, "动手验证"),
            (4, "盲测排错"),
            (2, "费曼讲解"),
            (3, "独立练习"),
        ]
        .iter()
        .enumerate()
        {
            let active = r.tab == n;
            let c = if active { g } else { DIM };
            tabs = tabs.child(
                tap(
                    ("tab", n),
                    row()
                        .w(relative(0.19))
                        .h(px(40.))
                        .gap(px(8.))
                        .justify_center()
                        .bg(rgb(if active { self.tint() } else { PANEL }))
                        .rounded(px(6.))
                        .child(mono(format!("0{}", position + 1), 12., c))
                        .child(bold(t, 14., c)),
                    Tab(n),
                    cx,
                )
                .hover(|s| s.opacity(0.8)),
            );
        }
        let mut v = col()
            .gap(px(16.))
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        bold(l.title, if self.compact { 19. } else { 23. }, INK)
                            .flex_1()
                            .min_w_0(),
                    )
                    .when(r.done() && !self.compact, |v| v.child(badge("已完成", g)))
                    .child(btn(
                        "star",
                        if r.star { "已收藏" } else { "收藏" },
                        "star",
                        Bookmark(i),
                        cx,
                    ))
                    .child(btn("note", "写笔记", "note", Note(i), cx)),
            )
            .child(tabs);
        match r.tab {
            4 => v = v.child(self.investigation(i, cx)),
            0 => {
                v = v
                    .child(self.bridge_panel(i, cx))
                    .child(
                        pad()
                            .child(bold(INQUIRIES[i].title, 17., g))
                            .child(self.para(INQUIRIES[i].lesson)),
                    )
                    .child(bold(
                        if TOPICS[i].experiment.is_some() {
                            "公式与单位"
                        } else {
                            "原理与边界"
                        },
                        17.,
                        INK,
                    ))
                    .child(self.para(l.body[0]))
                    .child(self.para(l.body[1]))
                    .child(
                        row()
                            .gap(px(13.))
                            .p(px(15.))
                            .bg(rgb(self.dim()))
                            .rounded(px(7.))
                            .child(ic("terminal", 18., g))
                            .child(
                                mono(l.formula, if self.compact { 14. } else { 16. }, g)
                                    .flex_1()
                                    .min_w_0(),
                            ),
                    )
                    .child(
                        pad()
                            .child(bold("推演示例", 16., g))
                            .child(self.para(l.example)),
                    )
                    .child(self.read_figure(i, cx))
                    .child(
                        row()
                            .gap(px(12.))
                            .child(btn(
                                "outline",
                                "本阶段目录",
                                "map",
                                Go(Stage(TOPICS[i].stage)),
                                cx,
                            ))
                            .child(spacer())
                            .child(self.primary("practice", "动手验证", "arrow", Tab(1), cx)),
                    );
            }
            1 => {
                if matches!(TOPICS[i].key, "07.01" | "schematic") {
                    v=v.child(self.para("先在指示板分配端点，再转到布线台。布线台固定使用参考网络，独立画板的步骤在 P07 工程包《首板从零实作》。"));
                }
                if matches!(TOPICS[i].key, "07.05" | "channel") {
                    v = v.child(self.heading("chip", "PCB 布线台", "开始连线", Go(Layout(0)), cx));
                }
                match TOPICS[i].key {
                    "continuity" => v = v.child(self.empty_board(cx)),
                    "01.03" => v = v.child(pad().child(self.breadboard(cx))),
                    "07.06" => v = v.child(self.probe_panel(cx)),
                    "ledrange" => v = v.child(self.tolerance(cx)),
                    "steer" | "optics" => v = v.child(self.signal_chain(cx)),
                    "blindtrack" | "factor" | "09.01" | "09.06" => {
                        v = v.child(self.course_comparison(cx))
                    }
                    "07.01" | "schematic" | "erc" => v = v.child(self.indicator(cx)),
                    "netdiff" => v=v.child(self.para("原理页核对的是 Pico 载板的 SDA。下面换回独立指示板，用同样的方法把 J2.1 从 LED_A 改到 3V3，检查哪两条网分别少了和多了一个脚。")).child(self.indicator(cx)),
                    "faultlab" | "08.06" | "interlock" | "08.05" => {
                        v = v.child(self.replay_panel(cx))
                    }
                    _ => {}
                }
                if TOPICS[i].key == "steer" {
                    v=v.child(self.para("上面的控制器固定使用增益 30。下面单独研究换增益后的几何目标，不读取上方探头或编码器数据。单帧复验见工程包 v4《无动力标定》。"));
                }
                if TOPICS[i].key == "faultlab" {
                    v=v.child(self.para("上图是固定的 C 程序日志，每窗 50 ms，第三个连续零计数时锁停。下方只推算反应时间，修改参数不会改写上图。先用 3 窗、50 ms 对照，再改成 20 ms。"));
                }
                let lab = if let Some(e) = &TOPICS[i].experiment {
                    self.sweep_view(e, cx)
                } else {
                    self.experiment(cx)
                };
                v = v
                    .when(TOPICS[i].experiment.is_none(), |v| {
                        v.child(self.para(l.task))
                    })
                    .child(lab)
                    .child(self.evidence_panel(i, cx))
                    .child(
                        row()
                            .gap(px(14.))
                            .child(btn("log", "记录预测与读数", "note", Note(i), cx))
                            .child(spacer())
                            .child(self.primary("teach", "盲测排错", "arrow", Tab(4), cx)),
                    );
            }
            2 => {
                let show_plot = self.practice.hint == 3;
                v = v.child(
                    pad().child(bold("假设对方从未学过硬件",17.,g))
                    .child(self.para(l.teach))
                    .child(label("先用自己的话说 90 秒。卡住时，写下第一句解释不清的话。",14.,SUB))
                    .child(rule())
                    .child(row().flex_wrap().gap(px(8.))
                        .child(bold("再教一次 · 解释条件变化",15.,g))
                        .child(spacer())
                        .child(btn("teach-figure",if show_plot {"收起题图"} else {"只看题图"},"book", Hint(if show_plot {0} else {3}),cx)))
                    .when(show_plot, |v| v.child(self.figure_plot(i)))
                    .child(self.para(crate::catalog::TRANSFERS[i].question))
                    .child(label("先凭记忆重画，需要时只看题图。指出改了哪个条件、结果会怎样、如何验证。",14.,SUB))
                    .child(row().flex_wrap().gap(px(12.))
                        .child(btn("explain","写下解释","note",Note(i),cx))
                        .child(btn("lookup","回看讲义","back",Tab(0),cx))),
                ).child(bold("自检清单",16.,INK));
                for (k, t) in [
                    "我先做了预测，再用实验、手算或实测核对了结果。",
                    "我能用日常语言解释因果，并说清关键量和单位。",
                    "我给出了一个反例或边界条件，修正了原来的解释。",
                ]
                .iter()
                .enumerate()
                {
                    v = v.child(self.check(k, t, r.checked[k], Check(k), cx));
                }
                v = v.child(row().justify_end().child(self.primary(
                    "test",
                    "独立练习",
                    "arrow",
                    Tab(3),
                    cx,
                )));
            }
            _ => {
                v = v
                    .child(self.numeric(i, cx))
                    .child(self.quiz(i * 2, cx))
                    .child(self.quiz(i * 2 + 1, cx));
                if r.done() {
                    v = v.child(
                        row()
                            .gap(px(12.))
                            .child(badge("本课已完成", g))
                            .child(label("复习时间已安排", 13., SUB))
                            .child(spacer())
                            .child(if i + 1 == span(TOPICS[i].stage).end {
                                self.primary(
                                    "finish",
                                    "进入阶段项目",
                                    "cube",
                                    Go(Project(TOPICS[i].stage)),
                                    cx,
                                )
                            } else {
                                self.primary("finish", "下一课", "arrow", Go(Lesson(i + 1)), cx)
                            }),
                    );
                } else if r.classroom() {
                    v = v.child(
                        row()
                            .flex_wrap()
                            .gap(px(12.))
                            .child(label(
                                "答题与讲解已记录。完成下列项目后计入进度。",
                                14.,
                                SUB,
                            ))
                            .when(!r.computed, |v| {
                                v.child(btn("calc", "独立计算", "terminal", Tab(3), cx))
                            })
                            .when(!r.diagnosed, |v| {
                                v.child(btn("blind", "盲测排错", "lab", Tab(4), cx))
                            }),
                    );
                } else if r.cards.iter().all(|c| c.passed) {
                    v = v.child(
                        row()
                            .gap(px(12.))
                            .child(label("两题已通过，请补全讲解自检、实算与盲测。", 14., SUB))
                            .child(spacer())
                            .child(self.primary("checklist", "讲解自检", "arrow", Tab(2), cx)),
                    );
                } else {
                    v = v.child(label(
                        "本课需通过实算、盲测、两题与讲解自检。答错的题会立即进入复习队列。",
                        13.,
                        DIM,
                    ));
                }
            }
        }
        v
    }
    pub(super) fn quiz(&self, id: usize, cx: &Cx) -> Div {
        let i = id / 2;
        let j = id % 2;
        let l = &self.book.lessons[i];
        let q = &l.quiz[j];
        let g = self.green();
        let answer = self.practice.answers[j];
        let recall = matches!(self.page, Recall(_));
        let mut v = pad()
            .child(
                row()
                    .gap(px(10.))
                    .child(badge(
                        if j == 0 {
                            "基础检验"
                        } else {
                            "条件变式"
                        },
                        g,
                    ))
                    .child(mono(code(i), 12., DIM))
                    .when(!recall && self.progress.records[i].cards[j].passed, |v| {
                        v.child(ic("check", 17., g))
                    }),
            )
            .child(bold(q.prompt, 17., INK))
            .when(j == 1 && TOPICS[i].experiment.is_some(), |v| {
                v.child(label(BRIDGES[i].steps[0].1, 14., SUB).line_height(px(23.)))
                    .child(label(BRIDGES[i].steps[1].1, 14., SUB).line_height(px(23.)))
            });
        for (n, &k) in self.practice.orders[j].iter().enumerate() {
            let c = match answer {
                Some(_) if k == 0 => g,
                Some(a) if k == a => WARN,
                _ => SUB,
            };
            let line = row()
                .p(px(12.))
                .gap(px(12.))
                .rounded(px(6.))
                .bg(rgb(if c == g { self.dim() } else { BG }))
                .child(mono(["A", "B", "C"][n], 14., c))
                .child(label(q.options[k], 15., c).flex_1().min_w_0())
                .when(c == g, |v| v.child(ic("check", 17., g)));
            if answer.is_none() {
                v = v.child(
                    tap(("option", id * 3 + n), line, Answer(id, k), cx).hover(|s| s.bg(rgb(HI))),
                );
            } else {
                v = v.child(line);
            }
        }
        if let Some(k) = answer {
            v = v
                .child(rule())
                .child(bold(
                    if k == 0 {
                        "回答正确"
                    } else {
                        "需要修正"
                    },
                    15.,
                    if k == 0 { g } else { WARN },
                ))
                .child(self.para(q.reason));
            let mut actions = row().gap(px(12.));
            if k != 0 {
                actions = actions.child(btn(("retry", id), "再试一次", "review", Retry(id), cx));
            }
            if recall {
                let next = self.progress.next_due(now(), id);
                actions = actions
                    .child(btn("study", "回到本课", "book", Go(Lesson(i)), cx))
                    .child(spacer())
                    .child(self.primary(
                        "next",
                        if next.is_some() {
                            "下一题"
                        } else {
                            "复习总览"
                        },
                        "arrow",
                        Go(next.map(Recall).unwrap_or(Review)),
                        cx,
                    ));
            }
            if k != 0 || recall {
                v = v.child(actions);
            }
        }
        v
    }
}
