use crate::{course::*, labs::*, progress::*};
use std::{collections::HashSet, fs, path::PathBuf};
struct Temp(PathBuf);
impl Temp {
    fn new(tag: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("lhard-{}-{}-{tag}", std::process::id(), now()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn lab(key: &str) -> Simulator {
    Simulator::new(LABS.iter().position(|l| l.key == key).unwrap())
}
#[test]
fn lessons_have_unique_questions_and_labs() {
    let book = Course::load();
    let mut questions = HashSet::new();
    let mut titles = HashSet::new();
    for (i, l) in book.lessons.iter().enumerate() {
        assert!(titles.insert(l.title));
        assert!(book.note(i).contains(l.teach));
        for q in &l.quiz {
            assert!(questions.insert(q.prompt));
            assert_eq!(q.options.into_iter().collect::<HashSet<_>>().len(), 3);
            assert!(!q.reason.is_empty());
        }
    }
    assert_eq!(questions.len(), COUNT * 2);
    for i in 0..LABS.len() {
        assert!(book.lessons.iter().any(|l| l.lab == Some(i)));
    }
}
#[test]
fn every_lab_has_a_solution_and_finite_readings() {
    for (i, def) in LABS.iter().enumerate() {
        let mut s = Simulator::new(i);
        assert!(!s.challenge().1, "{} starts solved", def.key);
        let mut solved = false;
        let count: usize = def.knobs.iter().map(|k| k.values.len()).product();
        for n in 0..count {
            let mut m = n;
            for (j, k) in def.knobs.iter().enumerate() {
                s.set(j, m % k.values.len());
                m /= k.values.len();
                assert!(!s.label(j).is_empty());
            }
            for t in 0..if def.key == "cpu" { 10 } else { 1 } {
                if def.key == "cpu" {
                    s.set(1, t);
                }
                solved |= s.challenge().1;
                for (_, result) in s.readings() {
                    assert!(
                        !result.is_empty() && !result.contains("NaN") && !result.contains("inf"),
                        "{}",
                        def.key
                    );
                }
            }
        }
        assert!(solved, "{} has no solution", def.key);
    }
}
#[test]
fn circuit_reference_values() {
    let mut s = lab("ohm");
    assert_eq!(s.readings()[0].1, "3.00 mA");
    s.change(1, true);
    assert_eq!(s.readings()[0].1, "1.50 mA");
    assert_eq!(s.readings()[1].1, "4.50 mW");
    s.change(2, true);
    assert_eq!(s.readings()[0].1, "0.00 mA");
    assert_eq!(s.readings()[2].1, "3.00 V");
    let mut d = lab("divider");
    assert_eq!(d.readings()[0].1, "1.500 V");
    d.change(2, true);
    assert_eq!(d.readings()[0].1, "1.000 V");
    assert_eq!(lab("rc").readings()[0].1, "1.896 V");
    let mut adc = lab("adc");
    adc.set(0, 10);
    assert_eq!(adc.readings()[0].1, "1023");
    let mut l = lab("line");
    l.set(0, 5);
    assert_eq!(l.readings()[1].1, "2.000 V");
}
#[test]
fn full_adder_flags() {
    let mut s = lab("adder");
    for a in 0..16 {
        for b in 0..16 {
            s.set(0, a);
            s.set(1, b);
            let r = s.readings();
            let signed = |x: usize| if x > 7 { x as i32 - 16 } else { x as i32 };
            assert_eq!(
                r[2].1,
                if (-8..8).contains(&(signed(a) + signed(b))) {
                    "0"
                } else {
                    "1"
                }
            );
            assert_eq!(r[1].1, if a + b >= 16 { "1" } else { "0" });
        }
    }
}
#[test]
fn cpu_matches_reference_trace() {
    for (n, (pc, a)) in [
        (0, 0),
        (1, 3),
        (2, 2),
        (1, 2),
        (2, 1),
        (1, 1),
        (2, 0),
        (3, 0),
        (4, 0),
        (4, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let s = Cpu::run(0, n);
        assert_eq!((s.pc, s.a, s.halt), (pc, a, n == 9));
    }
    assert_eq!(
        Cpu::run(1, 5),
        Cpu {
            pc: 4,
            a: 0,
            output: 4,
            halt: true
        }
    );
}
#[test]
fn robot_paths_are_symmetric() {
    assert_eq!(pose(6., 6., 3.), (18., 0., 0.));
    assert_eq!(pose(-6., 6., 3.), (0., 0., 3.));
    let (x, y, w) = pose(6., 12., 2.);
    assert_eq!(w, 1.);
    assert_eq!(pose(12., 6., 2.), (x, -y, -w));
    assert!((x.hypot(y - 18.) - 18.).abs() < 1e-9);
    let integral = response(1., 2., 0.);
    assert!((integral[200] - 0.6).abs() < 0.02);
}
#[test]
fn course_completion_and_review_schedule() {
    let tmp = Temp::new("progress");
    let (mut p, warning) = Progress::load(&tmp.0);
    assert!(warning.is_empty());
    let t = 1000;
    assert!(p.due_count(t) == 0);
    p.records[0].cards[0].answer(false, t);
    assert_eq!(p.next_due(t, 1), Some(0));
    for c in &mut p.records[0].cards {
        c.answer(true, t);
    }
    assert!(p.due_count(t) == 0);
    assert_eq!(p.done(), 0);
    p.records[0].checked = [true; 3];
    assert!(p.records[0].classroom() && p.done() == 0);
    p.records[0].computed = true;
    assert_eq!(p.done(), 0);
    p.records[0].diagnosed = true;
    p.theme = 2;
    p.solved[2] = 5;
    p.challenges[3] = true;
    p.checks[4][0] = true;
    p.records[0].cards[0].answer(true, t + 200);
    assert_eq!(p.records[0].cards[0].level, 1);
    p.save(&tmp.0).unwrap();
    let (mut state, warning) = Progress::load(&tmp.0);
    assert!(warning.is_empty());
    assert_eq!(state.done(), 1);
    assert_eq!(state.next(), 1);
    assert!(state.challenges[3] && state.checks[4][0]);
    assert_eq!(state.theme, 2);
    assert_eq!(state.solved[2], 5);
    let due = t + 86400;
    assert_eq!(state.review_ids(), vec![0, 1]);
    state.records[0].cards[0].answer(true, due);
    assert_eq!(state.records[0].cards[0].due, due + 3 * 86400);
    state.records[0].cards[0].answer(false, due + 1);
    assert_eq!(state.records[0].cards[0].level, 0);
    assert_eq!(state.review_ids(), vec![1, 0]);
}
#[test]
fn malformed_progress_is_preserved() {
    let tmp = Temp::new("backup");
    let f = tmp.0.join("progress.json");
    fs::write(&f, b"broken").unwrap();
    let (p, w) = Progress::load(&tmp.0);
    assert!(!w.is_empty());
    assert_eq!(p.records.len(), COUNT);
    let backup = fs::read_dir(&tmp.0)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(backup).unwrap(), b"broken");
    fs::write(&f, r#"{"current":999,"theme":900,"records":[{"tab":99}]}"#).unwrap();
    let (p, _) = Progress::load(&tmp.0);
    assert!(p.next() < COUNT && p.theme < 4 && p.records[0].tab < 5);
}
#[test]
fn kits_preserve_student_work_and_csv_is_append_only() {
    let tmp = Temp::new("kits");
    let b = Course::load();
    for i in 0..9 {
        let folder = b.kit(i, &tmp.0).unwrap();
        let notes = folder.join("任务与验收.md");
        assert!(
            fs::read_to_string(&notes)
                .unwrap()
                .contains(b.projects[i].name)
        );
        fs::write(&notes, "student notes").unwrap();
        b.kit(i, &tmp.0).unwrap();
        assert_eq!(fs::read_to_string(&notes).unwrap(), "student notes");
    }
    for id in 0..LABS.len() {
        Simulator::new(id).log(&tmp.0).unwrap();
    }
    let data = fs::read_to_string(tmp.0.join("仿真读数.csv")).unwrap();
    assert_eq!(data.lines().count(), LABS.len() + 1);
    assert!(data.lines().all(|r| r.split(',').count() == 5));
}

#[test]
fn guided_tasks_match_lessons_and_mark_only_independent_answers() {
    use crate::bridge::{BRIDGES, Entry};
    let items = &BRIDGES;
    let mut unique = HashSet::new();
    for (i, b) in items.iter().enumerate() {
        assert!(unique.insert(b.problem));
        assert!(
            b.steps
                .iter()
                .all(|(name, text)| !name.is_empty() && text.chars().count() >= 15),
            "{i}"
        );
        let mut entry = Entry::default();
        for c in b.expected.to_string().chars() {
            entry.edit(c, b.expected);
        }
        assert!(entry.edit('=', b.expected), "{} {}", code(i), entry.input);
        entry.edit('C', b.expected);
        entry.edit('?', b.expected);
        for c in b.expected.to_string().chars() {
            entry.edit(c, b.expected);
        }
        assert!(!entry.edit('=', b.expected));
    }
}
#[test]
fn old_progress_keeps_records_and_new_work_survives_restart() {
    let tmp = Temp::new("migration");
    fs::write(tmp.0.join("progress.json"),r#"{"current":1,"records":[{"cards":[{"passed":true},{"passed":true}],"checked":[true,true,true]}],"challenges":[true]}"#).unwrap();
    let (mut p, msg) = Progress::load(&tmp.0);
    assert!(msg.is_empty() && p.records[0].classroom() && p.done() == 0 && p.challenges[0]);
    p.routes[0] = vec![(0, 2), (3, 5)];
    p.work[6] = 5;
    p.station[6] = 3;
    p.records[1].computed = true;
    p.save(&tmp.0).unwrap();
    let (q, msg) = Progress::load(&tmp.0);
    assert!(msg.is_empty() && q.records[0].classroom() && q.done() == 0 && q.records[1].computed);
    assert_eq!(q.routes, p.routes);
    assert_eq!(q.station, p.station);
    assert_eq!(q.work, p.work);
}
#[test]
fn workshops_generate_executable_sources() {
    let tmp = Temp::new("workshops");
    let b = Course::load();
    assert_eq!(b.work.iter().map(Vec::len).sum::<usize>(), 53);
    for (i, steps) in b.work.iter().enumerate() {
        let dir = b.kit(i, &tmp.0).unwrap();
        let manual = fs::read_to_string(dir.join("逐步实作.md")).unwrap();
        let task = fs::read_to_string(dir.join("独立改版.md")).unwrap();
        assert!(b.redesign[i].iter().all(|s| task.contains(s)));
        for step in steps {
            for field in step {
                assert!(manual.contains(field));
            }
        }
        let files: &[&str] = match i {
            5 => &[
                "v2/CMakeLists.txt",
                "sampler.c",
                "blink_base.c",
                "samples.csv",
            ],
            6 => &[
                "裸芯片主板.md",
                "芯片审查.csv",
                "check_nets.py",
                "check_nets_v4.py",
                "首板独立试验.md",
                "指示板网络.csv",
                "载板网络.csv",
                "参考物料.csv",
            ],
            7 => &[
                "plant.c",
                "v4/plant.c",
                "v4/独立试验.md",
                "v4/challenge.py",
                "断线仿真.csv",
                "motion.h",
                "motion_test.c",
                "bench.c",
                "outputs.h",
                "针脚.csv",
                "CMakeLists.txt",
            ],
            _ => &[],
        };
        for f in files {
            assert!(dir.join(f).is_file());
        }
    }
}
#[test]
fn new_instruments_cross_check() {
    use crate::models::*;
    assert_eq!(debounce(0, 3).1, vec![5]);
    assert!(debounce(1, 3).1.is_empty());
    assert_eq!(cache(64, 32, 80), [false; 8]);
    assert_eq!(cache(64, 16, 80).iter().filter(|v| **v).count(), 6);
    let mut m = lab("meter");
    m.set(1, 0);
    assert_eq!(m.readings()[2].1, "-1.500 V");
    assert_eq!(lab("pitch").readings()[0].1, "22.860 mm");
    assert_eq!(lab("brake").readings()[2].1, "7.000 cm");
    let mut s = lab("track");
    s.set(2, 4);
    for f in 1..=3 {
        s.set(1, 4);
        s.set(3, f);
        let t = track(s.values());
        assert_ne!(t.status, "跟踪");
        assert_eq!(t.stops_at, 2.);
        assert_eq!(t.trace.len(), 101);
        let mut values = s.values();
        values[2] = 2.;
        assert_eq!(track(values).status, t.status);
        values[2] = 1.;
        assert_eq!(track(values).status, "跟踪");
    }
}

#[test]
fn every_topic_has_figure_and_dossier() {
    use crate::catalog::FIGURES;
    let c = Course::load();
    let mut keys = HashSet::new();
    let mut figures = HashSet::new();
    let mut jobs = HashSet::new();
    let folder = Temp::new("dossiers");
    assert_eq!(COUNT, TOPICS.len());
    for stage in 0..STAGES.len() {
        assert!(!span(stage).is_empty());
        let dir = c.kit(stage, &folder.0).unwrap();
        let book = fs::read_to_string(dir.join("本阶段讲义-0.7.md")).unwrap();
        let report = fs::read_to_string(dir.join("逐课作品记录-0.7.md")).unwrap();
        for i in span(stage) {
            let t = &TOPICS[i];
            assert!(keys.insert(t.key) && jobs.insert(t.artifact));
            assert_eq!(t.stage, stage);
            let [plot, prompt, reason] = FIGURES[i];
            assert!(figures.insert(prompt));
            assert!(
                plot.split('~')
                    .all(|line| !line.trim().is_empty() && line.len() <= 47)
            );
            for s in [t.artifact, prompt, reason, c.lessons[i].title] {
                assert!(book.contains(s), "{s}");
            }
            assert!(report.contains(t.artifact));
            assert_eq!(c.lessons[i].lab.is_some(), t.experiment.is_none());
        }
    }
    assert_eq!(keys.len(), COUNT);
}

#[test]
fn migration_maps_all_legacy_positions_and_reorders_by_identity() {
    let tmp = Temp::new("remap");
    let mut original = Progress::default();
    original.current = 46;
    for n in 0..54 {
        let mut record = Record {
            started: true,
            star: n % 2 == 0,
            computed: n % 3 == 0,
            ..Default::default()
        };
        record.cards[1].due = 100 + n;
        original.records.push(record);
    }
    original.save(&tmp.0).unwrap();
    let (mut state, _) = Progress::load(&tmp.0);
    assert_eq!(TOPICS[state.current].key, "08.05");
    for (i, t) in TOPICS.iter().enumerate() {
        let record = &state.records[i];
        if let Some((s, l)) = t.key.split_once('.') {
            let n = (s.parse::<u64>().unwrap() - 1) * 6 + l.parse::<u64>().unwrap() - 1;
            assert_eq!(record.cards[1].due, 100 + n);
            assert_eq!(record.computed, n % 3 == 0);
            assert_eq!(record.star, n % 2 == 0);
        } else {
            assert!(!record.started);
        }
    }
    state.records[1].evidence = 2;
    state.records[1].predicted = true;
    state.ids.reverse();
    state.records.reverse();
    state.current = COUNT - 1 - state.current;
    state.save(&tmp.0).unwrap();
    let (restored, _) = Progress::load(&tmp.0);
    assert_eq!(TOPICS[restored.current].key, "08.05");
    assert!(restored.records[1].predicted && restored.records[1].evidence == 2);
}

#[test]
fn sweep_values_and_predictions() {
    let mut count = 0;
    for (i, t) in TOPICS.iter().enumerate() {
        let Some(e) = &t.experiment else { continue };
        count += 1;
        for y in 0..3 {
            for x in 1..4 {
                let a = e.result_at(x, y);
                let b = e.result_at(0, y);
                assert!(a.is_finite() && b.is_finite());
                assert_eq!(
                    e.trend(x, y),
                    if a == b {
                        1
                    } else if a > b {
                        2
                    } else {
                        0
                    }
                );
            }
        }
        assert!(e.values.iter().any(|v| *v != e.values[0]), "{}", code(i));
    }
    assert_eq!(count + 54, COUNT);
}
#[test]
fn independent_engineering_examples() {
    let read = |id: &str| {
        TOPICS
            .iter()
            .find(|t| t.key == id)
            .unwrap()
            .experiment
            .as_ref()
            .unwrap()
    };
    assert_eq!(read("wheel").result_at(2, 1), 42.441);
    assert_eq!(read("quad").result_at(3, 2), 2400.);
    assert_eq!(read("faultlab").result_at(1, 0), 40.);
    assert_eq!(read("faultlab").result_at(1, 1), 100.);
    assert_eq!(read("channel").result_at(2, 1), 3.);
    assert_eq!(read("ledrange").result_at(1, 1), 789.474);
    assert_eq!(read("i2cpull").result_at(2, 1), 398.231);
    assert_eq!(read("mapio").result_at(2, 1), 5.);
    assert_eq!(read("noise").result_at(3, 2), 2.);
}
#[test]
fn reviews_have_feasible_and_conflicting_constraints() {
    use crate::design::DESIGNS;
    for design in &DESIGNS {
        let [a, b, c] = &design.controls;
        let mut ok = 0;
        let mut tried = 0;
        for x in 0..a.1.len() {
            for y in 0..b.1.len() {
                for z in 0..c.1.len() {
                    let checks = design.evaluate([x, y, z]);
                    assert!(checks.iter().all(|v| v.1.is_finite()));
                    ok += usize::from(checks.iter().all(|v| v.passed()));
                    tried += 1;
                }
            }
        }
        assert!(ok > 0 && ok < tried);
    }
    assert!(DESIGNS[0].evaluate([2, 5, 3]).iter().all(|v| v.passed()));
    assert!(DESIGNS[1].evaluate([2, 1, 3]).iter().all(|v| v.passed()));
}

#[test]
fn each_lesson_requires_a_correct_prediction_and_a_supported_conclusion() {
    use crate::inquiry::{Action::*, INQUIRIES, Phase, Run};
    let mut scenarios = HashSet::new();
    for case in INQUIRIES.iter() {
        assert!(scenarios.insert(case.setup));
        for seed in 0..8 {
            for pred in 0..2 {
                for ans in 0..2 {
                    let mut run = Run::start(seed);
                    assert!(!run.step(Infer(ans)));
                    assert!(!run.step(Same));
                    assert!(run.common_seen && run.phase == Phase::Plan);
                    assert!(!run.step(Infer(ans)));
                    assert!(!run.step(Distinct));
                    assert!(!run.step(Infer(ans)));
                    assert!(!run.step(Predict(pred)));
                    assert!(!run.step(Predict(0)));
                    assert_eq!(run.phase, Phase::Explain);
                    let ok = ans == run.target && pred == 0;
                    assert_eq!(run.step(Infer(ans)), ok);
                    assert!(!run.step(Infer(run.target)));
                    assert_eq!(run.phase, Phase::Review(ok));
                }
            }
        }
    }
    assert_eq!(scenarios.len(), COUNT);
}
#[test]
fn inverse_tasks_are_solvable_and_discriminate_ties() {
    for e in TOPICS.iter().filter_map(|t| t.experiment.as_ref()) {
        for y in 0..3 {
            for seed in 0..6 {
                let t = e.inverse(y, seed);
                assert!((1..15).contains(&t.feasible));
                for x in 0..4 {
                    let d = e.result_at(x, t.row) - t.limit;
                    assert_eq!(
                        (t.feasible >> x) & 1 == 1,
                        if t.upper { d <= 0. } else { d >= 0. }
                    );
                }
            }
        }
    }
}

#[test]
fn counterfactuals_belong_to_their_figures() {
    let course = Course::load();
    let mut seen = std::collections::HashSet::new();
    for stage in 0..STAGES.len() {
        let book = course.handbook(stage);
        for i in span(stage) {
            let t = &crate::catalog::TRANSFERS[i];
            assert!(seen.insert(t.question));
            assert!(book.contains(t.question) && book.contains(t.why));
            assert!(t.question.ends_with('？'));
            let note = course.note(i);
            assert!(note.contains(t.question));
            assert!(note.contains(&crate::catalog::FIGURES[i][0].replace('~', "\n")));
            assert_ne!(t.trap, t.path[2]);
            assert!(t.path.iter().all(|step| !step.is_empty()));
        }
    }
    assert_eq!(seen.len(), COUNT);
}

#[test]
fn board_to_sensor_kit() {
    let temp = Temp::new("sensor-review");
    let kit = Course::load().kit(6, &temp.0).unwrap();
    for file in [
        "sensor_review.py",
        "从载板到传感器.md",
        "载板网络.csv",
        "check_nets_v4.py",
    ] {
        assert!(kit.join(file).is_file());
    }
}

/// Repeat with --release -- --ignored --nocapture --test-threads=1 in a fresh process.
#[test]
#[ignore = "local performance probe, never a timing assertion"]
fn performance_probe() {
    use std::{hint::black_box, time::Instant};
    fn median(name: &str, iterations: usize, mut run: impl FnMut()) {
        let mut ns = [0; 9];
        for sample in &mut ns {
            let start = Instant::now();
            for _ in 0..iterations {
                run()
            }
            *sample = start.elapsed().as_nanos() / iterations as u128;
        }
        ns.sort_unstable();
        println!("{name} median {} ns/op", ns[4]);
    }
    let dir = Temp::new("performance");
    let start = Instant::now();
    black_box(crate::practical::first_frame(black_box([3, 1, 1, 1, 0])));
    println!("first frame {} ns", start.elapsed().as_nanos());
    let (mut progress, _) = Progress::load(&dir.0);
    let course = Course::load();
    for (i, c) in progress
        .records
        .iter_mut()
        .flat_map(|r| &mut r.cards)
        .enumerate()
    {
        c.answer(false, (i * 133 % 283) as u64);
    }
    median("due count", 10000, || {
        black_box(progress.due_count(black_box(284)));
    });
    median("next due", 10000, || {
        black_box(progress.next_due(black_box(284), 0));
    });
    median("course parse", 200, || {
        black_box(Course::load());
    });
    median("profile save", 100, || {
        progress.no_grid = !progress.no_grid;
        progress.save(&dir.0).unwrap();
    });
    println!(
        "profile bytes {}",
        fs::metadata(dir.0.join("progress.json")).unwrap().len()
    );
    median("profile load", 100, || {
        black_box(Progress::load(&dir.0));
    });
    course.kit(6, &dir.0).unwrap();
    median("reopen PCB kit", 100, || {
        black_box(course.kit(6, &dir.0).unwrap());
    });
}

#[test]
fn concurrent_windows_cannot_clobber_the_profile() {
    let d = Temp::new("writers");
    let (mut first, warning, guard) = Progress::open(&d.0);
    assert!(guard.is_some() && warning.is_empty());
    first.records[17].star = true;
    first.save(&d.0).unwrap();
    let (mut second, warning, denied) = Progress::open(&d.0);
    assert!(denied.is_none() && !warning.is_empty());
    assert!(second.records[17].star);
    second.records[17].star = false;
    assert!(second.save(&d.0).is_err());
    drop(guard);
    let (next, warning, acquired) = Progress::open(&d.0);
    assert!(acquired.is_some() && warning.is_empty() && next.records[17].star);
}

#[test]
fn replacement_failure_preserves_the_target_and_removes_temporary_files() {
    let d = Temp::new("persist");
    let path = d.0.join("progress.json");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("keep"), "safe").unwrap();
    assert!(Progress::default().save(&d.0).is_err());
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(path.join("keep")).unwrap(), "safe");
}

#[test]
fn damaged_backups_never_reuse_an_existing_name() {
    let d = Temp::new("corruption");
    let samples = ["{", "not json", "[}{]"];
    for text in samples {
        fs::write(d.0.join("progress.json"), text).unwrap();
        assert!(!Progress::load(&d.0).1.is_empty());
    }
    let recovered: HashSet<_> = fs::read_dir(&d.0)
        .unwrap()
        .map(|f| fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    assert_eq!(recovered, samples.map(str::to_owned).into_iter().collect());
}

#[test]
fn oversized_and_future_profiles_are_never_overwritten() {
    let d = Temp::new("future");
    let path = d.0.join("progress.json");
    for bytes in [
        br#"{"schema":2,"future_feature":"abc"}"#.to_vec(),
        br#"{"schema":2,"records":{"course":"new format"}}"#.to_vec(),
        vec![b'x'; 4 * 1024 * 1024 + 1],
    ] {
        fs::write(&path, &bytes).unwrap();
        let (state, warning) = Progress::load(&d.0);
        assert!(!warning.is_empty());
        assert!(state.save(&d.0).is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn invalid_routes_and_saturated_card_counters_do_not_break_recovery() {
    let d = Temp::new("limits");
    let mut p = Progress::load(&d.0).0;
    p.routes[0] = vec![(0, 2), (0, 2), (7, 7), (4, 0), (1, usize::MAX), (4, 7)];
    p.solved[6] = u8::MAX;
    p.indicator[3] = usize::MAX;
    p.records[2].cards[1] = Card {
        level: usize::MAX,
        tries: u32::MAX,
        errors: u32::MAX,
        ..Default::default()
    };
    p.save(&d.0).unwrap();
    let mut p = Progress::load(&d.0).0;
    assert_eq!(p.routes[0], vec![(0, 2), (4, 7)]);
    assert_eq!(p.solved[6], 7);
    assert_eq!(p.indicator[3], 0);
    let c = &mut p.records[2].cards[1];
    c.answer(true, u64::MAX - 1);
    assert_eq!((c.level, c.tries, c.due), (5, u32::MAX, u64::MAX));
    c.answer(false, u64::MAX);
    assert_eq!(c.errors, u32::MAX);
}

#[test]
fn scheduling_queries_agree_with_the_reference_sort_including_ties() {
    let d = Temp::new("due");
    let mut p = Progress::load(&d.0).0;
    for (i, card) in p.records.iter_mut().flat_map(|r| &mut r.cards).enumerate() {
        if i % 7 != 0 {
            card.answer(false, (13 * i % 17) as u64);
        }
    }
    for t in 0..=18 {
        let mut due: Vec<_> = (0..2 * COUNT)
            .filter(|&id| id % 7 != 0 && (13 * id % 17) as u64 <= t)
            .collect();
        due.sort_by_key(|id| 13 * id % 17);
        assert_eq!(p.due_count(t), due.len());
        assert_eq!(&p.review_ids()[..due.len()], due.as_slice());
        for except in 0..2 * COUNT {
            assert_eq!(
                p.next_due(t, except),
                due.iter().copied().find(|&i| i != except)
            );
        }
    }
}

#[test]
fn templates_detect_conflicts_and_skip_rendering_existing_files() {
    let d = Temp::new("templates");
    let file = d.0.join("result");
    crate::storage::create(&file, "original").unwrap();
    crate::storage::create_with::<String>(&file, || panic!("already exists")).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "original");
    assert!(crate::storage::create(&d.0, "conflict").is_err());
    let course = Course::load();
    let note =
        d.0.join(format!("{} {}.txt", TOPICS[4].key, course.lessons[4].title));
    fs::write(&note, "typed in TextEdit").unwrap();
    assert!(course.notes(&d.0).unwrap()[4]);
    fs::remove_file(note).unwrap();
    assert!(!course.notes(&d.0).unwrap()[4]);
}

#[test]
fn sweep_logs_have_one_header_and_a_complete_row_per_experiment() {
    let d = Temp::new("sweep");
    let course = Course::load();
    for (i, topic) in TOPICS.iter().enumerate() {
        if let Some(e) = &topic.experiment {
            course.log_sweep(&d.0, i, (3, 2), e.trend(3, 2)).unwrap();
        }
    }
    let rows = fs::read_to_string(d.0.join("参数实验.csv")).unwrap();
    assert_eq!(rows.lines().count(), 89);
    assert!(rows.lines().all(|line| line.split(',').count() == 13));
}

#[test]
fn model_samples_are_shared_until_a_knob_changes() {
    use std::rc::Rc;
    let mut track = lab("track");
    let previous = track.trajectory();
    assert!(Rc::ptr_eq(&previous, &track.trajectory()));
    track.change(1, true);
    assert!(!Rc::ptr_eq(&previous, &track.trajectory()));
    assert_eq!(
        track.trajectory().trace,
        crate::models::track(track.values()).trace
    );
    let mut robot = lab("robot");
    let path = robot.poses();
    assert!(Rc::ptr_eq(&path, &robot.poses()));
    robot.change(1, false);
    assert_ne!(path[180], robot.poses()[180]);
    let mut control = lab("control");
    let curve = control.control_response();
    assert!(Rc::ptr_eq(&curve, &control.control_response()));
    control.change(0, true);
    assert_ne!(curve, control.control_response());
}
#[test]
fn direct_cache_formula_matches_tag_simulation() {
    for size in [32, 64, 128] {
        for block in [8, 16, 32] {
            for b in 0..=256 {
                let mut tags = vec![None; size / block];
                let expected = std::array::from_fn(|i| {
                    let tag = if i % 2 == 0 { 0 } else { b / block };
                    tags[tag % (size / block)].replace(tag) == Some(tag)
                });
                assert_eq!(crate::models::cache(size, block, b), expected);
            }
        }
    }
}
#[test]
fn cpu_ignores_steps_after_halt_and_unrelated_labs_ignore_step() {
    let mut cpu = lab("cpu");
    for _ in 0..25 {
        cpu.step_cpu();
    }
    assert!(Cpu::run(cpu.positions()[0], cpu.positions()[1]).halt);
    let final_position = cpu.positions();
    cpu.step_cpu();
    assert_eq!(cpu.positions(), final_position);
    let mut unrelated = lab("meter");
    let initial = unrelated.positions();
    unrelated.step_cpu();
    assert_eq!(unrelated.positions(), initial);
}

#[test]
fn incomplete_numbers_and_backspace_are_editable_after_checking() {
    use crate::bridge::{CheckResult, Entry};
    let mut entry = Entry::default();
    for raw in ["", "-", ".", "-."] {
        entry.edit('C', 12.);
        for digit in raw.chars() {
            entry.edit(digit, 12.);
        }
        assert!(!entry.edit('=', 12.));
        assert_eq!(entry.result, CheckResult::Incomplete);
    }
    entry.edit('C', 12.);
    for c in "12".chars() {
        entry.edit(c, 12.);
    }
    assert!(entry.edit('=', 12.));
    entry.edit('<', 12.);
    assert_eq!(entry.input, "1");
    assert_eq!(entry.result, CheckResult::Editing);
    entry.edit('?', 12.);
    entry.edit('2', 12.);
    assert!(!entry.edit('=', 12.));
}

#[test]
fn objc_block_can_outlive_its_stack_and_first_owner() {
    let bias = Box::new(40_i32);
    let first = block::ConcreteBlock::new(move |n: i32| *bias + n).copy();
    let retained = first.clone();
    drop(first);
    // SAFETY: the live retained block has exactly this argument and return ABI.
    assert_eq!(unsafe { retained.call((2_i32,)) }, 42);
}
