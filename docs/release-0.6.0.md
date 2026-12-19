# LHard 0.6.0 · Apple Silicon

本次保留 9 阶段、142 节课、284 道选择题和 9 个综合工程包。重点是改善完整学习档案下的响应、减少重复计算并保护已保存的成果。

- 复习和笔记使用可变行高的按需绘制。Home 和 End 跳到列表两端。
- 机器人与 PI 控制实验复用轨迹采样。首帧数据由 C 控制器生成，在构建时核对。
- 进度写入增加单写入者保护、原子替换和独立损坏备份。旧档仍按课程标识映射。打开工程包只补齐缺失文件。
- 文件导出和系统打开操作移至后台。附第三方声明、回归脚本和本机性能数据。

## 下载

| 文件 | 用途 |
|---|---|
| `LHard-macOS-arm64.zip` | Apple Silicon Mac 应用。解压后将 LHard.app 拖到「应用程序」 |
| `LHard-books.zip` | 九册 Markdown 教材与课程索引 |
| `LHard-projects.zip` | 九个工程包、代码、表格、挑战和验收记录 |
| `LHard-source.zip` | 构建代码、原始教材、生成数据、脚本及许可 |
| `SHA256SUMS` | 上述四个 ZIP 的 SHA-256。单独下载应用时在同一目录运行 `shasum -a 256 LHard-macOS-arm64.zip` 对照 |

本版本为本地 ad hoc 签名，未使用 Developer ID，未经过 Apple 公证。macOS 可能阻止直接打开。可按 [README](https://github.com/AuraStill/LHard/blob/v0.6.0/README.md) 从可信源码构建。升级前请备份 `~/Library/Application Support/LHard`。请不要用旧版本回写新版进度。

[验证记录](https://github.com/AuraStill/LHard/blob/v0.6.0/docs/validation.md) · [设计说明](https://github.com/AuraStill/LHard/blob/v0.6.0/docs/architecture.md) · [MIT 许可](https://github.com/AuraStill/LHard/blob/v0.6.0/LICENSE)

窗口回放使用测试档案。硬件示例用于学习和仿真，未完成实际制板、通电、实车或工业认证。
