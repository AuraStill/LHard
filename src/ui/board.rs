// Physical header order on the original non-wireless Pico, component side, USB at the top.
use super::*;

const PINS: [S; 40] = [
    "GP0", "GP1", "GND", "GP2", "GP3", "GP4", "GP5", "GND", "GP6", "GP7", "GP8", "GP9", "GND",
    "GP10", "GP11", "GP12", "GP13", "GND", "GP14", "GP15", "GP16", "GP17", "GND", "GP18", "GP19",
    "GP20", "GP21", "GND", "GP22", "RUN", "GP26", "GP27", "AGND", "GP28", "ADC_VREF", "3V3 OUT",
    "3V3 EN", "GND", "VSYS", "VBUS",
];

fn role(project: usize, pin: usize) -> Option<S> {
    match (project, pin) {
        (5 | 6, 20) => Some("经 1 kΩ 串联电阻接红色 LED 阳极"),
        (5 | 6, 18) => Some("接 LED 阴极，作为电流回路"),
        (5 | 6, 31) => Some("ADC0 接电位器滑端，范围 0 到 3.3 V"),
        (5 | 6, 33) => Some("接电位器低端，作为模拟参考地"),
        (5 | 6, 36) => Some("接电位器高端，只用板载 3.3 V 输出"),
        (6, 19) => Some("按键另一端接地，输入使能上拉"),
        (6, 6) => Some("I²C0 数据 SDA，检查上拉电压"),
        (6, 7) => Some("I²C0 时钟 SCL，检查上拉电压"),
        (7, 9) => Some("逻辑信号 → 驱动板 AIN1"),
        (7, 10) => Some("逻辑信号 → 驱动板 AIN2"),
        (7, 11) => Some("逻辑信号 → 驱动板 BIN1"),
        (7, 12) => Some("逻辑信号 → 驱动板 BIN2"),
        (7, 13) => Some("与驱动板共参考地，电机回流走功率支路"),
        (7, 14) => Some("GP10 左编码器 A，上升沿计数"),
        (7, 15) => Some("GP11 左编码器 B，用于判断方向"),
        (7, 16) => Some("GP12 右编码器 A，上升沿计数"),
        (7, 17) => Some("GP13 右编码器 B，用于判断方向"),
        (7, 19) => Some("GP14 手持授权，常开按钮接地"),
        (7, 21) => Some("GP16 常闭停止输入接地，不能替代独立动力切断"),
        (7, 33) => Some("模拟参考地，按探头模块资料复核回路"),
        (7, 31) => Some("ADC0 接左侧传感器信号，先移除电位器"),
        (7, 32) => Some("ADC1 接右侧传感器信号，限制在 0 到 3.3 V"),
        _ => None,
    }
}

impl Studio {
    pub(super) fn pinout(&self, i: usize, cx: &Cx) -> Div {
        let selected = self.pin.unwrap_or(if i == 7 { 31 } else { 20 });
        let g = self.green();
        let mut pcb = col()
            .flex_none()
            .items_center()
            .bg(rgb(0x0b3026))
            .rounded(px(9.))
            .w(px(234.))
            .py(px(7.));
        pcb = pcb.child(mono(" USB ", 11., BG).bg(rgb(SUB)).rounded(px(2.)));
        for left in 1..=20 {
            let mut pins = row().w_full().justify_between().px(px(5.));
            for number in [left, 41 - left] {
                let active = number == selected;
                let c = if active {
                    BG
                } else if role(i, number).is_some() {
                    g
                } else {
                    0x95b7a9
                };
                let value = if number <= 20 {
                    format!("{number:02}  {}", PINS[number - 1])
                } else {
                    format!("{}  {number:02}", PINS[number - 1])
                };
                let name = row()
                    .px(px(5.))
                    .w(px(106.))
                    .h(px(19.))
                    .rounded(px(3.))
                    .when(number > 20, |s| s.justify_end())
                    .when(active, |s| s.bg(rgb(g)))
                    .child(mono(value, 12., c));
                pins = pins
                    .child(tap(("pin", number), name, Pin(number), cx).hover(|v| v.opacity(0.68)));
            }
            pcb = pcb.child(pins);
        }
        let text = role(i, selected).unwrap_or(match selected {
            3 | 8 | 13 | 18 | 23 | 28 | 33 | 38 => "参考地。先查原理图再决定回流路径。",
            30 => "复位控制。此项目保持原有连接。",
            35..=40 => "供电或参考相关引脚。不要当作普通 GPIO，先核对手册。",
            _ => "本示例未分配此引脚。确认复用功能和额定电压后再设计连接。",
        });
        let side=col().flex_1().min_w_0().gap(px(13.))
            .child(bold("Pico 引脚图",17.,INK))
            .child(label("原版 RP2040 · 元件面朝上，USB 在上方。点按任一引脚，查看本项目的连接。高亮色表示项目用到的引脚。",14.,SUB).line_height(px(23.)))
            .child(mono(format!("PIN {selected:02}   /   {}",PINS[selected-1]),16.,g))
            .child(self.para(text)).child(rule())
            .when(i==7, |s|s.child(bold("无动力台架 · 物理 9 至 12 脚保持断开，不接驱动板、动力电源或电机。",14.,WARN)))
            .child(label("断电后改线。接线前对照实物与官方图纸。GPIO 不可直接接电机或 5 V 信号。",14.,GOLD).line_height(px(22.)))
            .child(row().child(btn("pinref","官方引脚图","open",Link("https://pip-assets.raspberrypi.com/categories/610-raspberry-pi-pico/documents/RP-008309-DS-1-Pico-R3-A4-Pinout.pdf"),cx)));
        pad().child(row().items_start().gap(px(22.)).child(pcb).child(side))
    }
}

#[::core::prelude::v1::test]
fn pins_match_headers() {
    for (n, label) in [
        (20, "GP15"),
        (31, "GP26"),
        (33, "AGND"),
        (9, "GP6"),
        (36, "3V3 OUT"),
        (40, "VBUS"),
    ] {
        assert_eq!(PINS[n - 1], label);
    }
    for i in 5..=7 {
        assert!(role(i, 40).is_none());
        assert!(role(i, 31).is_some());
    }
}
