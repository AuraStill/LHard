//! LHard process entry points. Headless exports never initialize a GPUI window.
mod art;
mod bridge;
mod catalog;
mod course;
mod dataset;
mod design;
mod diagnosis;
mod handbook;
mod inquiry;
mod labs;
mod layout;
mod models;
mod practical;
mod progress;
mod projects;
mod storage;
mod ui;

use course::{Course, STAGES};
use gpui::{prelude::*, *};
use ui::Studio;

actions!(lhard, [Quit, Close]);
fn main() {
    if let [_, cmd, folder] = std::env::args_os().collect::<Vec<_>>().as_slice()
        && cmd == "--export-kits"
    {
        let course = Course::load();
        for i in 0..STAGES.len() {
            if let Err(e) = course.kit(i, std::path::Path::new(folder)) {
                eprintln!("工程包 P{:02} 导出失败 · {e}", i + 1);
                std::process::exit(1);
            }
        }
        return;
    }
    Application::new().with_assets(art::Art).run(|cx| {
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-w", Close, None),
        ]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.set_menus(vec![Menu {
            name: "LHard".into(),
            items: vec![
                MenuItem::action("关闭窗口", Close),
                MenuItem::separator(),
                MenuItem::action("退出 LHard", Quit),
            ],
        }]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let display = cx.primary_display().unwrap().bounds();
        let size0 = size(
            (display.size.width - px(58.)).clamp(px(740.), px(1320.)),
            (display.size.height - px(86.)).clamp(px(510.), px(884.)),
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size0, cx))),
                window_min_size: Some(size(px(730.), px(490.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("LHard".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(19.), px(17.))),
                }),
                ..Default::default()
            },
            |win, cx| cx.new(|cx| Studio::new(win, cx)),
        )
        .expect("无法打开 LHard 窗口");
        cx.activate(true);
    });
}

#[cfg(test)]
#[path = "../kits/alu.rs"]
mod alu_example;
#[cfg(test)]
#[path = "../kits/replay.rs"]
mod replay_example;
#[cfg(test)]
#[path = "../kits/robot.rs"]
mod robot_example;
#[cfg(test)]
mod tests;
