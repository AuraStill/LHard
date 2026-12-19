// Two introductory through-hole boards. All dimensions in mm, top view.
// The connectivity exercise uses straight top-layer segments between pad centres.
use crate::course::S;
use std::fmt::Write;
pub struct Part {
    pub reference: S,
    pub kind: S,
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub labels: [S; 2],
    pub nets: [usize; 2],
}
pub const BOARDS: [[Part; 4]; 2] = [
    [
        Part {
            reference: "J1",
            kind: "3V3_IN",
            x: 4.,
            y: 7.,
            dx: 0.,
            dy: 2.54,
            labels: ["3V3", "GND"],
            nets: [1, 3],
        },
        Part {
            reference: "R1",
            kind: "1k",
            x: 12.,
            y: 7.,
            dx: 10.16,
            dy: 0.,
            labels: ["R1.1", "R1.2"],
            nets: [1, 2],
        },
        Part {
            reference: "D1",
            kind: "RED",
            x: 30.,
            y: 9.54,
            dx: 0.,
            dy: -2.54,
            labels: ["K", "A"],
            nets: [3, 2],
        },
        Part {
            reference: "J2",
            kind: "TEST",
            x: 22.16,
            y: 11.,
            dx: 0.,
            dy: 2.54,
            labels: ["TP+", "TP−"],
            nets: [2, 3],
        },
    ],
    [
        Part {
            reference: "J1",
            kind: "IN",
            x: 4.,
            y: 7.,
            dx: 0.,
            dy: 2.54,
            labels: ["IN", "GND"],
            nets: [1, 3],
        },
        Part {
            reference: "R1",
            kind: "1k",
            x: 10.,
            y: 7.,
            dx: 10.16,
            dy: 0.,
            labels: ["R1.1", "R1.2"],
            nets: [1, 2],
        },
        Part {
            reference: "C1",
            kind: "100n",
            x: 24.,
            y: 7.,
            dx: 0.,
            dy: 2.54,
            labels: ["C1.1", "C1.2"],
            nets: [2, 3],
        },
        Part {
            reference: "J2",
            kind: "OUT",
            x: 30.,
            y: 7.,
            dx: 0.,
            dy: 2.54,
            labels: ["OUT", "GND"],
            nets: [2, 3],
        },
    ],
];
pub const NAMES: [S; 2] = ["指示灯与测点", "RC 滤波小板"];
pub type Edge = (usize, usize);
pub type Point = (f64, f64);
pub fn xy(board: usize, i: usize) -> Point {
    let p = &BOARDS[board][i / 2];
    let f = (i % 2) as f64;
    (p.x + p.dx * f, p.y + p.dy * f)
}
pub fn net(board: usize, i: usize) -> usize {
    BOARDS[board][i / 2].nets[i % 2]
}
pub fn tag(board: usize, i: usize) -> S {
    BOARDS[board][i / 2].labels[i % 2]
}
fn dist(p: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * x + (p.1 - a.1) * y) / (x * x + y * y)).clamp(0., 1.);
    (p.0 - a.0 - t * x).hypot(p.1 - a.1 - t * y)
}
fn cross(a: Point, b: Point, p: Point) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}
/// Two taps toggle one undirected edge. Selecting a pin alone never dirties the profile.
pub fn connect(selected: &mut Option<usize>, pin: usize, wires: &mut Vec<Edge>) -> bool {
    if pin >= 8 {
        return false;
    }
    let Some(first) = selected.take() else {
        *selected = Some(pin);
        return false;
    };
    if first == pin || first >= 8 {
        return false;
    }
    let edge = (first.min(pin), first.max(pin));
    if let Some(j) = wires.iter().position(|p| *p == edge) {
        wires.remove(j);
    } else {
        wires.push(edge);
    }
    true
}

pub fn inspect(board: usize, wires: &[Edge]) -> Result<(), String> {
    if board >= BOARDS.len() {
        return Err("无效练习板".into());
    }
    let mut group: [usize; 8] = std::array::from_fn(|i| i);
    for (k, &(a, b)) in wires.iter().enumerate() {
        if a >= 8 || b >= 8 || a == b {
            return Err("无效端点".into());
        }
        let n = net(board, a);
        if n != net(board, b) {
            let hint = if [n, net(board, b)].contains(&1) && [n, net(board, b)].contains(&3) {
                "输入和地短接"
            } else if board == 0 && [a, b].contains(&4) {
                "K 是阴极，应回地"
            } else if [a, b].contains(&2) && [a, b].contains(&3) {
                "电阻被短接"
            } else {
                "不同网络被并在一起"
            };
            return Err(format!(
                "第 {} 根线 · {hint}。检查 {} 与 {} 的网络。",
                k + 1,
                tag(board, a),
                tag(board, b)
            ));
        }
        let (p, q) = (xy(board, a), xy(board, b));
        for i in 0..8 {
            if i != a && i != b && dist(xy(board, i), p, q) < 1.4 {
                return Err(format!(
                    "第 {} 根线掠过 {}。同网请分段连接，异网需要改道。",
                    k + 1,
                    tag(board, i)
                ));
            }
        }
        for &(a0, b0) in &wires[..k] {
            if net(board, a0) == n {
                continue;
            }
            let (r, s) = (xy(board, a0), xy(board, b0));
            if cross(p, q, r) * cross(p, q, s) < 0. && cross(r, s, p) * cross(r, s, q) < 0. {
                return Err("异网走线在同层相交。改变连接顺序，让每条路径有独立空间。".into());
            }
        }
        let (from, to) = (group[b], group[a]);
        for i in &mut group {
            if *i == from {
                *i = to;
            }
        }
    }
    for i in 0..8 {
        for j in i + 1..8 {
            if net(board, i) == net(board, j) && group[i] != group[j] {
                return Err(format!(
                    "{} 仍有同网端点未通。沿原理图追踪这条网络。",
                    tag(board, i)
                ));
            }
        }
    }
    Ok(())
}
pub fn pcb(board: usize, wires: &[Edge]) -> Result<String, String> {
    inspect(board, wires)?;
    let nets = if board == 0 {
        ["", "3V3", "LED_A", "GND"]
    } else {
        ["", "IN", "OUT", "GND"]
    };
    let mut out = String::from(
        r#"(kicad_pcb (version 20221018) (generator lhard)
 (general (thickness 1.6)) (paper "A4")
 (layers (0 "F.Cu" signal) (31 "B.Cu" signal) (36 "B.SilkS" user "b.silkscreen") (37 "F.SilkS" user "f.silkscreen") (38 "B.Mask" user) (39 "F.Mask" user) (44 "Edge.Cuts" user))
 (setup (pad_to_mask_clearance 0))
 (gr_rect (start 100 80) (end 134 97) (stroke (width 0.05) (type default)) (fill none) (layer "Edge.Cuts"))
 (gr_text "LHARD   STUDY ONLY" (at 117 82) (layer "F.SilkS") (effects (font (size 1 1) (thickness 0.15))))
"#,
    );
    for (i, n) in nets.iter().enumerate() {
        writeln!(out, " (net {i} \"{n}\")").unwrap();
    }
    for p in &BOARDS[board] {
        let y = if p.dy < 0. { -4.8 } else { -2. };
        writeln!(out,r#" (footprint "LHard:{}" (layer "F.Cu") (at {} {})
 (fp_text reference "{}" (at 0 {y}) (layer "F.SilkS") (effects (font (size 1 1) (thickness 0.15))))
 (fp_text value "{}" (at 0 0) (layer "F.SilkS") hide (effects (font (size 1 1) (thickness 0.15))))"#,p.kind,p.x+100.,p.y+80.,p.reference,p.kind).unwrap();
        for (z, &n) in p.nets.iter().enumerate() {
            let shape = if z == 0 { "rect" } else { "circle" };
            writeln!(out,r#" (pad "{}" thru_hole {shape} (at {} {}) (size 1.8 1.8) (drill 1) (layers "*.Cu" "*.Mask") (net {n} "{}"))"#,z+1,p.dx*z as f64,p.dy*z as f64,nets[n]).unwrap();
        }
        out.push_str(" )\n");
    }
    for &(a, b) in wires {
        let (x, y) = xy(board, a);
        let (x1, y1) = xy(board, b);
        writeln!(
            out,
            r#" (segment (start {} {}) (end {} {}) (width 0.3) (layer "F.Cu") (net {}))"#,
            100. + x,
            80. + y,
            100. + x1,
            80. + y1,
            net(board, a)
        )
        .unwrap();
    }
    out.push_str(")\n");
    Ok(out)
}
#[test]
fn designs_require_continuity() {
    let solutions = [
        [(0, 2), (3, 5), (3, 6), (1, 7), (4, 7)],
        [(0, 2), (3, 4), (4, 6), (1, 5), (5, 7)],
    ];
    for (i, edges) in solutions.into_iter().enumerate() {
        let data = pcb(i, &edges).unwrap();
        assert_eq!(data.matches("(pad ").count(), 8);
        assert_eq!(data.matches("(segment ").count(), 5);
        assert_eq!(data.matches('(').count(), data.matches(')').count());
        for n in 0..5 {
            let mut short = edges.to_vec();
            short.remove(n);
            assert!(inspect(i, &short).is_err());
        }
        assert!(inspect(i, &[(0, 1)]).is_err());
    }
    assert!(inspect(0, &[(1, 4), (3, 6)]).unwrap_err().contains("相交"));
}

#[test]
fn edges_are_undirected_and_selection_is_not_an_edit() {
    let (mut selected, mut edges) = (None, Vec::new());
    for (a, b, changed) in [(2, 2, false), (2, 0, true), (0, 2, true)] {
        assert!(!connect(&mut selected, a, &mut edges));
        assert_eq!(connect(&mut selected, b, &mut edges), changed);
        assert!(selected.is_none());
    }
    assert!(edges.is_empty());
    assert!(pcb(BOARDS.len(), &edges).is_err());
}
