# LHard 的 macOS 依赖补丁

这四个目录是本应用使用的源码子集。根目录通过 [Cargo 的 patch 机制](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html) 指定路径，保留上游包名、版本和许可证。仅支持主程序使用的 Apple Silicon、Metal、runtime_shaders、font-kit 组合。原项目 README 描述的是上游版本。其他平台、上游例程、测试套件及可选后端不在构建范围内。

## 来源和校验

从 crates.io 获取下列原始归档。SHA-256 取自 LHard v0.6.0 的 Cargo.lock，已核对下载内容。补丁版由 LHard 的 Git 版本和源码包校验值标识。第三方许可证见各目录和根目录 THIRD_PARTY_NOTICES.txt。

| 上游包 | 原始归档 SHA-256 | 许可 |
|---|---|---|
| [gpui 0.2.2](https://static.crates.io/crates/gpui/gpui-0.2.2.crate) | `979b45cfa6ec723b6f42330915a1b3769b930d02b2d505f9697f8ca602bee707` | Apache-2.0 |
| [gpui_util 0.2.2](https://static.crates.io/crates/gpui_util/gpui_util-0.2.2.crate) | `68faea25903ae524de9af83990b9aa51bcbc8dd085929ac0aea7fd41905e05c3` | Apache-2.0 |
| [metal 0.29.0](https://static.crates.io/crates/metal/metal-0.29.0.crate) | `7ecfd3296f8c56b7c1f6fbac3c71cefa9d78ce009850c45000015f206dc7fa21` | MIT OR Apache-2.0 |
| [block 0.1.6](https://static.crates.io/crates/block/block-0.1.6.crate) | `0d8c1fef690941d3e7788d328517591fecc684c084084702d6ff1641e993699a` | MIT |

## 改动与适用范围

| 位置 | 原因和变化 | 退出锁文件的停止维护包 |
|---|---|---|
| gpui 的 Cargo.toml、app、gpui.rs、elements/img.rs | 移除未使用的 HTTP 客户端、压缩包下载与 TLS 依赖。远程图像请求返回明确错误。课程和像素资源取自应用，手册与视频由系统浏览器打开 | async-std、pin-utils、rustls-pemfile |
| gpui 的 Cargo.toml、svg_renderer.rs | 图标只含路径，无 SVG 文字。关闭 SVG 的独立字体解析，正文继续由系统字体排印。位图保留 PNG、GIF、WebP、JPEG、BMP、TIFF，去掉 AVIF 等未用格式 | rustybuzz、ttf-parser |
| gpui 的平台配置 | 省略其他桌面平台和 Linux 密钥服务依赖 | zbus_names、zvariant、zvariant_derive |
| gpui 的宏依赖 | stacksafe 从 0.1.4 更新至 1.0.2 | proc-macro-error2 |
| gpui_util | 升级 futures-lite 至 2.x，移除未用的压缩包辅助模块 | instant |
| metal 的宏依赖 | 采用 [RustSec 公告推荐的 pastey](https://rustsec.org/advisories/RUSTSEC-2024-0436.html)，保持宏调用名 | paste |

- block 的 `_NSConcreteStackBlock` 依照 [LLVM BlocksRuntime 声明](https://github.com/llvm/llvm-project/blob/main/compiler-rt/lib/BlocksRuntime/Block_private.h) 使用 32 个指针的外部数组。通过原始地址设置 isa。显式指定 C ABI，并将 [uninhabited_static](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#uninhabited-static) 提升为编译错误。回归测试包含捕获、复制、释放原持有者后调用。MIT 文本按上游声明补入。
- gpui 和 metal 登记旧宏使用的 cfg 名称，保留未知 cfg 检查。没有关闭 Rust 的未来兼容性检查。
- gpui 的 metal_renderer.rs 按需创建路径纹理。单次渲染内清除和解析的四倍多重采样附件在 Apple GPU 上采用 [memoryless](https://developer.apple.com/documentation/metal/mtlstoragemode/memoryless)，其他设备回退到私有存储。供后续采样的纹理保持独立。初始实例缓冲区降至 512 KiB，容量不足仍可增长。metal_atlas.rs 的彩色图集初始边长降到 512，中文单色字形仍为 1024。[CAMetalLayer 的绘制表面池](https://developer.apple.com/documentation/quartzcore/cametallayer/maximumdrawablecount) 上限为两个，避免按需绘制的窗口排队持有第三个全尺寸表面。shaders.metal 只整理缩进。
- 上游各 crate 的清单仅保留本应用构建所需的入口。安装包附带修改说明的地址。应用的 MIT 授权不替代第三方许可。

## 更新流程

先比较上游版本的依赖树。如果原版已能满足要求，删除对应路径覆盖和目录。否则重新核验原始归档、逐文件比较补丁并更新表格。Cargo.lock 不校验本地目录的内容，RustSec 的包版本比对也不会审查本地修改。每次更新要复核差异、运行下面的命令和 [发布回归](../docs/validation.md)。引入网络图片、带文字的 SVG、新图像格式或其他平台前须重新评估相应后端。

```sh
cargo tree --locked --target aarch64-apple-darwin --edges normal
cargo build --release --locked --future-incompat-report
cargo audit --deny warnings
python3 scripts/notices.py
```
