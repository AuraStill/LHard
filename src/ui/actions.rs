//! Route typed user actions. Only durable changes need a profile write.
use super::*;
#[derive(Copy, Clone, Debug)]
pub(super) enum Act {
    RoadCheck(usize, usize),
    ToggleInput(usize),
    CheckInputs,
    NextInputs,
    Replay(usize, usize),
    PickNet(usize),
    AssignNet(usize),
    ClearNets,
    NetCheck,
    Investigate(crate::inquiry::Action),
    Choose(usize, usize, usize),
    SelectX(usize),
    SelectY(usize),
    Predict(usize),
    Mark(u8),
    LogSweep,
    Socket(Option<usize>),
    TransferTry(Option<bool>),
    TransferHint,
    Touch(usize),
    UndoProbe,
    Decide(usize),
    SwapSpecimen,
    Resistor(u16),
    SetFrame(usize, usize),
    ResetFrame,
    RunFrame,
    Node(usize),
    KeyIn(char),
    Hint(usize),
    Station(usize),
    WorkDone(usize),
    Probe(usize),
    Diagnose(usize),
    NextFault,
    Pin(usize),
    Join(usize),
    Unwire(bool),
    ExportBoard,
    Log,
    Drive,
    Go(Page),
    Tab(usize),
    Bookmark(usize),
    Check(usize),
    Evidence(usize, usize),
    Adjust(usize, bool),
    Step,
    Reset,
    Answer(usize, usize),
    Retry(usize),
    Note(usize),
    Kit(usize),
    Folder,
    Link(S),
    Theme(usize),
    Text(usize),
    Grid,
    Back,
}

impl Studio {
    fn launch(&mut self, request: Open, cx: &mut Cx) {
        if self.opening {
            self.notice = "已有文件正在打开，请稍候".into();
            return;
        }
        self.opening = true;
        let (base, book) = (self.base.clone(), self.book.clone());
        let task = cx
            .background_executor()
            .spawn(async move { request.run(&book, &base) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.opening = false;
                if app.page == Notes {
                    app.refresh_rows();
                }
                if let Err(e) = result {
                    app.notice = format!("打开失败 · {e}");
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn dispatch(&mut self, a: Act, cx: &mut Context<Self>) {
        let mut dirty = false;
        self.notice.clear();
        match a {
            RoadCheck(scene, n) => self.course_choice = (scene, n),
            Replay(scene, n) => self.replay = (scene, n),
            PickNet(n) => self.net = n,
            NetCheck => self.net_check = true,
            ClearNets => {
                self.progress.indicator = [0; 8];
                self.net_check = false;
                dirty = true;
            }
            AssignNet(n) => {
                dirty = self.progress.indicator[n] != self.net;
                self.progress.indicator[n] = self.net;
                self.net_check = false;
            }
            Investigate(a) => {
                if let Lesson(i) = self.page
                    && self.practice.investigation.step(a)
                {
                    dirty = !std::mem::replace(&mut self.progress.records[i].diagnosed, true);
                }
            }
            Socket(pin) => {
                self.practice.sockets = match (self.practice.sockets, pin) {
                    ([Some(a), None], Some(b)) if a != b => [Some(a), Some(b)],
                    (_, p) => [p, None],
                };
            }
            Choose(d, j, k) => self.design[d][j] = k,
            ToggleInput(n) => {
                self.practice.inverse.0 ^= 1 << n;
                self.practice.inverse.1 = false;
            }
            CheckInputs => self.practice.inverse.1 = true,
            NextInputs => {
                self.practice.inverse = (0, false, self.practice.inverse.2.wrapping_add(1))
            }
            SelectX(n) => self.practice.select(n, self.practice.sweep.1),
            SelectY(n) => self.practice.select(self.practice.sweep.0, n),
            Predict(n) => {
                if let Lesson(i) = self.page
                    && let Some(e) = &TOPICS[i].experiment
                {
                    if self.practice.prediction.is_none()
                        && n == e.trend(self.practice.sweep.0, self.practice.sweep.1)
                    {
                        dirty = !std::mem::replace(&mut self.progress.records[i].predicted, true);
                    }
                    if self.practice.prediction != Some(n) {
                        self.practice.logged = false;
                    }
                    self.practice.prediction = Some(n)
                }
            }
            Mark(n) => {
                if let Lesson(i) = self.page {
                    let record = &mut self.progress.records[i];
                    record.evidence = if record.evidence == n { 0 } else { n };
                    dirty = true;
                }
            }
            // Repeated clicks on the same observation must not append rows.
            LogSweep | Log if self.practice.logged => return,
            LogSweep => {
                if let Lesson(i) = self.page
                    && let Some(prediction) = self.practice.prediction
                {
                    match self
                        .book
                        .log_sweep(&self.base, i, self.practice.sweep, prediction)
                    {
                        Ok(()) => self.practice.logged = true,
                        Err(err) => self.notice = err.to_string(),
                    }
                }
            }
            Drive => {
                self.drive = if self.drive.is_some() {
                    None
                } else {
                    Some(std::time::Instant::now())
                }
            }
            Probe(n) => {
                self.trial.revealed[n] = true;
                if self.trial.verdict != Verdict::Solved {
                    self.trial.verdict = Verdict::Pending;
                }
            }
            Diagnose(k) => {
                if let FaultTest(i) = self.page {
                    self.trial.verdict = self.trial.infer(&self.cases[i], k);
                    if self.trial.verdict == Verdict::Solved {
                        self.progress.solved[i] |= 1 << k;
                        dirty = true;
                    }
                }
            }
            NextFault => {
                if let FaultTest(i) = self.page {
                    self.trial = Trial::new(self.trial.target + 1, self.progress.solved[i]);
                    self.scroll = ScrollHandle::new();
                }
            }
            Resistor(r) => self.practice.candidate = Some(r),
            ResetFrame => self.practice.frame_lab = FIRST_CASE,
            SetFrame(k, j) => {
                self.practice.frame_lab.0[k] = j;
                self.practice.frame_lab.1 = false;
            }
            RunFrame => self.practice.frame_lab.1 = true,
            Touch(p) => self.meter.touch(p),
            UndoProbe => self.meter.undo(),
            Decide(i) => self.meter.answer = Some(i),
            SwapSpecimen => self.meter = crate::practical::Meter::new(self.meter.target + 1),
            TransferHint => self.practice.transfer.0 = !self.practice.transfer.0,
            TransferTry(a) => self.practice.transfer = (false, a),
            Node(n) => self.practice.node = n,
            KeyIn(ch) => {
                if let Lesson(i) = self.page
                    && self.practice.entry.edit(ch, BRIDGES[i].expected)
                {
                    dirty = !std::mem::replace(&mut self.progress.records[i].computed, true);
                }
            }
            Station(k) => {
                if let Workshop(i) = self.page {
                    self.progress.station[i] = k;
                    self.scroll = ScrollHandle::new();
                    self.pin = None;
                    dirty = true;
                }
            }
            WorkDone(k) => {
                if let Workshop(i) = self.page {
                    self.progress.work[i] ^= 1 << k;
                    dirty = true;
                }
            }
            Hint(n) => self.practice.hint = n,
            Join(n) => {
                if let Layout(i) = self.page {
                    dirty = crate::layout::connect(&mut self.pin, n, &mut self.progress.routes[i]);
                }
            }
            Unwire(all) => {
                if let Layout(i) = self.page {
                    self.pin = None;
                    let wires = &mut self.progress.routes[i];
                    if all {
                        wires.clear();
                    } else {
                        wires.pop();
                    }
                    dirty = true;
                }
            }
            ExportBoard => {
                if let Layout(i) = self.page {
                    self.launch(Open::Board(i, self.progress.routes[i].clone()), cx);
                }
            }
            Pin(n) => self.pin = Some(n),
            Log => match self.sim.log(&self.base) {
                Ok(()) => self.practice.logged = true,
                Err(e) => self.notice = e.to_string(),
            },
            Go(p) => dirty = self.go(p, true),
            Back => {
                let p = self.history.pop_back().unwrap_or(Home);
                dirty = self.go(p, false);
            }
            Tab(t) => {
                self.practice.hint = 0;
                self.drive = None;
                let tab = &mut self.progress.records[self.progress.current].tab;
                dirty = *tab != t;
                *tab = t;
                self.scroll = ScrollHandle::new();
            }
            Bookmark(i) => {
                let r = &mut self.progress.records[i];
                r.star = !r.star;
                dirty = true;
            }
            Check(k) => {
                let s = &mut self.progress.records[self.progress.current].checked[k];
                *s = !*s;
                dirty = true;
            }
            Evidence(i, k) => {
                let s = &mut self.progress.checks[i][k];
                *s = !*s;
                dirty = true;
            }
            Adjust(i, up) => self.sim.change(i, up),
            Step => self.sim.step_cpu(),
            Reset => self.sim = Simulator::new(self.sim.id),
            Answer(id, k) => {
                if self.practice.answers[id % 2].is_none() {
                    self.practice.answers[id % 2] = Some(k);
                    self.progress.records[id / 2].cards[id % 2].answer(k == 0, now());
                    dirty = true;
                }
            }
            Retry(id) => self.shuffle(id),
            Note(i) => self.launch(Open::Note(i), cx),
            Kit(i) => self.launch(Open::Kit(i), cx),
            Folder => self.launch(Open::Folder, cx),
            Link(url) => cx.open_url(url),
            Theme(n) => {
                dirty = self.progress.theme != n;
                self.progress.theme = n;
            }
            Text(n) => {
                dirty = self.progress.text != n;
                self.progress.text = n;
            }
            Grid => {
                self.progress.no_grid = !self.progress.no_grid;
                dirty = true;
            }
        }
        if matches!(a, Adjust(..) | Step | Reset) {
            self.drive = None;
            self.practice.logged = false;
            if self.sim.challenge().1 && !self.progress.challenges[self.sim.id] {
                self.progress.challenges[self.sim.id] = true;
                dirty = true;
            }
        }
        if dirty {
            // An unrelated click does not mean the previous write succeeded.
            self.save_error = match self.progress.save(&self.base) {
                Ok(()) => String::new(),
                Err(e) => format!("进度未保存 · {e}"),
            };
        }
        cx.notify();
    }
}
