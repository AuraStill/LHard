use super::*;
use crate::layout::{NAMES, inspect, tag, xy};
impl Studio {
    pub(super) fn layout_lab(&self, i: usize, cx: &Cx) -> Div {
        let g = self.green();
        let scale = if self.compact {
            12.
        } else if self.wide {
            20.
        } else {
            16.
        };
        let coords = move |pin| {
            let (x, y) = xy(i, pin);
            (x as f32 * scale, y as f32 * scale)
        };
        let wires = &self.progress.routes[i];
        let links = wires.clone();
        let marks = canvas(
            |_, _, _| {},
            move |b, _, w, _| {
                for part in 0..4 {
                    diagram::line(
                        w,
                        &b,
                        0x426459,
                        &[coords(2 * part), coords(2 * part + 1)],
                        1.3,
                    );
                }
                for &(a, z) in &links {
                    diagram::line(w, &b, 0xffb85d, &[coords(a), coords(z)], 4.);
                }
            },
        )
        .absolute()
        .inset_0();
        let mut pcb = div()
            .relative()
            .flex_none()
            .w(px(34. * scale))
            .h(px(17. * scale))
            .rounded(px(9.))
            .bg(rgb(0x092d26))
            .border_1()
            .border_color(rgb(0x2e7663))
            .child(diagram::grid(0x86f5c6, false))
            .child(marks)
            .child(
                mono("LHARD   /   F.Cu   ·   34 × 17 mm", 12., 0x9cdac3)
                    .absolute()
                    .left(px(14.))
                    .top(px(10.)),
            );
        for p in 0..8 {
            let (x, y) = coords(p);
            let picked = self.pin == Some(p);
            let size = if picked { 24. } else { 20. };
            let hole = row()
                .justify_center()
                .absolute()
                .left(px(x - size / 2.))
                .top(px(y - size / 2.))
                .size(px(size))
                .bg(rgb(if picked { g } else { GOLD }))
                .rounded(px(if p % 2 == 0 { 3. } else { 14. }))
                .child(div().size(px(9.)).rounded(px(5.)).bg(rgb(BG)));
            let text_y = if i == 0 && p >= 6 {
                y - 10.
            } else if y / scale < 8. {
                y - 35.
            } else {
                y + 13.
            };
            let text_x = if i == 0 && p >= 6 { x - 61. } else { x - 26. };
            pcb = pcb
                .child(tap(("hole", p), hole, Join(p), cx).hover(|s| s.bg(rgb(INK))))
                .child(tap(
                    ("tag", p),
                    mono(tag(i, p), 12., if picked { g } else { INK })
                        .absolute()
                        .left(px(text_x))
                        .top(px(text_y))
                        .w(px(52.))
                        .when(i == 0 && p >= 6, |v| v.bg(rgb(0x092d26)).rounded(px(4.)))
                        .text_center(),
                    Join(p),
                    cx,
                ));
        }
        let limits = if i == 0 {
            "J1.1 → R1.1     R1.2 → D1 阳极 A 和 TP+     阴极 K、TP− → GND。实物 D1 的 1 脚按 K 定义，J2.1 是 TP+。"
        } else {
            "J1.1 输入经 1 kΩ 到 J2.1 输出，100 nF 无极性电容 C1 从输出接地。C1.1 为信号端。J1.2、J2.2 共地。"
        };
        let mut v=col().gap(px(12.)).child(row().gap(px(10.)).children(NAMES.iter().enumerate().map(|(n,title)|btn(("variant",n),*title,if n==i{"check"}else{""},Go(Layout(n)),cx))))
            .child(self.para(limits))
            .child(row().justify_center().child(pcb))
            .child(label("元件面俯视 · 方焊盘为 1 脚。依次点两个焊盘画线，重复连接可拆线。细灰线标识同一器件，橙线是铜迹。",14.,SUB))
            .child(row().gap(px(9.)).child(badge(self.pin.map(|p|format!("已选 {}",tag(i,p))).unwrap_or_else(||format!("{} 根线",wires.len())),g))
                .child(btn("undo","撤销","back",Unwire(false),cx)).child(btn("clear","清空","review",Unwire(true),cx))
                .child(spacer()).child(btn("help","布线提示","book",Hint(1),cx)));
        if self.practice.hint > 0 {
            v=v.child(self.para(if i==0{"从 3V3 走到 R1.1，R1.2 分两路到 A、TP+。先把 GND 引到 TP− 再折回 K，以免横穿 TP+ 支路。"}else{"先接 IN 和 R1.1。R1.2 经 C1.1 到 OUT。下排从左到右分成两段连通地，不能越过中间的焊盘。"}));
        }
        match inspect(i,wires){
            Ok(())=>v=v.child(pad().child(bold("连通检查通过",17.,g)).child(self.para("可导出当前走线的 KiCad 练习板。仅检查指定网络、端点与部分交叉，未检查实际器件、完整间距和工艺。禁止直接投产。"))
                .child(row().gap(px(10.)).child(self.primary("cad","导出练习板","save",ExportBoard,cx)).child(btn("folder","工程包","folder",Kit(6),cx)))),
            Err(reason)=>v=v.child(label(reason,15.,GOLD))
        }
        v.child(row().child(btn("make", "去做扩展板", "cube", Go(Project(6)), cx)))
    }
}
