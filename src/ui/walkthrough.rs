// Opt-in GPUI smoke test. Run as a separate build and never load a learner profile.
use super::*;
use crate::inquiry::{Action as Q, Phase};
use std::io::Write;
pub fn isolated() -> PathBuf {
    let p = std::env::temp_dir().join(format!("lhard-audit-{}-{}", std::process::id(), now()));
    fs::create_dir(&p).unwrap();
    eprintln!("test directory {}", p.display());
    p
}
impl Studio {
    pub fn walk(&mut self, win: &mut Window, cx: &mut Context<Self>, frame: usize) {
        if frame == 0 && std::env::args_os().any(|a| a == "--profile-review") {
            for (i, card) in self
                .progress
                .records
                .iter_mut()
                .flat_map(|r| &mut r.cards)
                .enumerate()
            {
                card.answer(false, (133 * i % 283) as u64);
            }
            self.dispatch(Go(Review), cx);
            self.profile_review(win, cx, 0);
            return;
        }
        let i = frame / 16;
        if frame >= COUNT * 16 {
            self.check_lists(win, cx, frame - COUNT * 16);
            return;
        }
        assert!(self.notice.is_empty(), "{}", self.notice);
        let mut send = |a| self.dispatch(a, cx);
        match frame % 16 {
            0 => send(Go(Lesson(i))),
            1 => {
                send(Node(1));
                send(TransferHint)
            }
            2 => {
                send(Node(2));
                send(TransferTry(Some(false)))
            }
            3 => {
                send(Hint(1));
                send(TransferTry(None));
                send(TransferTry(Some(true)))
            }
            4 => send(Tab(1)),
            5 => {
                if let Some(e) = &TOPICS[i].experiment {
                    send(SelectX(2));
                    send(SelectY(2));
                    send(Predict(e.trend(2, 2)));
                } else {
                    send(Reset);
                    send(Adjust(0, true));
                }
            }
            6 => {
                if TOPICS[i].experiment.is_some() {
                    send(LogSweep);
                    send(LogSweep);
                    let expected = TOPICS[i]
                        .experiment
                        .as_ref()
                        .unwrap()
                        .inverse(2, i)
                        .feasible;
                    for k in 0..4 {
                        if expected & (1 << k) != 0 {
                            send(ToggleInput(k))
                        }
                    }
                    send(CheckInputs)
                } else {
                    send(Log);
                    send(Log)
                }
                match TOPICS[i].key {
                    "continuity" => {
                        send(Socket(Some(4)));
                        send(Socket(Some(5)));
                    }
                    "ledrange" => send(Resistor(1200)),
                    "07.06" => {
                        send(Touch(1));
                        send(UndoProbe);
                        for p in [6, 7, 2, 3] {
                            send(Touch(p));
                        }
                        send(Decide(1));
                    }
                    "steer" => send(RunFrame),
                    "optics" => {
                        send(SetFrame(0, 0));
                        send(SetFrame(1, 0));
                        send(RunFrame);
                    }
                    _ => {}
                }
                if TOPICS[i].key == "schematic" {
                    for k in 0..8 {
                        send(PickNet(crate::layout::net(0, k)));
                        send(AssignNet(k));
                    }
                    send(NetCheck);
                }
                if TOPICS[i].key == "faultlab" {
                    send(Replay(3, 4));
                } else if TOPICS[i].key == "07.06" {
                    assert_eq!(self.meter.possible(), 1);
                }
            }
            7 => send(Tab(4)),
            8 => send(Investigate(Q::Same)),
            9 => send(Investigate(Q::Distinct)),
            10 => send(Investigate(Q::Predict(0))),
            11 => {
                let k = self.practice.investigation.target;
                self.dispatch(Investigate(Q::Infer(k)), cx);
            }
            12 => {
                assert_eq!(self.practice.investigation.phase, Phase::Review(true));
                self.dispatch(Tab(2), cx);
            }
            13 => {
                send(Hint(3));
                for j in 0..3 {
                    send(Check(j))
                }
            }
            14 => {
                send(Tab(3));
                send(KeyIn('9'));
                send(KeyIn('9'));
                send(KeyIn('9'));
                send(KeyIn('9'));
                send(KeyIn('9'));
                send(KeyIn('='));
            }
            _ => {
                send(KeyIn('C'));
                for ch in BRIDGES[i].expected.to_string().chars() {
                    self.dispatch(KeyIn(ch), cx);
                }
                self.dispatch(KeyIn('='), cx);
                for j in 0..2 {
                    let id = 2 * i + j;
                    self.dispatch(Answer(id, 1), cx);
                    self.dispatch(Retry(id), cx);
                    self.dispatch(Answer(id, 0), cx);
                }
                assert!(self.progress.records[i].done());
                let mut log = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.base.join("walk.tsv"))
                    .unwrap();
                writeln!(
                    log,
                    "{}\t{}\t{}\t{} {}\t{}",
                    code(i),
                    TOPICS[i].key,
                    self.book.lessons[i].title,
                    BRIDGES[i].expected,
                    BRIDGES[i].unit,
                    if let Some(e) = &TOPICS[i].experiment {
                        format!("{} → {} {}", e.result_at(0, 2), e.result_at(2, 2), e.unit)
                    } else {
                        self.sim
                            .readings()
                            .map(|(name, v)| format!("{name} {v}"))
                            .join(" · ")
                    }
                )
                .unwrap();
            }
        }
        cx.on_next_frame(win, move |app, win, cx| app.walk(win, cx, frame + 1));
        cx.notify();
    }

    // A whole catalog stresses virtualization, focus restoration and scrolling
    // differently from one lesson. Inspect measured bounds after each paint.
    fn check_lists(&mut self, win: &mut Window, cx: &mut Context<Self>, step: usize) {
        assert!(self.notice.is_empty(), "{}", self.notice);
        match step {
            0 => self.dispatch(Go(Review), cx),
            1 | 4 => {
                let n = if step == 1 { COUNT * 2 } else { COUNT };
                assert_eq!(self.list_state.item_count(), n);
                assert!(self.list_state.bounds_for_item(0).is_some());
                assert!(self.list_state.bounds_for_item(n - 1).is_none());
                self.list_edge(true);
            }
            2 | 5 => {
                let bounds = self
                    .list_state
                    .bounds_for_item(self.rows.len() - 1)
                    .expect("last row painted");
                assert!(
                    bounds.size.height > px(0.) && bounds.bottom() <= win.viewport_size().height
                );
                self.list_edge(false);
            }
            3 => self.dispatch(Go(Notes), cx),
            6 => self.dispatch(Go(Layout(0)), cx),
            7 => self.dispatch(Go(Layout(1)), cx),
            8 => self.dispatch(Go(Workshop(6)), cx),
            9 => self.dispatch(Go(Workshop(7)), cx),
            10 => self.dispatch(Go(FaultTest(7)), cx),
            11 => self.dispatch(Go(Settings), cx),
            12 => self.dispatch(Back, cx),
            _ => {
                assert_eq!(self.page, FaultTest(7));
                let (result, warning) = Progress::load(&self.base);
                assert!(warning.is_empty());
                assert_eq!(result.done(), COUNT);
                let sweeps = TOPICS.iter().filter(|t| t.experiment.is_some()).count();
                for (file, n) in [("参数实验.csv", sweeps), ("仿真读数.csv", COUNT - sweeps)]
                {
                    let csv = fs::read_to_string(self.base.join(file)).unwrap();
                    assert_eq!(
                        csv.lines().count(),
                        n + 1,
                        "{file} duplicate or missing record"
                    );
                }
                eprintln!(
                    "GPUI OK {COUNT} lessons · {} lesson frames + {step} list and navigation frames",
                    COUNT * 16
                );
                cx.quit();
                return;
            }
        }
        cx.on_next_frame(win, move |app, win, cx| app.check_lists(win, cx, step + 1));
        cx.notify();
    }
}

/// Force identical invalidations on a mature review page. No external side effects.
impl Studio {
    fn profile_review(&self, win: &mut Window, cx: &mut Context<Self>, frame: usize) {
        if frame == 180 {
            eprintln!("Review benchmark complete · 180 frames");
            cx.quit();
            return;
        }
        cx.on_next_frame(win, move |app, win, cx| {
            app.profile_review(win, cx, frame + 1)
        });
        cx.notify();
    }
}
