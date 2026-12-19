//! Ordered curriculum compiled into the application. No filesystem access at runtime.
use crate::labs::LABS;
pub const STAGES: [&str; 9] = [
    "直流电路基础",
    "模拟电路与信号",
    "数字逻辑设计",
    "时序电路与 FPGA",
    "计算机体系结构",
    "嵌入式开发",
    "PCB 设计与调试",
    "机器人与控制",
    "工业验证与交付",
];
pub use crate::catalog::{COUNT, TOPICS, code, span};
pub type S = &'static str;
pub struct Quiz {
    pub prompt: S,
    pub options: [S; 3],
    pub reason: S,
}
pub struct Lesson {
    pub title: S,
    pub lab: Option<usize>,
    pub hook: S,
    pub body: [S; 2],
    pub formula: S,
    pub example: S,
    pub task: S,
    pub quiz: [Quiz; 2],
    pub teach: S,
}
pub struct Project {
    pub name: S,
    pub target: S,
    pub items: S,
    pub steps: [S; 3],
    pub checks: [S; 3],
}
pub struct Course {
    pub redesign: Vec<[S; 4]>,
    pub work: Vec<Vec<[S; 5]>>,
    pub seminars: Vec<[S; 6]>,
    pub lessons: Vec<Lesson>,
    pub projects: Vec<Project>,
}
impl Course {
    pub fn load() -> Self {
        fn quiz(row: S) -> Quiz {
            let [prompt, a, b, c, reason] = crate::dataset::fixed(row.split('|'));
            Quiz {
                prompt,
                options: [a, b, c],
                reason,
            }
        }
        static ROWS: [[S; 10]; COUNT] = include!(concat!(env!("OUT_DIR"), "/lessons.rs"));
        let lessons = ROWS
            .iter()
            .map(
                |&[meta, hook, p, q, formula, example, task, q1, q2, teach]| {
                    let (title, key) = meta.split_once('|').unwrap();
                    let lab = LABS.iter().position(|l| l.key == key);
                    assert!(lab.is_some() || key == "sweep");
                    Lesson {
                        title,
                        lab,
                        hook,
                        body: [p, q],
                        formula,
                        example,
                        task,
                        quiz: [quiz(q1), quiz(q2)],
                        teach,
                    }
                },
            )
            .collect::<Vec<_>>();
        let projects = include_str!("../data/projects.txt")
            .trim()
            .split("\n\n")
            .map(|block| {
                let [name, target, items, a, b, c, checks] = crate::dataset::fixed(block.lines());
                Project {
                    name,
                    target,
                    items,
                    steps: [a, b, c],
                    checks: crate::dataset::fixed(checks.split('|')),
                }
            })
            .collect::<Vec<_>>();
        assert_eq!((lessons.len(), projects.len()), (COUNT, STAGES.len()));
        let seminars = include_str!("../data/seminars.txt")
            .trim()
            .split("\n\n")
            .map(|s| crate::dataset::fixed(s.lines()))
            .collect::<Vec<_>>();
        assert_eq!(seminars.len(), STAGES.len());
        let work: Vec<Vec<[S; 5]>> = include_str!("../data/workshop.txt")
            .trim()
            .split("\n\n")
            .enumerate()
            .map(|(i, block)| {
                let mut lines = block.lines();
                assert!(
                    lines
                        .next()
                        .unwrap()
                        .starts_with(&format!("P{:02} ", i + 1))
                );
                let rows: Vec<_> = lines.map(|s| crate::dataset::fixed(s.split('|'))).collect();
                assert!((1..=16).contains(&rows.len()));
                rows
            })
            .collect();
        assert_eq!(work.len(), STAGES.len());
        let redesign = include_str!("../data/redesign.txt")
            .trim()
            .split("\n\n")
            .enumerate()
            .map(|(i, block)| {
                let task: [S; 4] = crate::dataset::fixed(block.lines());
                assert!(task[0].starts_with(&format!("P{:02} ", i + 1)));
                task
            })
            .collect::<Vec<_>>();
        assert_eq!(redesign.len(), STAGES.len());
        Self {
            redesign,
            work,
            lessons,
            projects,
            seminars,
        }
    }
    pub fn note(&self, i: usize) -> String {
        let l = &self.lessons[i];
        format!(
            "LHard   /   {}   {}\n\n实验任务\n{}\n\n本课交付物\n{}\n\n读图变式\n{}\n\n题图（等宽字体）\n{}\n\n我的预测与理由\n\n\n实际读数、单位与实验条件\n\n\n差异与下一次实验\n\n\n闭卷讲解\n{}\n\n\n卡住的概念与修正后的解释\n\n\n一个能推翻原结论的反例\n",
            code(i),
            l.title,
            l.task,
            TOPICS[i].artifact,
            crate::catalog::TRANSFERS[i].question,
            crate::catalog::FIGURES[i][0].replace('~', "\n"),
            l.teach
        )
    }
}
