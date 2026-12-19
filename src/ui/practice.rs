//! Presentation state scoped to one visit. Navigation clears pending answers,
//! probe selections and revealed hints together, including on Back.
use super::*;

pub(super) const FIRST_CASE: ([usize; 5], bool) = ([3, 1, 1, 1, 0], false);
pub(super) struct Practice {
    pub candidate: Option<u16>,
    pub frame_lab: ([usize; 5], bool),
    pub inverse: (u8, bool, usize),
    pub investigation: crate::inquiry::Run,
    pub sweep: (usize, usize),
    pub prediction: Option<usize>,
    pub sockets: [Option<usize>; 2],
    pub hint: usize,
    pub logged: bool,
    pub transfer: (bool, Option<bool>),
    pub node: usize,
    pub entry: Entry,
    pub answers: [Option<usize>; 2],
    pub orders: [[usize; 3]; 2],
}
impl Practice {
    pub(super) fn new(page: Page) -> Self {
        let lesson = if let Lesson(i) = page { i } else { 0 };
        Self {
            inverse: (0, false, lesson),
            candidate: None,
            frame_lab: FIRST_CASE,
            investigation: crate::inquiry::Run::fresh(),
            sockets: [None; 2],
            sweep: if TOPICS[lesson].key == "faultlab" {
                (1, 1)
            } else {
                (3, 0)
            },
            prediction: None,
            hint: 0,
            logged: false,
            transfer: (false, None),
            node: 0,
            entry: Entry::default(),
            answers: [None; 2],
            orders: [[0, 1, 2]; 2],
        }
    }
    pub(super) fn select(&mut self, x: usize, y: usize) {
        self.sweep = (x, y);
        self.prediction = None;
        self.logged = false;
        self.inverse = (0, false, self.inverse.2);
    }
}
