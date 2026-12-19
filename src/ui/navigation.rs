//! Navigation and list snapshots live outside the render path.
use super::*;
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Page {
    Home,
    Map,
    Stage(usize),
    Lesson(usize),
    Labs,
    Lab(usize),
    Layout(usize),
    Projects,
    Project(usize),
    Workshop(usize),
    FaultTest(usize),
    Review,
    Recall(usize),
    Notes,
    Library,
    Settings,
}
use Page::*;
pub(super) const NAV: [(Page, S, S); 8] = [
    (Home, "home", "学习总览"),
    (Map, "map", "课程地图"),
    (Labs, "lab", "交互实验室"),
    (Projects, "cube", "工程项目"),
    (Review, "review", "间隔复习"),
    (Notes, "note", "学习笔记"),
    (Library, "book", "资源库"),
    (Settings, "settings", "偏好设置"),
];
impl Page {
    pub(super) fn nav(self) -> usize {
        match self {
            Home => 0,
            Map | Stage(_) | Lesson(_) => 1,
            Labs | Lab(_) | Layout(_) => 2,
            Projects | Project(_) | Workshop(_) | FaultTest(_) => 3,
            Review | Recall(_) => 4,
            Notes => 5,
            Library => 6,
            Settings => 7,
        }
    }
}

impl Studio {
    pub(super) fn refresh_rows(&mut self) {
        self.rows = match self.page {
            Review => self.progress.review_ids(),
            Notes => {
                self.note_files = self.book.notes(&self.base).unwrap_or_else(|e| {
                    self.notice = format!("笔记目录读取失败 · {e}");
                    [false; COUNT]
                });
                let mut ids: Vec<_> = (0..COUNT)
                    .filter(|&i| {
                        let r = &self.progress.records[i];
                        r.star || r.started || self.note_files[i]
                    })
                    .collect();
                ids.sort_by_key(|i| !self.progress.records[*i].star);
                if ids.is_empty() {
                    ids.push(self.progress.next());
                }
                ids
            }
            _ => return,
        };
        self.list_state.reset(self.rows.len());
    }

    pub(super) fn shuffle(&mut self, id: usize) {
        let round = self.progress.records[id / 2].cards[id % 2].tries as usize;
        let n = (id * 7 + id / 3 + round + 1) % 3;
        let mut order = [0, 1, 2];
        order.rotate_left(n);
        if (round + id) % 2 == 1 {
            order.swap(1, 2);
        }
        self.practice.orders[id % 2] = order;
        self.practice.answers[id % 2] = None;
    }
    pub(super) fn go(&mut self, to: Page, remember: bool) -> bool {
        if remember && self.page != to {
            if self.history.len() >= 80 {
                self.history.pop_front();
            }
            self.history.push_back(self.page);
        }
        self.scroll = ScrollHandle::new();
        self.page = to;

        self.practice = Practice::new(to);
        self.drive = None;
        self.pin = None;
        self.notice.clear();
        let mut dirty = false;
        match to {
            Notes | Review => self.refresh_rows(),
            Lesson(i) => {
                let rec = &mut self.progress.records[i];
                dirty = self.progress.current != i || !rec.started || (rec.done() && rec.tab != 0);
                self.progress.current = i;
                rec.started = true;
                if rec.done() {
                    rec.tab = 0;
                }
                self.shuffle(2 * i);
                self.shuffle(2 * i + 1);
                if let Some(id) = self.book.lessons[i].lab
                    && self.sim.id != id
                {
                    self.sim = Simulator::new(id);
                }
            }
            FaultTest(i) => self.trial = Trial::new(now() as usize % 3, self.progress.solved[i]),
            Recall(id) => self.shuffle(id),
            Lab(id) if id != self.sim.id => self.sim = Simulator::new(id),
            Home if self.sim.id != 0 => self.sim = Simulator::new(0),
            _ => {}
        }
        dirty
    }
}
