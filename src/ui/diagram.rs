use super::*;
pub(super) fn grid(g: u32, hero: bool) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let width = f32::from(b.size.width);
            let height = f32::from(b.size.height);
            let step = if hero { 22 } else { 14 };
            let start = if hero { (width * 0.26) as usize } else { 5 };
            for x in (start..width as usize).step_by(step) {
                let alpha = if hero {
                    ((x - start) as f32 / width * 25.) as u32
                } else {
                    44
                };
                let end = if hero { height } else { 1.5 };
                w.paint_quad(fill(
                    Bounds::new(
                        b.origin + point(px(x as f32), px(0.)),
                        size(px(1.), px(end)),
                    ),
                    rgba(g << 8 | alpha),
                ));
                for y in (6..height as usize).step_by(step) {
                    let s = if hero { step as f32 } else { 1.5 };
                    w.paint_quad(fill(
                        Bounds::new(
                            b.origin + point(px(x as f32), px(y as f32)),
                            size(px(s), px(1.)),
                        ),
                        rgba(g << 8 | alpha),
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}
pub(super) fn line(w: &mut Window, b: &Bounds<Pixels>, c: u32, points: &[(f32, f32)], t: f32) {
    let mut p = PathBuilder::stroke(px(t));
    for (i, &(x, y)) in points.iter().enumerate() {
        let q = b.origin + point(px(x), px(y));
        if i == 0 { p.move_to(q) } else { p.line_to(q) }
    }
    if let Ok(p) = p.build() {
        w.paint_path(p, rgb(c));
    }
}
fn dot(w: &mut Window, b: &Bounds<Pixels>, c: u32, x: f32, y: f32, r: f32) {
    w.paint_quad(
        fill(
            Bounds::new(
                b.origin + point(px(x - r), px(y - r)),
                size(px(2. * r), px(2. * r)),
            ),
            rgb(c),
        )
        .corner_radii(px(r)),
    );
}
pub(super) fn circuit(s: &Simulator, g: u32, h: f32) -> Div {
    let [_, _, sw, _] = s.values();
    let closed = sw == 1.;
    let c = if closed { g } else { DIM };
    let ht = h - 36.;
    let drawing = canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let m = f32::from(b.size.width) * 0.5;
            let y = f32::from(b.size.height) * 0.5;
            let (left, right) = (m - 102., m + 102.);
            let (top, bottom) = (y - ht / 2., y + ht / 2.);
            let mut wire = vec![(left, y - 5.), (left, top), (m - 33., top)];
            for i in 0..6 {
                wire.push((
                    m - 27.5 + 11. * i as f32,
                    top + if i % 2 == 0 { -8. } else { 8. },
                ));
            }
            wire.extend([
                (m + 33., top),
                (right, top),
                (right, bottom),
                (m + 19., bottom),
            ]);
            line(w, &b, c, &wire, 2.0);
            line(w, &b, c, &[(left - 13., y - 5.), (left + 13., y - 5.)], 2.4);
            line(w, &b, c, &[(left - 7., y + 5.), (left + 7., y + 5.)], 2.4);
            line(
                w,
                &b,
                c,
                &[
                    (left, y + 5.),
                    (left, bottom),
                    (m - 19., bottom),
                    (m + 19., bottom - if closed { 0. } else { 17. }),
                ],
                2.,
            );
            for x in [m - 19., m + 19.] {
                dot(w, &b, c, x, bottom, 3.5);
            }
            if closed {
                line(
                    w,
                    &b,
                    g,
                    &[(right - 5., y - 4.), (right, y + 3.), (right + 5., y - 4.)],
                    2.,
                );
            }
        },
    )
    .absolute()
    .inset_0();
    div()
        .relative()
        .w(px(290.))
        .h(px(h))
        .child(drawing)
        .child(
            mono(s.label(0), 12., INK)
                .absolute()
                .left(px(67.))
                .top(px(h / 2. - 9.)),
        )
        .child(
            mono("+", 13., g)
                .absolute()
                .left(px(19.))
                .top(px(h / 2. - 22.)),
        )
        .child(
            mono("−", 13., g)
                .absolute()
                .left(px(19.))
                .top(px(h / 2. + 2.)),
        )
        .child(
            mono("I", 13., g)
                .absolute()
                .right(px(21.))
                .top(px(h / 2. - 10.)),
        )
        .child(
            mono("B", 12., INK)
                .absolute()
                .left(px(114.))
                .top(px(h - 18.)),
        )
        .child(
            mono("A", 12., INK)
                .absolute()
                .left(px(168.))
                .top(px(h - 18.)),
        )
        .child(mono("R", 12., g).absolute().left(px(139.)).top(px(32.)))
}
pub(super) fn plot(s: &Simulator, g: u32, drive: Option<std::time::Instant>) -> Div {
    let name = s.lab().key;
    let [a, b, c, _] = s.values();
    let robot_path = (name == "robot").then(|| s.poses());
    let response = (name == "control").then(|| s.control_response());
    let elapsed = drive.map(|t| t.elapsed().as_secs_f64().min(c)).unwrap_or(c);
    let mut caption = match name {
        "rc" => format!("0 → {:.3} ms     /     0 → 3 V", 5. * a * b),
        "control" => "0 → 4 s     /     0 → 1".into(),
        "pwm" => format!("0 → {:.3} ms     /     0 → 3.3 V", 2000. / a),
        _ => String::new(),
    };
    if name == "robot" {
        let (x, y, _) = pose(a, b, elapsed);
        caption = format!("{elapsed:.2} s    x = {x:.1} cm     y = {y:.1} cm");
    }
    let canvas = canvas(
        |_, _, _| {},
        move |bounds, _, win, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let mut stroke = |c, p: &[(f32, f32)], t| line(win, &bounds, c, p, t);
            if let Some(path) = robot_path {
                let (mut l, mut r, mut d, mut u) = (0f32, 0f32, 0f32, 0f32);
                for (x, y, _) in path.iter() {
                    l = l.min(*x as f32);
                    r = r.max(*x as f32);
                    d = d.min(*y as f32);
                    u = u.max(*y as f32);
                }
                let k = ((width - 64.) / (r - l).max(1.))
                    .min((height - 50.) / (u - d).max(1.))
                    .min(5.);
                let ox = (width - k * (l + r)) / 2.;
                let oy = (height + k * (u + d)) / 2.;
                for j in -80..80 {
                    let x = ox + j as f32 * k * 10.;
                    let y = oy + j as f32 * k * 10.;
                    if x >= 0. && x <= width {
                        stroke(EDGE, &[(x, 0.), (x, height)], 1.);
                    }
                    if y >= 0. && y <= height {
                        stroke(EDGE, &[(0., y), (width, y)], 1.);
                    }
                }
                let pts = path
                    .iter()
                    .map(|(x, y, _)| (ox + *x as f32 * k, oy - *y as f32 * k))
                    .collect::<Vec<_>>();
                let end = ((elapsed / c * 180.) as usize).min(180);
                if end < 180 {
                    stroke(DIM, &pts[end..], 1.2);
                }
                if end > 0 && a + b != 0. {
                    stroke(g, &pts[..=end], 2.5);
                }
                let (x, y) = pts[end];
                let q = path[end].2 as f32;
                let (dx, dy) = (q.cos(), -q.sin());
                stroke(
                    GOLD,
                    &[
                        (x - 6. * dy, y + 6. * dx),
                        (x + 14. * dx, y + 14. * dy),
                        (x + 6. * dy, y - 6. * dx),
                        (x - 6. * dy, y + 6. * dx),
                    ],
                    2.,
                );
                dot(win, &bounds, g, ox, oy, 4.);
            } else {
                let map = |x: f64, y: f64| {
                    (
                        12. + x as f32 * (width - 24.),
                        height - 12. - y as f32 * (height - 24.),
                    )
                };
                for j in 0..=10 {
                    let p = j as f64 / 10.;
                    stroke(EDGE, &[map(p, 0.), map(p, 1.)], 1.);
                    stroke(EDGE, &[map(0., p), map(1., p)], 1.);
                }
                if response.is_some() {
                    stroke(GOLD, &[map(0., 0.6), map(1., 0.6)], 1.5);
                }
                let mut points = Vec::with_capacity(if name == "pwm" { 8 } else { 201 });
                if name == "pwm" {
                    let duty = b / 100.;
                    if duty == 0. || duty == 1. {
                        points.extend([map(0., duty), map(1., duty)]);
                    } else {
                        for start in [0., 0.5] {
                            let fall = start + 0.5 * duty;
                            points.extend([
                                map(start, 1.),
                                map(fall, 1.),
                                map(fall, 0.),
                                map(start + 0.5, 0.),
                            ]);
                        }
                    }
                } else {
                    for i in 0..=200 {
                        let t = i as f64 / 200.;
                        let y = response
                            .as_ref()
                            .map_or_else(|| 1. - (-5. * t).exp(), |v| v[i]);
                        points.push(map(t, y));
                    }
                }
                stroke(g, &points, 2.5);
                if name == "rc" {
                    let (x, y) = map(c / 5., 1. - (-c).exp());
                    dot(win, &bounds, GOLD, x, y, 5.);
                }
            }
        },
    )
    .w_full()
    .h(px(188.));
    col()
        .rounded(px(6.))
        .bg(rgb(BG))
        .p(px(10.))
        .items_center()
        .child(canvas)
        .when(!caption.is_empty(), |v| v.child(mono(caption, 13., GOLD)))
}

pub(super) fn divider(s: &Simulator, g: u32) -> Div {
    let open = s.positions()[2] == 0;
    let plot = canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let mut resistor = |x: f32, top: f32, bot: f32| {
                let mid = (top + bot) * 0.5;
                let mut wire = vec![(x, top), (x, mid - 19.)];
                for j in 0..6 {
                    wire.push((
                        x + if j % 2 == 0 { 7. } else { -7. },
                        mid - 15. + j as f32 * 6.,
                    ));
                }
                wire.extend([(x, mid + 19.), (x, bot)]);
                line(w, &b, g, &wire, 1.8);
            };
            resistor(79., 14., 87.);
            resistor(79., 87., 160.);
            if !open {
                resistor(203., 87., 160.);
            }
            for y in [87., 160.] {
                line(w, &b, g, &[(79., y), (203., y)], 1.8);
                dot(w, &b, g, 79., y, 3.2);
                dot(w, &b, g, 203., y, 3.2);
            }
            if open {
                line(w, &b, DIM, &[(203., 87.), (203., 111.)], 1.8);
                line(w, &b, DIM, &[(203., 135.), (203., 160.)], 1.8);
            }
            dot(w, &b, g, 79., 14., 3.);
            line(w, &b, g, &[(79., 160.), (79., 172.)], 1.8);
            for j in 0..3 {
                let y = 172. + j as f32 * 4.;
                let m = 11. - 4. * j as f32;
                line(w, &b, g, &[(79. - m, y), (79. + m, y)], 1.8);
            }
        },
    )
    .absolute()
    .inset_0();
    let mut frame = div().relative().w(px(280.)).h(px(194.)).child(plot);
    for (label, x, y) in [
        ("+3 V".to_owned(), 27., 5.),
        ("R1".to_owned(), 41., 40.),
        ("R2".to_owned(), 41., 114.),
        (if open { "开路" } else { "RL" }.to_owned(), 221., 114.),
        (s.readings()[0].1.clone(), 110., 60.),
    ] {
        frame = frame.child(mono(label, 13., INK).absolute().left(px(x)).top(px(y)));
    }
    row()
        .bg(rgb(BG))
        .rounded(px(6.))
        .relative()
        .justify_center()
        .child(grid(g, false))
        .child(frame)
}

pub(super) fn scope(s: &Simulator, g: u32) -> Div {
    use crate::models::{SAMPLES, cache, debounce, road};
    let name = s.lab().key;
    let trajectory = (name == "track").then(|| s.trajectory());
    let [a, b, c, _] = s.values();
    let [i, j, _, _] = s.positions();
    let caption = match name {
        "meter" => "A  正端      B  中点      C  负端",
        "led" => "电源  →  限流电阻  →  LED  →  地",
        "mos" => "电源  →  负载  →  漏极 D  →  源极 S",
        "pull" => "黄点为输入 · 下支路是漏电等效电阻，与右侧按键并联",
        "amp" => "横轴输入 0–3.3 V   黄线单位增益   圆点为当前输出",
        "pitch" => "上排  实物      下排  设计",
        "brake" => "时间向右  /  速度向上",
        "track" => "前进距离 cm  /  纵向偏差放大显示",
        "debounce" => "上轨  原始电平      下轨  确认状态",
        "filter" => "横轴两周期  /  ±1 V",
        "encoder" => "黄点起始  /  主色终点",
        "bypass" => "电流随时间变化  /  上升段时间已放大",
        "yield" => "首过  /  返修合格  /  未通过",
        "cache" => "H 命中    M 失效",
        _ => unreachable!(),
    };
    let plot = canvas(
        |_, _, _| {},
        move |bd, _, w, _| {
            let width = f32::from(bd.size.width);
            let height = f32::from(bd.size.height);
            let pt = |x: f64, y: f64| {
                (
                    12. + (width - 24.) * x as f32,
                    10. + (height - 20.) * y as f32,
                )
            };
            let wire = |w: &mut Window, col, coords: &[(f64, f64)]| {
                line(
                    w,
                    &bd,
                    col,
                    &coords.iter().map(|&(x, y)| pt(x, y)).collect::<Vec<_>>(),
                    2.,
                )
            };
            let pad = |w: &mut Window, col, x, y, r| {
                let (x, y) = pt(x, y);
                dot(w, &bd, col, x, y, r)
            };
            let resistor = |w: &mut Window, x: f64, y: f64, len: f64| {
                let mut p = vec![(x, y)];
                for a in 0..6 {
                    p.push((
                        x + len * (a as f64 + 0.5) / 6.,
                        y + if a % 2 == 0 { 0.045 } else { -0.045 },
                    ));
                }
                p.push((x + len, y));
                wire(w, g, &p);
            };
            match name {
                "meter" => {
                    for n in 0..3 {
                        let y = 0.1 + 0.4 * n as f64;
                        pad(w, g, 0.48, y, 4.);
                        if n < 2 {
                            let mut p = vec![(0.48, y), (0.48, y + 0.08)];
                            for z in 0..6 {
                                p.push((
                                    0.48 + if z % 2 == 0 { 0.025 } else { -0.025 },
                                    y + 0.10 + 0.04 * z as f64,
                                ));
                            }
                            p.extend([(0.48, y + 0.32), (0.48, y + 0.4)]);
                            wire(w, g, &p);
                        }
                    }
                    for (idx, x, col) in [(i, 0.10, WARN), (j, 0.90, 0x9cacc4)] {
                        let y = 0.1 + 0.4 * idx as f64;
                        wire(w, col, &[(x, 0.5), (x, y), (0.48, y)]);
                        pad(w, col, x, 0.5, 6.);
                    }
                }
                "led" | "mos" | "pull" => {
                    let hot = match name {
                        "led" => a > b,
                        "mos" | "pull" => c > 0.,
                        _ => false,
                    };
                    let col = if hot { g } else { DIM };
                    wire(w, col, &[(0.08, 0.42), (0.08, 0.2), (0.22, 0.2)]);
                    resistor(w, 0.22, 0.2, 0.25);
                    wire(w, col, &[(0.47, 0.2), (0.84, 0.2), (0.84, 0.38)]);
                    wire(
                        w,
                        col,
                        &[(0.84, 0.62), (0.84, 0.8), (0.08, 0.8), (0.08, 0.56)],
                    );
                    wire(w, INK, &[(0.01, 0.42), (0.15, 0.42)]);
                    wire(w, INK, &[(0.04, 0.56), (0.12, 0.56)]);
                    if name == "led" {
                        wire(
                            w,
                            col,
                            &[(0.77, 0.38), (0.91, 0.38), (0.84, 0.62), (0.77, 0.38)],
                        );
                        wire(w, col, &[(0.77, 0.62), (0.91, 0.62)]);
                        for x in [0.91, 0.95] {
                            wire(
                                w,
                                if hot { GOLD } else { DIM },
                                &[(x, 0.48), (x + 0.05, 0.41), (x + 0.05, 0.45)],
                            );
                        }
                    } else {
                        for y in [0.38, 0.62] {
                            pad(w, g, 0.84, y, 4.);
                        }
                        wire(w, g, &[(0.84, 0.62), (if hot { 0.84 } else { 0.7 }, 0.38)]);
                        if name == "pull" {
                            wire(w, GOLD, &[(0.62, 0.2), (0.62, 0.48), (0.45, 0.48)]);
                            pad(w, GOLD, 0.62, 0.2, 4.);
                            pad(w, GOLD, 0.45, 0.48, 5.);
                            pad(w, GOLD, 0.62, 0.48, 3.);
                            wire(w, GOLD, &[(0.62, 0.48), (0.62, 0.57), (0.46, 0.57)]);
                            resistor(w, 0.26, 0.57, 0.20);
                            wire(w, GOLD, &[(0.26, 0.57), (0.26, 0.8)]);
                            pad(w, GOLD, 0.26, 0.8, 3.);
                        }
                    }
                }
                "pitch" => {
                    for n in 0..a as usize {
                        for (space, y, col) in [(2.54, 0.27, GOLD), (b, 0.72, g)] {
                            let x = n as f64 * space / (2.6 * (a - 1.));
                            let r = ((width - 24.) / a as f32 * 0.32).min(9.);
                            pad(w, col, x, y, r);
                            pad(w, BG, x, y, r * 0.5);
                        }
                    }
                    let x = 2.54 / 2.6;
                    wire(w, DIM, &[(x, 0.35), (x, 0.90)]);
                }
                "debounce" => {
                    for (row, states) in [
                        SAMPLES[i].bytes().map(|x| x == b'1').collect::<Vec<_>>(),
                        debounce(i, b as usize).0,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let mut points = Vec::new();
                        for (t, v) in states.iter().enumerate() {
                            let x = t as f64 / 9.;
                            let y = row as f64 * 0.52 + if *v { 0.05 } else { 0.38 };
                            wire(w, EDGE, &[(x, 0.), (x, 1.)]);
                            points.extend([(x, y), (x + 1. / 9., y)]);
                        }
                        wire(w, if row == 0 { GOLD } else { g }, &points);
                    }
                }
                "track" => {
                    let tr = trajectory.expect("track plot");
                    let map = |x: f64, y: f64| (x / (a * c), 0.5 - y / 9.);
                    let curve = (0..=250)
                        .map(|n| {
                            let x = n as f64 * a * c / 250.;
                            map(x, road(x))
                        })
                        .collect::<Vec<_>>();
                    wire(w, GOLD, &curve);
                    let path: Vec<_> = tr.trace.iter().map(|&(x, y)| map(x, y)).collect();
                    wire(w, g, &path);
                    let (x, y) = *path.last().unwrap();
                    pad(w, if tr.status == "跟踪" { g } else { WARN }, x, y, 5.);
                }
                "filter" | "amp" => {
                    use std::f64::consts::TAU;
                    wire(w, EDGE, &[(0., 0.5), (1., 0.5)]);
                    for signal in [false, true] {
                        let curve = (0..=240)
                            .map(|n| {
                                let t = n as f64 / 240.;
                                if name == "amp" {
                                    let gain = if signal { 1. + b / c } else { 1. };
                                    (t, 1. - (t * gain).min(1.))
                                } else {
                                    let ratio = if signal { TAU * a * b * c / 1000. } else { 0. };
                                    (
                                        t,
                                        0.5 - 0.48 * (2. * TAU * t - ratio.atan()).sin()
                                            / (1. + ratio * ratio).sqrt(),
                                    )
                                }
                            })
                            .collect::<Vec<_>>();
                        wire(w, if signal { g } else { GOLD }, &curve);
                    }
                    if name == "amp" {
                        pad(w, g, a / 3.3, 1. - (a / 3.3 * (1. + b / c)).min(1.), 5.);
                    }
                }
                "brake" => {
                    let t = b / 1000. / (b / 1000. + a / c);
                    wire(w, EDGE, &[(0., 0.), (0., 1.), (1., 1.)]);
                    wire(w, GOLD, &[(0., 0.1), (t, 0.1)]);
                    wire(w, g, &[(t, 0.1), (1., 1.)]);
                    pad(w, GOLD, t, 0.1, 4.);
                }
                "encoder" => {
                    let r = height * 0.38;
                    let p = |n: f64| {
                        let t = n * std::f64::consts::TAU / 600.;
                        (
                            width / 2. + r * t.sin() as f32,
                            height / 2. - r * t.cos() as f32,
                        )
                    };
                    line(
                        w,
                        &bd,
                        DIM,
                        &(0..=120).map(|i| p(i as f64 * 5.)).collect::<Vec<_>>(),
                        2.,
                    );
                    let (x, y) = p(a);
                    dot(w, &bd, GOLD, p(0.).0, p(0.).1, 6.);
                    line(w, &bd, g, &[(width / 2., height / 2.), (x, y)], 2.);
                    dot(w, &bd, g, x, y, 4.);
                }
                "bypass" => {
                    wire(w, EDGE, &[(0., 0.), (0., 1.), (1., 1.)]);
                    let stop = 0.05 + c / 35.;
                    wire(w, GOLD, &[(0., 1.), (stop, 0.15)]);
                    wire(w, g, &[(stop, 0.15), (1., 0.15)]);
                }
                "yield" => {
                    for idx in 0..40 {
                        let pass = 40. - a;
                        let color = if (idx as f64) < pass {
                            g
                        } else if (idx as f64) < pass + (a * b / 100.).floor() {
                            GOLD
                        } else {
                            WARN
                        };
                        pad(
                            w,
                            color,
                            (idx % 10) as f64 / 9.,
                            0.12 + (idx / 10) as f64 * 0.25,
                            6.,
                        );
                    }
                }
                "cache" => {
                    for (n, hit) in cache(a as usize, b as usize, c as usize)
                        .into_iter()
                        .enumerate()
                    {
                        pad(
                            w,
                            if hit { g } else { GOLD },
                            (n as f64 + 0.5) / 8.,
                            0.5,
                            8.,
                        );
                    }
                }
                _ => unreachable!(),
            }
        },
    )
    .w_full()
    .h(px(if name == "cache" { 64. } else { 174. }));
    let mut card = col()
        .bg(rgb(BG))
        .rounded(px(6.))
        .p(px(12.))
        .gap(px(6.))
        .child(plot);
    if name == "cache" {
        card =
            card.child(
                row().px(px(12.)).children(
                    cache(a as usize, b as usize, c as usize)
                        .into_iter()
                        .map(|h| {
                            mono(if h { "H" } else { "M" }, 13., if h { g } else { GOLD })
                                .flex_1()
                                .text_center()
                        }),
                ),
            );
    }
    if name == "meter" {
        card = card.child(
            row()
                .justify_between()
                .child(label("红表笔", 13., WARN))
                .child(label("黑表笔", 13., SUB)),
        );
    }
    card.child(label(caption, 13., SUB))
}

// Annotated connection families, not a placement drawing. Colours encode domains.
pub(super) fn wiring(project: usize, g: u32) -> Div {
    let pairs: &[(S, S, S, u32)] = match project {
        5 => &[
            ("20   GP15", "1 kΩ → LED → 18 GND", "数字输出", g),
            ("36   3V3", "电位器高端", "电源", GOLD),
            ("31   ADC0", "电位器滑端", "模拟输入", 0x76cfff),
            ("33   AGND", "电位器低端", "模拟参考", SUB),
        ],
        6 => &[
            ("36   3V3", "J1.2 / J2.1 / TP1", "板供电", GOLD),
            ("06   GP4", "J1.3   SDA", "双向", g),
            ("07   GP5", "J1.4   SCL", "时钟", g),
            ("20   GP15", "R1 → D1 → GND", "输出", g),
            ("19   GP14", "SW1 → GND", "上拉输入", g),
            ("31   ADC0", "J2.2   滑端", "模拟输入", 0x76cfff),
            ("33   AGND", "J2.3   低端", "模拟参考", SUB),
            ("     GND", "J1.1 / TP2 / D1.K / SW1.2", "公共地", SUB),
        ],
        _ => &[
            ("31 / 32", "左 / 右反射探头", "模拟输入", 0x76cfff),
            ("14 / 15", "左编码器 A / B", "数字输入", g),
            ("16 / 17", "右编码器 A / B", "数字输入", g),
            ("19 / 21", "授权 / 停止触点", "逻辑控制", g),
            ("09 / 10", "AIN1 / AIN2 → 左桥", "台架断开", WARN),
            ("11 / 12", "BIN1 / BIN2 → 右桥", "台架断开", WARN),
            ("13   GND", "驱动板信号参考", "共参考地", SUB),
            ("独立动力源", "保护和物理切断 → VM", "动力", GOLD),
        ],
    };
    let mut plan = pad().child(
        row()
            .gap(px(10.))
            .child(ic("route", 19., g))
            .child(
                bold(
                    if project == 7 {
                        "整车接口规划 · 无动力台架断开驱动"
                    } else {
                        "接线总览"
                    },
                    17.,
                    INK,
                )
                .flex_1()
                .min_w_0(),
            )
            .child(spacer())
            .child(badge("原版 Pico · 物理脚号", g)),
    );
    for &(left, right, kind, col) in pairs {
        let terminal = |name: S| {
            row()
                .bg(rgb(BG))
                .rounded(px(5.))
                .p(px(8.))
                .child(label(name, 14., INK).flex_1().min_w_0())
        };
        let trace = div().h(px(2.)).w_full().bg(rgb(col));
        plan = plan.child(
            row()
                .gap(px(7.))
                .child(terminal(left).w(px(115.)).flex_none())
                .child(
                    super::col()
                        .items_center()
                        .gap(px(3.))
                        .flex_1()
                        .min_w(px(63.))
                        .child(label(kind, 12., col))
                        .child(trace),
                )
                .child(terminal(right).w(relative(0.47))),
        );
    }
    plan.child(label(match project{
        5=>"LED 与电阻串联，电位器单独分压。先断电接线，机外不引入第二路电源。",
        6=>"总线和滑端均为 3.3 V 范围。核对引脚、上拉、未使用脚和封装时以完整网表为准。",
        _=>"橙色动力支路与 Pico 供电分开。此图只标接口分组，台架测量不接动力。电机分别接 A、B 桥输出。"
    },14.,SUB))
}

pub(super) fn chassis(g: u32) -> Div {
    let img = canvas(
        |_, _, _| {},
        move |bd, _, w, _| {
            let rect = |x: f32, y: f32, width: f32, h: f32, c| {
                fill(
                    Bounds::new(bd.origin + point(px(x), px(y)), size(px(width), px(h))),
                    rgb(c),
                )
                .corner_radii(px(5.))
            };
            w.paint_quad(rect(60., 55., 172., 135., 0x223238));
            for x in [40., 228.] {
                w.paint_quad(rect(x, 78., 24., 74., 0x506065));
                for i in 0..7 {
                    let y = 84. + i as f32 * 10.;
                    line(w, &bd, BG, &[(x + 3., y), (x + 21., y)], 2.);
                }
            }
            for x in [112., 180.] {
                line(w, &bd, 0x76cfff, &[(x, 35.), (x, 76.), (146., 76.)], 2.);
                dot(w, &bd, 0x76cfff, x, 35., 8.);
            }
            w.paint_quad(rect(107., 76., 78., 33., 0x126149));
            w.paint_quad(rect(107., 132., 78., 30., 0x794b21));
            line(w, &bd, g, &[(146., 109.), (146., 132.)], 2.);
            for (x, t) in [(107., 64.), (185., 228.)] {
                line(
                    w,
                    &bd,
                    GOLD,
                    &[(x, 147.), (t + (x - t) * 0.5, 147.), (t, 120.)],
                    2.,
                );
            }
            line(w, &bd, INK, &[(140., 16.), (146., 8.), (152., 16.)], 2.);
            dot(w, &bd, SUB, 146., 183., 8.);
        },
    )
    .absolute()
    .inset_0();
    let mut frame = div()
        .relative()
        .w(px(292.))
        .h(px(200.))
        .flex_none()
        .child(img);
    for (txt, x, y) in [
        ("左", 79., 26.),
        ("右", 198., 26.),
        ("Pico", 130., 83.),
        ("驱动", 132., 138.),
        ("L", 17., 106.),
        ("R", 261., 106.),
    ] {
        frame = frame.child(mono(txt, 13., INK).absolute().left(px(x)).top(px(y)));
    }
    col()
        .gap(px(8.))
        .child(
            row()
                .justify_center()
                .rounded(px(7.))
                .bg(rgb(BG))
                .child(frame),
        )
        .child(label(
            "底盘俯视 · 车头朝上。蓝色探头位于轮轴前方，橙色为驱动到车轮的动力路径，灰点为支撑轮。",
            14.,
            SUB,
        ))
}
