use super::*;
use crate::catalog::TRANSFERS;

impl Studio {
    pub(super) fn transfer_card(&self, i: usize, cx: &Cx) -> Div {
        let q = &TRANSFERS[i];
        let g = self.green();
        let (hint, answer) = self.practice.transfer;
        let mut trail = row().gap(px(8.)).items_center();
        for (j, stage) in ["从图上找", "中间一步", "结论"].into_iter().enumerate() {
            let visible = answer.is_some() || (hint && j < 2);
            let c = if !visible {
                DIM
            } else if j == 2 {
                g
            } else {
                INK
            };
            if j > 0 {
                trail = trail.child(ic("arrow", 14., DIM));
            }
            trail = trail.child(
                col()
                    .flex_1()
                    .min_w_0()
                    .p(px(12.))
                    .gap(px(5.))
                    .rounded(px(6.))
                    .bg(rgb(if j == 2 && visible { self.dim() } else { BG }))
                    .child(label(stage, 13., DIM))
                    .child(bold(if visible { q.path[j] } else { "?" }, 15., c)),
            );
        }
        let mut v = col()
            .gap(px(12.))
            .child(rule())
            .child(row().gap(px(10.)).child(badge("读图变式", g)).child(label(
                "先说出理由，再预测",
                14.,
                SUB,
            )))
            .child(self.para(q.question));
        if hint || answer.is_some() {
            v = v.child(trail);
        }
        if let Some(hit) = answer {
            return v
                .child(bold(
                    if hit {
                        "预测相符"
                    } else {
                        "重新沿图推一次"
                    },
                    15.,
                    if hit { g } else { GOLD },
                ))
                .child(self.para(q.why))
                .child(row().child(btn(
                    "again-transfer",
                    "合上重试",
                    "review",
                    TransferTry(None),
                    cx,
                )));
        }
        let mut opts = row().flex_wrap().gap(px(8.));
        let flip =
            (i * 3 + i / 4 + self.progress.records[i].cards[0].tries as usize).is_multiple_of(2);
        for (j, correct) in [flip, !flip].into_iter().enumerate() {
            opts = opts.child(btn(
                ("transfer", j),
                if correct { q.path[2] } else { q.trap },
                "",
                TransferTry(Some(correct)),
                cx,
            ));
        }
        v.child(opts.child(btn(
            "transfer-guide",
            if hint {
                "收起提示"
            } else {
                "卡住了，拆一步"
            },
            "book",
            TransferHint,
            cx,
        )))
    }
}
