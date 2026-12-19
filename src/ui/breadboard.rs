use super::*;

// A cropped solderless board, rows 5, 10 and 15. Each strip joins five holes.
fn group(p: usize) -> usize {
    p / 5
}
fn fixed(p: usize) -> Option<S> {
    match p {
        0 | 10 => Some("R1"),
        4 => Some("+"),
        24 => Some("−"),
        _ => None,
    }
}
fn hole(p: usize) -> String {
    format!("{}{}", (b'a' + (p % 10) as u8) as char, 5 * (p / 10 + 1))
}
fn explain(a: usize, b: usize) -> (bool, S) {
    let (l, r) = (group(a.min(b)), group(a.max(b)));
    match (l, r) {
        (2, 4) => (
            true,
            "两电阻只共享第 10 排左侧的节点。电流为 1.5 mA，c10 相对 e15 为 1.5 V。换到同组另两个孔再试。",
        ),
        _ if l == r => (
            false,
            "两脚插进了同一片金属夹。R2 两端电压恒为零，它没有参与分压。",
        ),
        _ if l % 2 == 1 || r % 2 == 1 => (
            false,
            "中缝把左右两组孔隔开了。右侧没有接回电源的路径，请沿金属夹重新追线。",
        ),
        (0, 2) => (
            false,
            "两只电阻并联在第 5 和第 10 排之间。第 10 排没有接到负端的通路，理想稳态电流为零。",
        ),
        _ => (
            false,
            "R2 单独跨在电源两端，电流为 3 mA。R1 另一端悬空，无法分压。",
        ),
    }
}
impl Studio {
    pub(super) fn breadboard(&self, cx: &Cx) -> Div {
        let g = self.green();
        let mut board = col().gap(px(7.));
        let title = |s: String| mono(s, 13., SUB).w(px(26.)).text_center();
        let mut labels = row().gap(px(3.)).child(title("".into()));
        for j in 0..10 {
            if j == 5 {
                labels = labels.child(div().w(px(16.)));
            }
            labels = labels.child(title(((b'a' + j) as char).to_string()));
        }
        board = board.child(labels);
        for r in 0..3 {
            let mut strip = row().gap(px(3.)).child(title(format!("{}", 5 * (r + 1))));
            for half in 0..2 {
                if half == 1 {
                    strip = strip.child(div().w(px(16.)).h(px(24.)).rounded(px(4.)).bg(rgb(EDGE)));
                }
                let mut clip = row().gap(px(3.)).rounded(px(5.)).bg(rgb(0x37464d));
                for c in 0..5 {
                    let p = r * 10 + half * 5 + c;
                    let picked = self.practice.sockets.contains(&Some(p));
                    let point = row().justify_center().size(px(26.)).rounded(px(5.));
                    clip = if let Some(name) = fixed(p) {
                        clip.child(point.bg(rgb(0x574028)).child(mono(name, 13., GOLD)))
                    } else {
                        let pin = point
                            .bg(rgb(if picked { self.dim() } else { 0x2a393e }))
                            .child(mono(
                                if picked { "R2" } else { "●" },
                                13.,
                                if picked { g } else { BG },
                            ));
                        clip.child(
                            tap(("strip", p), pin, Socket(Some(p)), cx).hover(|v| v.bg(rgb(DIM))),
                        )
                    }
                }
                strip = strip.child(clip);
            }
            board = board.child(strip);
        }
        let (done, msg) = match self.practice.sockets {
            [Some(a), Some(b)] => {
                let (done, why) = explain(a, b);
                (done, format!("{} ↔ {}   {}", hole(a), hole(b), why))
            }
            [Some(a), None] => (
                false,
                format!("第一脚在 {}。点另一个空孔插入第二脚。", hole(a)),
            ),
            _ => (
                false,
                "依次点两个空孔，插入 R2 的两脚。第三次点击会开始新尝试。".into(),
            ),
        };
        col().gap(px(10.)).child(row().gap(px(10.)).child(bold("面包板 · 把图接成实物",16.,INK)).child(spacer()).child(btn("unplug","拔出 R2","",Socket(None),cx)))
     .child(self.para("只显示第 5、10、15 排。每排左侧五孔相通，右侧五孔相通，中缝隔开。3 V 理想电源正负端在 e5 和 e15，R1 跨 a5 与 a10。两只电阻各 1 kΩ。让 c10 相对 e15 为 1.5 V。"))
     .child(row().justify_center().bg(rgb(BG)).rounded(px(8.)).p(px(10.)).child(board))
     .child(label(msg,15.,if done{g}else{SUB}).line_height(px(23.)))
    }
}
#[::core::prelude::v1::test]
fn only_the_midpoint_and_return_work() {
    let mut n = 0;
    for a in 0..30 {
        for b in 0..a {
            if fixed(a).is_some() || fixed(b).is_some() {
                continue;
            }
            let ok = explain(a, b).0;
            assert_eq!(explain(b, a).0, ok);
            assert_eq!(ok, (11..15).contains(&b) && (20..24).contains(&a));
            n += usize::from(ok);
        }
    }
    assert_eq!(n, 16);
    assert_eq!(hole(12), "c10");
}

/// A passive, unpowered board with no components installed.
fn continuity(a: usize, b: usize) -> bool {
    group(a) == group(b)
}

impl Studio {
    pub(super) fn empty_board(&self, cx: &Cx) -> Div {
        let g = self.green();
        let [a, b] = self.practice.sockets;
        let mut grid = col().gap(px(5.));
        for r in 0..3 {
            let mut strip = row().gap(px(4.));
            for j in 0..10 {
                if j == 5 {
                    strip = strip.child(div().w(px(14.)).h(px(35.)).bg(rgb(EDGE)));
                }
                let p = r * 10 + j;
                let (fill, color) = if Some(p) == a {
                    (SUB, BG)
                } else if Some(p) == b {
                    (WARN, BG)
                } else if let (Some(first), Some(_)) = (a, b)
                    && continuity(p, first)
                {
                    (self.dim(), g)
                } else {
                    (HI, INK)
                };
                strip = strip.child(
                    tap(
                        ("probe-hole", p),
                        row()
                            .justify_center()
                            .size(px(35.))
                            .rounded(px(6.))
                            .bg(rgb(fill))
                            .child(mono(hole(p), 13., color)),
                        Socket(Some(p)),
                        cx,
                    )
                    .hover(|v| v.opacity(0.7)),
                );
            }
            grid = grid.child(strip);
        }
        let (msg, color) = match (a, b) {
            (Some(x), Some(y)) if continuity(x, y) => (
                format!("{} ↔ {}　导通。两孔压在同一片金属夹上。", hole(x), hole(y)),
                g,
            ),
            (Some(x), Some(y)) => (
                format!(
                    "{} ↔ {}　断开。{}",
                    hole(x),
                    hole(y),
                    if x / 10 == y / 10 {
                        "中缝隔开两组夹片。"
                    } else {
                        "跨到另一排就换了夹片。"
                    }
                ),
                GOLD,
            ),
            (Some(x), _) => (
                format!("灰笔在 {}。预测会不会响，再选红笔的位置。", hole(x)),
                SUB,
            ),
            _ => (
                "先点 e5 放灰笔，再点 d5 放红笔。第三次点击开始下一组。".into(),
                SUB,
            ),
        };
        pad().child(row().gap(px(8.)).child(badge("空板",g)).child(bold("两点通断 · 无电源",17.,INK)).child(spacer()).child(btn("remove-probes","移开表笔","review",Socket(None),cx)))
         .child(self.para("先测 e5 ↔ d5，再测 e5 ↔ f5、e5 ↔ e10。画出同一排的两个孔组。这里只显示第 5、10、15 排，实物先彻底断电并移除元件。"))
         .child(row().justify_center().bg(rgb(BG)).py(px(12.)).rounded(px(6.)).child(grid))
         .child(bold(msg,15.,color))
         .child(label("测完后主题色标出灰笔所在的夹片。下方参数实验单独说明表笔自身的电阻，不能靠蜂鸣判断载流能力。",14.,SUB))
    }
}

#[::core::prelude::v1::test]
fn probe_both_sides_of_trench() {
    for a in 0..30 {
        for b in 0..30 {
            assert_eq!(
                continuity(a, b),
                a / 10 == b / 10 && (a % 10 < 5) == (b % 10 < 5)
            );
        }
    }
}
