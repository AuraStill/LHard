use super::*;
use crate::inquiry::{
    Action::{Distinct, Infer, Predict as Forecast, Restart, Same},
    INQUIRIES,
    Phase::{Explain, Plan, Predict, Review},
};

impl Studio {
    pub(super) fn investigation(&self, i: usize, cx: &Cx) -> Div {
        let run = &self.practice.investigation;
        let case = &INQUIRIES[i];
        let g = self.green();
        let mut v = pad()
            .child(
                row()
                    .gap(px(8.))
                    .child(badge("双假设盲测", g))
                    .child(label("教学情境  /  只在下列两种解释中判断", 13., SUB))
                    .child(spacer())
                    .when(self.progress.records[i].diagnosed, |v| {
                        v.child(badge("曾通过", g))
                    }),
            )
            .child(self.para(case.setup));
        let mut cards = row().items_start().gap(px(10.));
        for (j, cause) in case.causes.iter().enumerate() {
            let show = matches!(run.phase, Review(_));
            let chosen = show && run.target == j;
            let tint = if chosen { g } else { SUB };
            cards = cards.child(
                col()
                    .flex_1()
                    .min_w_0()
                    .p(px(14.))
                    .gap(px(6.))
                    .rounded(px(6.))
                    .bg(rgb(if chosen { self.dim() } else { BG }))
                    .child(mono(if j == 0 { "A" } else { "B" }, 14., tint))
                    .child(bold(*cause, 15., INK))
                    .when(show, |v| {
                        v.child(ic("arrow", 15., tint))
                            .child(bold(case.results[j], 16., tint))
                            .child(label(
                                if chosen {
                                    "符合本次观测"
                                } else {
                                    "与本次观测矛盾"
                                },
                                13.,
                                tint,
                            ))
                    }),
            );
        }
        v = v.child(cards).child(rule());
        let option = |id: usize, caption: S, action| {
            tap(
                ("inquiry-option", id),
                row()
                    .w_full()
                    .p(px(13.))
                    .gap(px(12.))
                    .rounded(px(6.))
                    .bg(rgb(HI))
                    .child(mono(format!("0{}", id + 1), 13., g))
                    .child(label(caption, 15., INK).flex_1().min_w_0())
                    .child(ic("chev", 16., SUB)),
                Investigate(action),
                cx,
            )
            .hover(|v| v.bg(rgb(EDGE)))
        };
        if run.common_seen {
            v = v.child(label(
                format!(
                    "{}  →  {}。两种解释都能得到这个结果，还不能下结论。",
                    case.common.0, case.common.1
                ),
                15.,
                GOLD,
            ));
        }
        match run.phase {
            Plan => {
                v = v.child(bold("01   你会先查哪一项？", 16., g));
                for n in 0..2 {
                    if n == run.test_order {
                        v = v.child(option(n, case.test, Distinct));
                    } else if !run.common_seen {
                        v = v.child(option(n, case.common.0, Same));
                    }
                }
            }
            Predict => {
                v = v
                    .child(bold("02   假设 A 成立，预测读数", 16., g))
                    .child(self.para(case.test));
                for n in 0..2 {
                    let k = n ^ run.reading_order;
                    v = v.child(option(n, case.results[k], Forecast(k)));
                }
            }
            Explain | Review(_) => {
                v = v
                    .child(label(
                        format!(
                            "假设 A 时你的预测   ·   {}",
                            case.results[run.forecast.unwrap()]
                        ),
                        14.,
                        SUB,
                    ))
                    .child(bold(
                        format!(
                            "本次观测   /   {}   →   {}",
                            case.test, case.results[run.target]
                        ),
                        17.,
                        g,
                    ));
                if let Review(ok) = run.phase {
                    let msg = if ok {
                        "预测与判断均正确"
                    } else if run.forecast != Some(0) {
                        "对 A 的预测有误，先检查两条因果关系"
                    } else {
                        "判断与观测矛盾，重新对照预期读数"
                    };
                    v = v
                        .child(bold(msg, 16., if ok { g } else { GOLD }))
                        .child(self.para(case.reasoning))
                        .child(
                            row()
                                .gap(px(9.))
                                .child(btn("again", "重新抽取", "review", Investigate(Restart), cx))
                                .child(btn("review-lesson", "回看推导", "book", Tab(0), cx))
                                .child(spacer())
                                .child(self.primary("express", "闭卷讲解", "arrow", Tab(2), cx)),
                        );
                } else {
                    v = v
                        .child(bold("03   哪一种解释符合本次观测？", 16., INK))
                        .child(label("已知 A 时的预测与本次隐藏的情境可能不同。", 14., SUB))
                        .child(
                            row()
                                .gap(px(12.))
                                .child(btn("a", "支持 A", "", Investigate(Infer(0)), cx))
                                .child(btn("b", "支持 B", "", Investigate(Infer(1)), cx)),
                        );
                }
            }
        }
        v
    }
}
