//! GPUI measures variable-height rows lazily. Keeping the heading outside
//! the list lets long Chinese questions wrap without a fixed-height estimate.
use super::*;
impl Studio {
    /// Absolute item indices also work for rows whose height is still unknown.
    pub(super) fn list_edge(&self, end: bool) {
        let item_ix = if end {
            self.rows.len().saturating_sub(1)
        } else {
            0
        };
        self.list_state.scroll_to(ListOffset {
            item_ix,
            offset_in_item: px(0.),
        });
    }
    fn list_view(&self, cx: &Cx) -> impl IntoElement {
        list(
            self.list_state.clone(),
            cx.processor(|app, row, _, cx| {
                let Some(&id) = app.rows.get(row) else {
                    return div().into_any_element();
                };
                let content = match app.page {
                    Review => app.review_item(id, cx),
                    Notes => app.note_item(id, cx),
                    _ => return div().into_any_element(),
                };
                div().pb(px(14.)).child(content).into_any_element()
            }),
        )
        .flex_1()
        .min_h_0()
        .w_full()
    }
    pub(super) fn review(&self, cx: &Cx) -> Div {
        let due = self.progress.due_count(now());
        let mut heading = row()
            .gap(px(10.))
            .child(ic("review", 22., self.green()))
            .child(bold(format!("待复习   {due} 题"), 19., INK))
            .child(spacer());
        if due > 0 {
            heading = heading.child(self.primary(
                "begin",
                "开始复习",
                "play",
                Go(Recall(self.rows[0])),
                cx,
            ));
        }
        let v = col().gap(px(14.)).child(pad().child(heading).child(label(
            "答错立即重练。到期答对后按 1、3、7、14、30、60 天间隔安排下次复习。提前练习不会跳级。",
            14.,
            SUB,
        )));
        if self.rows.is_empty() {
            return v.child(
                pad()
                    .child(bold("还没有练习记录", 17., INK))
                    .child(self.para(
                        "每课有两道选择题和独立计算。先独立作答，再根据解析找出推理出错的那一步。",
                    ))
                    .child(row().child(self.primary(
                        "begin",
                        "进入课程",
                        "arrow",
                        Go(Lesson(self.progress.next())),
                        cx,
                    ))),
            );
        }

        v.child(self.list_view(cx))
    }
    fn review_item(&self, id: usize, cx: &Cx) -> AnyElement {
        let t = now();
        let g = self.green();
        let c = &self.progress.records[id / 2].cards[id % 2];
        let due = c.due <= t;
        let status = if due {
            "现在复习".to_owned()
        } else {
            format!("{} 天后", (c.due - t).div_ceil(86400))
        };
        line_item(
            ("review", id),
            row()
                .bg(rgb(PANEL))
                .rounded(px(6.))
                .py(px(14.))
                .child(mono(code(id / 2), 12., g))
                .child(
                    label(self.book.lessons[id / 2].quiz[id % 2].prompt, 14., INK)
                        .flex_1()
                        .min_w_0(),
                )
                .when(c.errors > 0, |v| {
                    v.child(label(format!("错 {} 次", c.errors), 12., WARN))
                })
                .child(badge(status, if due { g } else { DIM })),
            Go(Recall(id)),
            cx,
        )
        .into_any_element()
    }
    pub(super) fn notes(&self, cx: &Cx) -> Div {
        col().gap(px(14.)).child(row().gap(px(12.)).child(bold("收藏与实验记录",18.,INK))
            .child(spacer()).child(btn("open","打开记录目录","folder",Folder,cx)))
            .child(self.para("每课都有独立的实验与讲解模板。点「写笔记」用 macOS 文本编辑保存，回来后可从这里继续。已学过或收藏的课会自动列出。"))
            .child(self.list_view(cx))
    }
    fn note_item(&self, i: usize, cx: &Cx) -> AnyElement {
        row()
            .bg(rgb(PANEL))
            .rounded(px(8.))
            .p(px(15.))
            .gap(px(12.))
            .when(self.progress.records[i].star, |v| {
                v.child(ic("star", 16., GOLD))
            })
            .child(mono(code(i), 13., self.green()))
            .child(
                bold(self.book.lessons[i].title, 15., INK)
                    .flex_1()
                    .min_w_0(),
            )
            .child(btn(("lesson", i), "课程", "book", Go(Lesson(i)), cx))
            .child(btn(
                ("note", i),
                if self.note_files[i] {
                    "打开笔记"
                } else {
                    "写笔记"
                },
                "note",
                Note(i),
                cx,
            ))
            .into_any_element()
    }
}
