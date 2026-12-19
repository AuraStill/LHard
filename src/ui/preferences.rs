use super::*;
impl Studio {
    pub(super) fn library(&self, cx: &Cx) -> Div {
        let mut v = col().gap(px(14.)).child(self.para(
            "主课、实验和题库均可离线学习。下列视频、手册和研究资料在系统浏览器中打开，需要联网。",
        ));
        for (section, resources) in RESOURCES {
            let mut block = panel().overflow_hidden();
            for &(name, info, url) in *resources {
                block = block
                    .child(line_item(
                        url,
                        row()
                            .py(px(14.))
                            .child(ic("open", 16., self.green()))
                            .child(
                                col()
                                    .flex_1()
                                    .gap(px(4.))
                                    .child(bold(name, 15., INK))
                                    .child(label(info, 13., SUB)),
                            ),
                        Link(url),
                        cx,
                    ))
                    .child(rule());
            }
            v = v.child(bold(*section, 17., INK)).child(block);
        }
        v
    }
    pub(super) fn settings(&self, cx: &Cx) -> Div {
        let mut themes = row().gap(px(10.)).flex_wrap();
        for (n, (title, c, tint, _)) in THEME.iter().copied().enumerate() {
            let selected = n == self.progress.theme;
            themes = themes.child(tap(
                ("theme", n),
                row()
                    .h(px(42.))
                    .px(px(14.))
                    .gap(px(8.))
                    .bg(rgb(tint))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(rgb(if selected { c } else { tint }))
                    .child(div().size(px(11.)).rounded(px(2.)).bg(rgb(c)))
                    .child(bold(title, 14., c))
                    .when(selected, |v| v.child(ic("check", 14., c))),
                Theme(n),
                cx,
            ));
        }
        let fonts = ["标准", "大号", "特大"]
            .into_iter()
            .enumerate()
            .map(|(n, name)| {
                let icon = if n == self.progress.text { "check" } else { "" };
                btn(("text", n), name, icon, Text(n), cx)
            });
        let appearance = pad()
            .child(bold("终端配色", 17., INK))
            .child(themes)
            .child(rule())
            .child(
                row()
                    .gap(px(10.))
                    .child(label("教学正文字号", 14., SUB))
                    .child(spacer())
                    .children(fonts),
            )
            .child(self.para("预览   电压是两点之间的电势差。"))
            .child(rule())
            .child(
                row()
                    .justify_between()
                    .child(label("首页背景网格", 14., SUB))
                    .child(btn(
                        "grid",
                        if self.progress.no_grid {
                            "关闭"
                        } else {
                            "开启"
                        },
                        "",
                        Grid,
                        cx,
                    )),
            );
        let local = pad()
            .child(bold("本地数据", 17., INK))
            .child(label(
                "备份时请复制整个目录，包括进度、笔记和项目文件。",
                14.,
                SUB,
            ))
            .child(mono(self.base.display().to_string(), 12., DIM))
            .child(row().child(btn("folder", "打开数据目录", "folder", Folder, cx)));
        let keys = pad()
            .child(bold("快捷键", 16., INK))
            .child(mono(
                "⌘ 1–7   切换工作区       ⌘ ,   偏好设置       Esc   返回       ⌘ Q   退出",
                13.,
                SUB,
            ))
            .child(mono(
                "Home / End   跳到复习或笔记列表的首行与末行",
                13.,
                SUB,
            ))
            .child(label(
                concat!(
                    "LHard   ",
                    env!("CARGO_PKG_VERSION"),
                    "     /     Rust + GPUI     /     Apple Silicon"
                ),
                12.,
                DIM,
            ));
        col()
            .gap(px(16.))
            .child(appearance)
            .child(local)
            .child(keys)
    }
}
type ResourceGroup = (S, &'static [(S, S, S)]);
const RESOURCES: &[ResourceGroup] = &[
    (
        "讲座与实践",
        &[
            (
                "MIT 6.002 · 电路与电子学",
                "英文视频 · 先看第 1、2 讲，再用分压实验验证节点分析。",
                "https://ocw.mit.edu/courses/6-002-circuits-and-electronics-spring-2007/video_galleries/video-lectures/",
            ),
            (
                "MIT 6.004 · 计算结构",
                "英文视频与练习 · 对照时序、流水线和缓存章节画逐拍图。",
                "https://ocw.mit.edu/courses/6-004-computation-structures-spring-2017/",
            ),
            (
                "MIT 6.01SC · 电气工程与计算机科学导论",
                "课程与实验 · 从状态机、反馈控制走到机器人。",
                "https://ocw.mit.edu/courses/6-01sc-introduction-to-electrical-engineering-and-computer-science-i-spring-2011/",
            ),
            (
                "Nand2Tetris · 从门电路到计算机",
                "动手项目 · 用第 1、2、3、5 项扩展你的 ALU 和处理器。",
                "https://www.nand2tetris.org/course",
            ),
            (
                "RISC-V · RV32I 指令规格",
                "规范 · 从立即数编码、x0 和算术行为开始读。",
                "https://docs.riscv.org/reference/isa/unpriv/rv32.html",
            ),
        ],
    ),
    (
        "从测量到首板",
        &[
            (
                "SparkFun · 万用表入门",
                "检查插孔、量程与连接方法。实操以手中仪表的说明书为准。",
                "https://learn.sparkfun.com/tutorials/how-to-use-a-multimeter/all",
            ),
            (
                "Tektronix · 示波器探头基础",
                "操作前核对探头接地、补偿与额定值。",
                "https://download.tek.com/document/ABCs-of-Probes-Primer-60W-6053-17.pdf",
            ),
            (
                "Raspberry Pi Pico · 数据手册",
                "PDF · 先核对实物版本、针脚图、电源和机械尺寸。",
                "https://pip-assets.raspberrypi.com/categories/610-raspberry-pi-pico/documents/RP-008307-DS-3-pico-datasheet.pdf",
            ),
            (
                "Pico · 开发环境与首次烧录",
                "PDF · 从官方 blink 示例开始，建立可复现的编译环境。",
                "https://datasheets.raspberrypi.com/pico/getting-started-with-pico.pdf",
            ),
            (
                "Pico SDK · 硬件 API",
                "GPIO、ADC、PWM、I²C 和定时器参考。",
                "https://pip-assets.raspberrypi.com/categories/609-microcontroller-boards/documents/RP-009085-KB-4-raspberry-pi-pico-c-sdk.pdf",
            ),
            (
                "KiCad · 中文入门手册",
                "从原理图到 PCB、规则检查与生产文件。",
                "https://docs.kicad.org/10.0/zh/getting_started_in_kicad/getting_started_in_kicad.html",
            ),
            (
                "Analog Devices · MT-101 去耦",
                "PDF · 对比不同布局的高频回路。",
                "https://www.analog.com/media/en/training-seminars/tutorials/MT-101.pdf",
            ),
            (
                "Texas Instruments · DRV8833",
                "PDF · 在接线前检查模块与芯片的真值表、供电和热限制。",
                "https://www.ti.com/lit/ds/symlink/drv8833.pdf",
            ),
            (
                "Pololu · 电机控制器指南",
                "参考启动与堵转电流的讨论，具体接线看所选驱动模块。",
                "https://www.pololu.com/docs/0J44/all",
            ),
        ],
    ),
    (
        "板级设计与机器人专项",
        &[
            (
                "RP2040 · 官方硬件最小系统",
                "第七阶段 · 电源、时钟、外部存储和 USB 设计复核。",
                "https://datasheets.raspberrypi.com/rp2040/hardware-design-with-rp2040.pdf",
            ),
            (
                "NXP · I²C 规范",
                "第六、七阶段 · 核对开漏接口、上升时间与应答。",
                "https://www.nxp.com/docs/en/user-guide/UM10204.pdf",
            ),
            (
                "Northwestern · Modern Robotics 13.4",
                "第八阶段 · 轮式里程计与车体坐标变换。",
                "https://modernrobotics.northwestern.edu/nu-gm-book-resource/13-4-odometry/",
            ),
        ],
    ),
    (
        "课程设计参考",
        &[
            (
                "IES · 如何安排教学与练习",
                "实践指南 · 间隔学习、提取练习、交替安排例题与独立解题。",
                "https://ies.ed.gov/ncee/wwc/PracticeGuide/1",
            ),
            (
                "Mathematical Circles · 俄式数学小组",
                "从特例出发，寻找反例，口头论证，再推广到一般情况。",
                "https://impa.br/books/mathematical-circles-the-russian-experiment/",
            ),
            (
                "MIPT · 物理技术教育体系",
                "基础训练与真实研究问题相结合。",
                "https://eng.mipt.ru/why-mipt/",
            ),
        ],
    ),
];
