//! Non-destructive project export. Existing work always wins.
use crate::{
    course::*,
    storage::{create, create_with},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

impl Course {
    pub fn kit(&self, i: usize, base: &Path) -> io::Result<PathBuf> {
        let p = &self.projects[i];
        let dir = base.join(format!("P{:02} {}", i + 1, p.name));
        fs::create_dir_all(&dir)?;
        create(
            &dir.join("任务与验收.md"),
            &format!(
                "# {}\n\n{}\n\n## 准备\n{}\n\n## 实施\n{}\n\n## 验收证据\n- [ ] {}\n\n## 记录\n版本、场地、仪器、实测或仿真、原始数据路径、待验证项、复现人\n",
                p.name,
                p.target,
                p.items,
                p.steps.join("\n\n"),
                p.checks.join("\n- [ ] ")
            ),
        )?;
        create(
            &dir.join("实验记录.csv"),
            "时间,版本,条件,实物或仿真,预期,读数,单位,误差,结论,证据文件,待验证项\n",
        )?;
        create_with(&dir.join("逐步实作.md"), || {
            let mut manual = format!(
                "# P{:02}  {}\n\n每一步先写预测，再记录条件、单位、证据路径与结论。实物未测的项目保持待验。\n",
                i + 1,
                p.name
            );
            for (n, [title, task, figure, ok, why]) in self.work[i].iter().enumerate() {
                manual.push_str(&format!("\n## {:02}  {title}\n\n{task}\n\n> {figure}\n\n### 怎样确认\n\n{ok}\n\n### 结果不符时\n\n{why}\n",n+1));
            }
            manual
        })?;
        create_with(&dir.join("本阶段讲义-0.7.md"), || self.handbook(i))?;
        create_with(&dir.join("逐课作品记录-0.7.md"), || {
            let mut dossier = format!(
                "# P{:02}　逐课作品记录\n\n每项记录版本、预测与单位、原始数据路径、偏差、实测或仿真、未验证的风险。\n",
                i + 1
            );
            for n in span(i) {
                let l = &self.lessons[n];
                dossier.push_str(&format!("\n## {}　{}\n\n{}\n\n**闭卷复述**　{}\n\n- 类型和条件\n- 预测、证据与误差\n- 反例与复验\n",code(n),l.title,TOPICS[n].artifact,l.teach));
            }
            dossier
        })?;
        let [title, brief, evidence, review] = self.redesign[i];
        create(
            &dir.join("独立改版.md"),
            &format!(
                "# {title}\n\n先离开逐步指引，独立完成第一版，再请同伴改变一个条件。\n\n{brief}\n\n## 验收证据\n\n{evidence}\n\n## 我的提交\n\n- 假设与量纲\n- 第一版方案、失败证据与改动\n- 独立复测与待验风险\n\n<details><summary>提交后再读 · 复核要点</summary>\n\n{review}\n\n</details>\n"
            ),
        )?;
        if i == 5 {
            fs::create_dir_all(dir.join("v2"))?;
        }
        if i == 7 {
            fs::create_dir_all(dir.join("v4"))?;
        }
        let files: &[(&str, &str)] = match i {
            0 => &[(
                "divider.cir",
                "* DC divider in SPICE\nVs in 0 3\nR1 in out 1k\nR2 out 0 1k\nRL out 0 10k\n.op\n.end\n",
            )],
            1 => &[(
                "标定.csv",
                "参考值,原始码,电压,拟合或留出,预测值,残差,是否饱和\n",
            )],
            2 => &[("alu.rs", include_str!("../kits/alu.rs"))],
            3 => &[("tick.sv", include_str!("../kits/tick.sv"))],
            4 => &[(
                "trace.csv",
                "instruction,pc_after,a,out,halted\nLDI 3,1,3,0,0\nDEC,2,2,0,0\nJNZ 1,1,2,0,0\nDEC,2,1,0,0\nJNZ 1,1,1,0,0\nDEC,2,0,0,0\nJNZ 1,3,0,0,0\nOUT,4,0,0,0\nHALT,4,0,0,1\n",
            )],
            5 => &[
                ("v2/CMakeLists.txt", include_str!("../kits/pico.cmake")),
                ("blink_base.c", include_str!("../kits/blink_base.c")),
                ("构建说明.md", include_str!("../kits/pico.md")),
                ("samples.csv", include_str!("../kits/samples.csv")),
                ("replay.rs", include_str!("../kits/replay.rs")),
                ("回放实验.md", include_str!("../kits/replay.md")),
                ("sampler.c", include_str!("../kits/sampler.c")),
                ("CMakeLists.txt", include_str!("../kits/CMakeLists.txt")),
            ],
            6 => &[
                ("裸芯片主板.md", include_str!("../kits/chip.md")),
                (
                    "芯片审查.csv",
                    "位号,物理焊盘,手册版本和页码,名称,方向,网络,启动状态,电源域,允许范围,去耦位号,封装核对,测点,异常条件,审查者,证据路径\n",
                ),
                ("首板从零实作.md", include_str!("../kits/first_board.md")),
                ("首板独立试验.md", include_str!("../kits/board_exam.md")),
                (
                    "从载板到传感器.md",
                    include_str!("../kits/sensor_review.md"),
                ),
                ("sensor_review.py", include_str!("../kits/sensor_review.py")),
                ("指示板网络.csv", include_str!("../kits/indicator.csv")),
                ("check_nets_v4.py", include_str!("../kits/check_nets.py")),
                ("载板网络.csv", include_str!("../kits/nets.csv")),
                ("参考物料.csv", include_str!("../kits/bom.csv")),
                ("check_nets.py", include_str!("../kits/check_nets.py")),
                ("审图指南.md", include_str!("../kits/pcb.md")),
                (
                    "BOM.csv",
                    "位号,功能,制造商料号,封装,数量,额定参数,替代限制,已核对\n",
                ),
                (
                    "接口.csv",
                    "连接器,观察方向,脚号,网络,电平,方向,测点,误插后果\n",
                ),
            ],
            7 => &[
                ("v4/独立试验.md", include_str!("../kits/drive_exam.md")),
                ("v4/challenge.py", include_str!("../kits/challenge.py")),
                ("v4/plant.c", include_str!("../kits/plant.c")),
                ("v4/无动力标定.md", include_str!("../kits/bench_course.md")),
                ("v4/calibrate.py", include_str!("../kits/calibrate.py")),
                ("v4/frame.c", include_str!("../kits/frame.c")),
                ("v4/motion.h", include_str!("../kits/motion.h")),
                ("台架指南.md", include_str!("../kits/robot.md")),
                ("针脚.csv", include_str!("../kits/robot_pins.csv")),
                ("CMakeLists.txt", include_str!("../kits/bench.cmake")),
                ("bench.c", include_str!("../kits/bench.c")),
                ("plant.c", include_str!("../kits/plant.c")),
                ("断线仿真.csv", include_str!("../kits/plant.csv")),
                ("motion.h", include_str!("../kits/motion.h")),
                ("motion_test.c", include_str!("../kits/motion_test.c")),
                ("outputs.h", include_str!("../kits/outputs.h")),
                (
                    "轮速标定.csv",
                    "左右,有效轮周mm,正方向,每圈A上升数,窗口ms,计数,速度mm每秒,备注\n",
                ),
                (
                    "赛道记录.csv",
                    "版本,工况,时间,左原始,右原始,左速度,右速度,左指令,右指令,状态,横差cm,撤驱动ms,停距cm,证据\n",
                ),
                ("robot.rs", include_str!("../kits/robot.rs")),
                (
                    "仿真说明.txt",
                    "在工程包目录运行 rustc --test robot.rs -o sim && ./sim\n运行的是运动指令与停车逻辑测试。它不会驱动硬件，也没有模拟真实制动距离。\n",
                ),
            ],
            _ => &[
                (
                    "验收.csv",
                    "需求编号,工况,通过界限,样本量,板号,版本,测量方法,原始数据,判定,复现人\n",
                ),
                (
                    "风险.csv",
                    "功能,失效模式,后果,严重性,检测,独立保护,遗留风险,责任人\n",
                ),
                (
                    "变更.csv",
                    "版本,原因,涉及需求,影响范围,回归结果,回退方法\n",
                ),
            ],
        };
        for (name, body) in files {
            create(&dir.join(name), body)?;
        }
        Ok(dir)
    }
}
