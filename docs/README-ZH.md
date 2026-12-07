# RustDesk Dioxus 分支

[English](../README.md) | [贡献指南](CONTRIBUTING-ZH.md)

这是 [RustDesk](https://github.com/rustdesk/rustdesk) 的 `dioxus-ui` 分支，主要改动是客户端界面、Linux 屏幕采集和音视频链路。服务端仍使用 RustDesk 的注册和中继服务，[自建服务端](https://rustdesk.com/server)的说明请参考上游文档。

> 仅在获得授权的设备上使用远程访问和控制功能。

## 相对于上游的改动

对比基线为本分支已合入的上游提交 [`40e3672a9`](https://github.com/rustdesk/rustdesk/commit/40e3672a9d4d33d6db1b55bdb251a392c9085cfa)。

- **界面：** 桌面端和 Android 改用 Dioxus 与 rust-ui，移除了 Flutter 和 Sciter。当前不提供 iOS 或浏览器客户端，Dioxus 也尚未覆盖全部上游功能，例如账号登录。
- **画面渲染：** Linux 使用 WebView 下方的 GTK GLArea/OpenGL 视频层显示远程画面，解码后的像素不经过 WebView 桥接。Windows 和 macOS 使用二进制协议向 WebGL 画布传帧。Linux 可用 dav1d 进行 AV1 软件解码。
- **编解码和延迟：** 仓库内的 [FFmpeg 硬件编解码后端](../third_party/hwcodec-vendor/)探测可用的 H.264/H.265 硬件路径，包括 Linux 上的 VA-API 和 NVIDIA 后端。“设置 → 编解码”可查看本机能力并运行 1080p 吞吐量测试。测试结果不代表某条连接实际使用了该后端。Linux 上的 HEVC VA-API 探测使用与会话编码器相同的 CQP 模式。分支还减少了音频缓冲和视频确认等待。
- **Wayland 被控端：** 默认启用 `drm` 和 `drm-wake`，由安装后的系统服务通过 `libdrmtap` 进行 DRM/KMS 屏幕采集。DRM/KMS 不可用时不会回退到 PipeWire/portal 视频采集。X11 保留独立采集路径，所需的 `libxdo` 在运行时加载。
- **构建与打包：** Linux 默认链接系统媒体库，不要求 vcpkg。[安装包工作流](../.github/workflows/build-installers.yml)独立构建桌面端和 Android。

## 下载安装

到本 fork 的 [Releases](https://github.com/KangjianPeng/rustdesk/releases) 或成功的 [Build installers 构建记录](https://github.com/KangjianPeng/rustdesk/actions/workflows/build-installers.yml?query=branch%3Adioxus-ui)查找安装包。工作流构建 Linux x86_64 `.deb`、Windows x86_64 安装 `.exe`、macOS Apple Silicon `.dmg` 和 Android arm64 `.apk`（Android 9 / API 28 起）。`nightly-*` 标签构建成功后发布为预发行版；普通分支构建仅上传 Actions 产物。

[上游官方安装包](https://github.com/rustdesk/rustdesk/releases)不包含本分支的修改。`docs/` 中的其他语言 README 是上游文档，不适用于本分支的构建。

## 从源码构建

准备 Rust 1.98 或更高版本，并按[根 README 的 Linux 依赖清单](../README.md#linux)安装系统开发包。克隆本分支并运行：

```sh
git clone --branch dioxus-ui --recurse-submodules https://github.com/KangjianPeng/rustdesk.git
cd rustdesk
cargo run --locked --bin rustdesk
```

`cargo run` 只编译并启动客户端，不安装系统服务或 `libdrmtap`。要测试 Wayland 被控端，请按[打包说明](../README.md#linux)构建并安装 `.deb`，或使用该分支的现成安装包。

- **Windows、macOS 和 Android**：按[对应的安装包工作流](../.github/workflows/build-installers.yml)准备原生依赖和工具链。
- **界面开发**：参见 [Dioxus CLI 和 Tailwind CSS](../README.md#ui-development)。
- **Docker**：参见[容器构建](../README.md#how-to-build-with-docker)，该方法生成 Linux 可执行文件，不生成安装包。
- **代码结构**：参见[根 README 的目录说明](../README.md#file-structure)。
