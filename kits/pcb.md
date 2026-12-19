# P07 载板工程包

先打开《逐步实作.md》。程序训练板与 Pico 载板是不同工程。训练板仅演示直线走线，板厚 1.6 mm、焊盘 1.8 mm、练习孔径 1 mm、铜迹 0.3 mm 都是假设。没有核对料号、实物、完整设计规则或板厂要求。不要直接投板。请在 KiCad 中独立创建原理图，然后更新自己的 PCB。

## 单页原理图对照

参考版假设 U1 有 40 个物理端子，D1 的 1 脚为阴极，SW1 为两端常开开关。J1 接带适用 3.3 V 上拉的模块，J2 接外部电位器。先在纸上画出每条网，再对照《载板网络.csv》。没有要求使用某个特定封装库，符号脚号需与本练习一致。

在装有 Python 3 和 KiCad 的电脑上，把单页原理图和配套工程放在可读取的位置。下面命令从工程包目录运行，最后一个文件名请换成自己的原理图路径。若 kicad-cli 未加入 PATH，可使用安装包内的实际命令路径。

```sh
python3 check_nets.py --test
kicad-cli sch export netlist --format kicadxml -o carrier.xml Carrier.kicad_sch
python3 check_nets.py carrier.xml
```

自检使用合成网表。正式对照将每个网络还原成一组“位号.脚号”，忽略网络名字和只有一个端点的网。比如 J1.3 与 U1.6 必须在同组。它不能判定物理尺寸、元件方向、额定值、单独悬空脚的设计意图或未建模的内部联系，不能代替 ERC、DRC 与工程师评审。更改设计时先复制并按新需求修订期望表。

参考 [KiCad 网表命令](https://docs.kicad.org/10.0/en/cli/cli.html)、[原理图编辑器](https://docs.kicad.org/10.0/en/eeschema/eeschema.html)、[中文入门](https://docs.kicad.org/10.0/zh/getting_started_in_kicad/getting_started_in_kicad.html) 和 [官方 Pico 资料](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html)。
