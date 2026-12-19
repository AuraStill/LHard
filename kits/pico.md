# P06 裸板与采集实验

本版本为原版非无线 Raspberry Pi Pico。先在[官方指南](https://datasheets.raspberrypi.com/pico/getting-started-with-pico.pdf)中完成 Pico SDK 和子模块、ARM 嵌入式工具链、CMake 等依赖准备。使用包含 TinyUSB 的 SDK。检查 PICO_SDK_PATH 已指向实际 SDK 根目录。旧工程包里的 CMakeLists.txt 不会被覆盖，这里显式使用新版独立构建入口。

```sh
test -f "$PICO_SDK_PATH/external/pico_sdk_import.cmake"
arm-none-eabi-gcc --version
cmake --version
cmake -S v2 -B build-v2 -DPICO_BOARD=pico
cmake --build build-v2
ls build-v2/*.uf2
```

断开一切外设、确认没有需要保留的板载程序后，按住 BOOTSEL 再接 USB，识别出对应的 RPI-RP2 卷后松开，先只复制 blink_base.uf2。复制会改写板上程序。确认裸板闪灯后按《逐步实作》分段接线，再下载 sampler.uf2。采集程序默认不校验传感器是否已接入。ADC 悬空读数没有测量意义。

在终端中比较接入前后的 `ls /dev/cu.*`，只选择新识别的 Pico USB 串口。在串口终端中启用文本日志，使用与 samples.csv 相同的三列格式。若终端有收包时间戳功能，另存一份带主机时间的日志，先将附加列去掉再给 replay.rs 输入。不要混用两台设备的时间原点。

| 现象 | 先验证 | 下一步 |
|---|---|---|
| 找不到 SDK | 检查第一条命令退出码与目录 | 确认 SDK 根目录和子模块，使用新的构建目录 |
| 有灯无串口 | 区分 blink 与 sampler 两个目标 | 查 TinyUSB、USB 数据线和终端占用 |
| 读数无法覆盖全程 | 比较滑端对 AGND 电压 | 断电核对滑端、参考地和通道选择 |
| 到达间隔不均匀 | 比较板端时间差和主机到达时间差 | 先回放同一数据，再查缓冲与调度 |
