use crate::{bridge::BRIDGES, catalog::FIGURES, course::*};
use std::fmt::Write;

impl Course {
    pub fn handbook(&self, stage: usize) -> String {
        let bridges = &BRIDGES;
        let p = &self.projects[stage];
        let mut out = format!(
            "# {:02}　{}\n\n**阶段作品**　{}\n\n{}\n\n{}\n\n每课先预测再看读数，纸上或模拟结果须注明来源。实物试验只在具备相应设备、低压保护与指导时开展。图中缩写和连线用于推理，所有脚位和额定值以具体器件资料为准。\n",
            stage + 1,
            STAGES[stage],
            p.name,
            p.target,
            p.items
        );
        for i in span(stage) {
            let t = &TOPICS[i];
            let l = &self.lessons[i];
            let b = &bridges[i];
            let c = &crate::inquiry::INQUIRIES[i];
            let [drawing, prompt, reason] = FIGURES[i];
            writeln!(
                out,
                "\n---\n\n## {}　{}\n\n{}　·　{}\n",
                code(i),
                l.title,
                t.unit,
                l.hook
            )
            .unwrap();
            if let Some(n) = b.prior {
                writeln!(out, "**先修**　{}　{}\n", code(n), self.lessons[n].title).unwrap();
            }
            for (name, part) in b.steps {
                writeln!(out, "**{name}**　{part}\n").unwrap();
            }
            writeln!(out, "### {}\n\n{}\n", c.title, c.lesson).unwrap();
            writeln!(out,"### 读图\n\n```text\n{}\n```\n\n{}\n\n### 原理与算例\n\n{}\n\n{}\n\n`{}`\n\n{}\n\n### 动手验证\n\n{}\n",drawing.replace('~',"\n"),prompt,l.body[0],l.body[1],l.formula,l.example,l.task).unwrap();
            let transfer = &crate::catalog::TRANSFERS[i];
            writeln!(out, "**读图变式**　{}\n", transfer.question).unwrap();
            let mut inverse = String::new();
            if let Some(e) = &t.experiment {
                let q = e.inverse(0, i);
                writeln!(out,"**反推设计**　{} 固定为 {}，{}{} {} {}。按显示精度选出所有满足要求的 {}，包含等号。\n",e.b,e.y[q.row],e.result,if q.upper{"不超过"}else{"不低于"},q.limit,e.unit,e.a).unwrap();
                for x in 0..4 {
                    let pass = if q.feasible & (1 << x) != 0 {
                        "符合"
                    } else {
                        "越界"
                    };
                    writeln!(
                        inverse,
                        "- x = {}　→　{} {}　{pass}",
                        e.x[x],
                        e.result_at(x, q.row),
                        e.unit
                    )
                    .unwrap();
                }
                writeln!(
                    out,
                    "x 可选 {}，y 可选 {}。先做一组预测，再到应用中验证。\n",
                    e.x.join("、"),
                    e.y.join("、")
                )
                .unwrap();
            }
            writeln!(
                out,
                "**交付物**　{}\n\n**闭卷复述**　{}\n\n### 独立练习\n\n1. {}（{}）",
                t.artifact, l.teach, b.problem, b.unit
            )
            .unwrap();
            let blind = format!(
                "### 盲测排错\n\n{}\n\n- A　{}\n- B　{}\n\n先预测两个候选解释各会出现什么读数。选一项能区分它们的检查，记录理由，再打开应用抽取情境。\n\n| 检查 | A 的预期 | B 的预期 |\n|---|---|---|\n| {} | | |\n| {} | | |\n",
                c.setup,
                c.causes[0],
                c.causes[1],
                if i % 2 == 0 { c.common.0 } else { c.test },
                if i % 2 == 0 { c.test } else { c.common.0 }
            );
            let mut key = format!(
                "**读图**　{reason}\n\n1. {} {}。{}",
                b.expected, b.unit, b.solution
            );
            write!(
                key,
                "\n\n**变式推理**　{}。{}\n",
                transfer.path.join(" → "),
                transfer.why
            )
            .unwrap();
            for (j, q) in l.quiz.iter().enumerate() {
                let pos = (i + j * 2) % 3;
                let mut choices = q.options;
                choices.rotate_right(pos);
                writeln!(
                    out,
                    "{}. {}\n   - A　{}\n   - B　{}\n   - C　{}",
                    j + 2,
                    q.prompt,
                    choices[0],
                    choices[1],
                    choices[2]
                )
                .unwrap();
                write!(key, "\n{}. {}　{}", j + 2, ["A", "B", "C"][pos], q.reason).unwrap();
            }
            write!(
                key,
                "\n\n**排错复盘**　{}时，两者都得到{}。改为{}，A 应为{}，B 应为{}。\n\n{}",
                c.common.0, c.common.1, c.test, c.results[0], c.results[1], c.reasoning
            )
            .unwrap();
            if !inverse.is_empty() {
                write!(key, "\n\n**反推核对**\n\n{inverse}").unwrap();
            }
            writeln!(
                out,
                "\n{blind}\n<details><summary>做完后核对读图与练习</summary>\n\n{key}\n\n</details>"
            )
            .unwrap();
        }
        let [title, question, hint, proof, change, answer] = self.seminars[stage];
        writeln!(out,"\n## 阶段研讨　{title}\n\n{question}\n\n<details><summary>提示与推导</summary>\n\n{hint}\n\n{proof}\n\n</details>\n\n### 变式\n\n{change}\n\n<details><summary>核对</summary>\n\n{answer}\n\n</details>").unwrap();
        match stage {
            6 => {
                out.push_str(include_str!("../kits/first_board.md"));
                out.push_str(include_str!("../kits/board_exam.md"));
            }
            7 => {
                out.push_str(include_str!("../kits/bench_course.md"));
                out.push_str(include_str!("../kits/drive_exam.md"));
            }
            _ => {}
        }
        out
    }
}
