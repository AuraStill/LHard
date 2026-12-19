# LHard 0.7.0 · Apple Silicon

本版继续提供 142 节课、284 道选择题、88 个课内参数实验和九套综合工程。将新旧应用导出的文件按讲义和作品记录的版本后缀配对，104 个文件的内容逐字节一致。

- 同一份 RustSec 公告库复查，锁文件从 612 个包降到 347 个，11 条停止维护提示全部消除。修正 Objective-C block 的外部声明，Rust 未来兼容性报告为零。
- 教材分行移到构建阶段，减少启动时的重复扫描。Metal 按需分配路径纹理，保留四倍抗锯齿、中文排版和小车轨迹采样。
- PCB 布线台的 TP− 标签移至焊盘下方，避免遮挡地线。独立计算会提示残缺的数字，核对后退格只删一位。重复点击保存不会重复写入同一条观察。
- 写入进度失败会持续提示。遇到字段类型已变化的未来版本档案也会保留原件，暂停写入。

## 下载与升级

| 文件 | 用途 |
|---|---|
| [LHard-macOS-arm64.zip](https://github.com/AuraStill/LHard/releases/download/v0.7.0/LHard-macOS-arm64.zip) | Apple Silicon 应用，内含全部课程和工程模板 |
| LHard-books.zip | 九册离线讲义 |
| LHard-projects.zip | 九套独立工程包 |
| LHard-source.zip | 包含四个本地依赖补丁的源码 |
| SHA256SUMS | 四个 ZIP 的 SHA-256 校验值 |

升级前退出旧版，保留 `~/Library/Application Support/LHard`。解压后将 LHard.app 放入应用程序目录。重新打开工程包会补充 0.7 讲义和作品记录，旧文件继续保留。

应用使用本机 ad hoc 签名，未使用 Developer ID，未经 Apple 公证。macOS 可能限制从网络下载的应用。可按 [构建说明](https://github.com/AuraStill/LHard/blob/v0.7.0/README.md) 从已核验的源码构建。

[回归与性能记录](https://github.com/AuraStill/LHard/blob/v0.7.0/docs/validation.md) · [依赖修改与原始校验值](https://github.com/AuraStill/LHard/blob/v0.7.0/vendor/README.md) · [MIT 许可](https://github.com/AuraStill/LHard/blob/v0.7.0/LICENSE)
