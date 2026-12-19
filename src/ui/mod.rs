//! GPUI window and application shell. The curriculum, simulation and profile
//! modules are usable without a display or a running event loop.
use crate::{
    Close,
    art::SPRITES,
    bridge::{BRIDGES, Entry},
    course::*,
    diagnosis::{self, Case, Trial, Verdict},
    labs::*,
    progress::{Progress, now},
    storage::Open,
};
use gpui::{prelude::*, *};
use std::{collections::VecDeque, fs, path::PathBuf, sync::Arc};
mod actions;
mod navigation;
mod practice;
#[cfg(feature = "walkthrough")]
mod walkthrough;
use actions::Act::{self, *};
use navigation::{
    NAV,
    Page::{self, *},
};
use practice::{FIRST_CASE, Practice};

pub(crate) struct Studio {
    practice: Practice,
    _writer: Option<fs::File>,
    opening: bool,
    rows: Vec<usize>,
    note_files: [bool; COUNT],
    list_state: ListState,
    meter: crate::practical::Meter,
    course_choice: (usize, usize),
    net: usize,
    net_check: bool,
    replay: (usize, usize),
    design: [[usize; 3]; 2],
    drive: Option<std::time::Instant>,
    pin: Option<usize>,
    cases: Vec<Case>,
    trial: Trial,
    book: Arc<Course>,
    progress: Progress,
    sim: Simulator,
    page: Page,
    history: VecDeque<Page>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    base: PathBuf,
    warning: String,
    save_error: String,
    notice: String,
    wide: bool,
    tall: bool,
    compact: bool,
}
impl Studio {
    pub(crate) fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
        #[cfg(not(feature = "walkthrough"))]
        let base = crate::storage::home();
        #[cfg(feature = "walkthrough")]
        let base = walkthrough::isolated();
        #[cfg(feature = "walkthrough")]
        cx.on_next_frame(win, |app: &mut Studio, win, cx| app.walk(win, cx, 0));

        let (progress, warning, writer) = Progress::open(&base);
        let focus = cx.focus_handle();
        focus.focus(win);
        cx.observe_window_activation(win, |app, win, cx| {
            if win.is_window_active() && app.page == Notes {
                app.refresh_rows();
            }
            cx.notify();
        })
        .detach();
        Self {
            practice: Practice::new(Home),
            _writer: writer,
            opening: false,
            rows: Vec::new(),
            note_files: [false; COUNT],
            list_state: ListState::new(0, ListAlignment::Top, px(150.)),
            meter: crate::practical::Meter::new(now() as usize),
            course_choice: (0, 10),
            net: 1,
            net_check: false,
            replay: (3, 1),
            design: [[2, 0, 0], [1, 1, 0]],
            drive: None,
            pin: None,
            base,
            warning,
            save_error: String::new(),
            progress,
            focus,
            cases: diagnosis::cases(),
            trial: Trial::default(),
            book: Arc::new(Course::load()),
            page: Home,
            history: VecDeque::new(),
            scroll: ScrollHandle::new(),
            sim: Simulator::new(0),
            notice: String::new(),
            wide: false,
            tall: false,
            compact: false,
        }
    }
}

mod bench;
mod board;
mod breadboard;
mod bridge;
mod diagnose;
mod diagram;
mod inquiry;
mod layout;
mod learn;
mod lists;
mod practical;
mod preferences;
mod projects;
mod shell;
mod sweep;
mod tools;
mod transfer;
mod widgets;
mod workshop;
use widgets::*;
type Cx<'a> = Context<'a, Studio>;

impl Render for Studio {
    fn render(&mut self, win: &mut Window, cx: &mut Cx) -> impl IntoElement {
        let size = win.viewport_size();
        self.wide = size.width >= px(1100.);
        self.compact = size.width < px(940.) || size.height < px(555.);
        self.tall = size.height >= px(710.);
        if let Some(start) = self.drive {
            if start.elapsed().as_secs_f64() < self.sim.values()[2] {
                win.request_animation_frame();
            } else {
                self.drive = None;
            }
        }
        let due = self.progress.due_count(now());
        let view = match self.page {
            Home => self.dashboard(cx),
            Map => self.map(cx),
            Stage(i) => self.stage(i, cx),
            Lesson(i) => self.lesson(i, cx),
            Labs => self.labs(cx),
            Layout(i) => self.layout_lab(i, cx),
            Lab(_) => self.experiment(cx),
            Projects => self.projects(cx),
            FaultTest(i) => self.diagnose(i, cx),
            Workshop(i) => self.workshop(i, cx),
            Project(i) => self.project(i, cx),
            Review => self.review(due, cx),
            Recall(i) => self.quiz(i, cx),
            Notes => self.notes(cx),
            Library => self.library(cx),
            Settings => self.settings(cx),
        };
        let margin = if self.compact { 18. } else { 30. };
        row()
            .track_focus(&self.focus)
            .on_action(|_: &Close, w, cx| {
                w.remove_window();
                cx.quit();
            })
            .on_key_down(cx.listener(|app, e: &KeyDownEvent, _, cx| {
                let key = e.keystroke.key.as_str();
                if e.keystroke.modifiers.platform {
                    if key == "," {
                        app.dispatch(Go(Settings), cx)
                    } else if let Ok(k @ 1..=7) = key.parse::<usize>() {
                        app.dispatch(Go(NAV[k - 1].0), cx)
                    } else if key == "[" {
                        app.dispatch(Back, cx)
                    }
                } else if matches!(app.page, Review | Notes) && matches!(key, "home" | "end") {
                    app.list_edge(key == "end");
                    cx.notify();
                } else if key == "escape" && app.page != Home {
                    app.dispatch(Back, cx)
                } else if let Lesson(i) = app.page
                    && app.progress.records[i].tab == 3
                {
                    let k = match key {
                        "enter" | "return" => '=',
                        "backspace" => '<',
                        "." | "decimal" => '.',
                        "-" => '-',
                        _ if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() => {
                            key.as_bytes()[0] as char
                        }
                        _ => return,
                    };
                    app.dispatch(KeyIn(k), cx)
                }
            }))
            .size_full()
            .font_family("PingFang SC")
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .child(self.sidebar(due, cx))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px(px(margin))
                    .child(self.header(cx))
                    .when(!self.warning.is_empty(), |s| {
                        s.child(label(self.warning.clone(), 13., WARN))
                    })
                    .when(!self.save_error.is_empty(), |s| {
                        s.child(label(self.save_error.clone(), 13., WARN))
                    })
                    .when(!self.notice.is_empty(), |s| {
                        s.child(label(self.notice.clone(), 13., WARN))
                    })
                    .child(if matches!(self.page, Review | Notes) {
                        view.size_full().min_h_0().flex_1().into_any_element()
                    } else {
                        div()
                            .id("content")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(view.w_full().pb(px(35.)))
                            .into_any_element()
                    }),
            )
    }
}
