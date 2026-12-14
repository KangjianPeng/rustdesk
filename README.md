<p align="center">
  <img src="res/logo-header.svg" alt="RustDesk - Your remote desktop"><br>
  <a href="#changes-from-upstream">Changes from upstream</a> •
  <a href="#build-from-source">Build</a> •
  <a href="#how-to-build-with-docker">Docker</a> •
  <a href="#file-structure">Structure</a><br>
  <a href="docs/README-ZH.md">中文（本分支）</a> |
  <a href="https://github.com/rustdesk/rustdesk#readme">Other languages (upstream)</a>
</p>

> [!Caution]
> **Misuse Disclaimer:** <br>
> The developers of RustDesk do not condone or support any unethical or illegal use of this software. Misuse, such as unauthorized access, control or invasion of privacy, is strictly against our guidelines. The authors are not responsible for any misuse of the application.


A fork of [RustDesk](https://github.com/rustdesk/rustdesk), a remote desktop client
written in Rust. This branch replaces the client UI and changes how it captures,
encodes, and displays remote video. It still uses RustDesk rendezvous and relay
servers; see the [upstream self-hosting guide](https://rustdesk.com/server) for server setup.
For official clients, see the [upstream releases](https://github.com/rustdesk/rustdesk/releases).
The other translations in `docs/` describe upstream, not this branch's build.

## Changes from Upstream

Comparison baseline: upstream RustDesk commit [`40e3672a9`](https://github.com/rustdesk/rustdesk/commit/40e3672a9d4d33d6db1b55bdb251a392c9085cfa), merged into `dioxus-ui`.

- **Dioxus UI:** Desktop and Android use [Dioxus](https://dioxuslabs.com/) with [rust-ui/ui](https://github.com/rust-ui/ui) controls. The Flutter and Sciter frontends are removed. This branch does not ship an iOS app or browser client, and the Dioxus UI is not at feature parity with upstream (for example, account sign-in is not implemented).
- **Video presentation:** Linux displays remote frames on a GTK GLArea/OpenGL surface under the WebView instead of sending decoded pixels through the WebView bridge. Windows and macOS use a binary protocol and WebGL canvas. On Linux, AV1 software decoding can use dav1d.
- **Codec diagnostics and latency:** The [vendored FFmpeg backend](third_party/hwcodec-vendor/) probes H.264/H.265 hardware paths, including VA-API and NVIDIA backends on Linux. **Settings > Codec** reports available encoders and decoders and runs a 1080p throughput test. A passing test is local and does not mean a session uses that backend. On Linux, the HEVC VA-API probe uses CQP to match the session encoder. The branch also reduces audio buffering and video acknowledgement waits.
- **Wayland capture:** Linux builds enable `drm` and `drm-wake` by default. The installed service uses DRM/KMS via `libdrmtap` for incoming Wayland sessions; there is **no PipeWire/portal video fallback** if DRM/KMS is unavailable. X11 keeps its separate capture path. `libxdo` is loaded at runtime when needed for X11 input.
- **Build and packaging:** Linux uses system media libraries rather than requiring vcpkg. A separate [installer workflow](.github/workflows/build-installers.yml) packages the Dioxus client for desktop and Android.

## Downloads

Find branch installers under [Releases](https://github.com/KangjianPeng/rustdesk/releases) or in a successful [Build installers run](https://github.com/KangjianPeng/rustdesk/actions/workflows/build-installers.yml?query=branch%3Adioxus-ui). The workflow builds:

- Linux x86_64 (`.deb`)
- Windows x86_64 (`-install.exe`)
- macOS Apple Silicon (`.dmg`)
- Android arm64 (`.apk`, Android 9 / API 28 or later)

Successful builds of tags matching `nightly-*` are published as prereleases. Normal branch builds upload Actions artifacts.

## Build from Source

Use Rust 1.98 or later (see [`Cargo.toml`](Cargo.toml)), Git, and a C/C++ toolchain. Clone this branch, including its `hbb_common` submodule:

```sh
git clone --branch dioxus-ui --recurse-submodules https://github.com/KangjianPeng/rustdesk.git
cd rustdesk
```

In an existing checkout, run `git submodule update --init --recursive` after switching to `dioxus-ui`.

### Linux

On Ubuntu 24.04 or Debian 13, install the development packages for GTK 3,
WebKitGTK 4.1, dav1d (at least 1.3), FFmpeg, and the other system libraries:

```sh
sudo apt install -y build-essential git curl cmake pkg-config clang libclang-dev \
    libgtk-3-dev libwebkit2gtk-4.1-dev libdbus-1-dev libfontconfig-dev libunwind-dev \
    libdav1d-dev libvpx-dev libyuv-dev libopus-dev libaom-dev \
    libavcodec-dev libavformat-dev libavutil-dev libva-dev libvdpau-dev \
    libxcb-randr0-dev libxfixes-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libasound2-dev libpulse-dev libssl-dev libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
cargo run --locked --bin rustdesk
```

`libyuv-dev` does not need to provide a `.pc` file. For X11 input, install the runtime `libxdo` package (such as `libxdo3`). For other distributions, install the equivalent development packages. Hardware acceleration also needs a compatible GPU driver at runtime.

To build the Debian package, which fetches and bundles the pinned `libdrmtap` library and installs the RustDesk service:

```sh
sudo apt install -y python3 dpkg-dev meson ninja-build libcap-dev libdrm-dev \
    libegl-dev libgles2-mesa-dev libseccomp-dev
python3 build.py --no-default-features --hwcodec
```

`cargo run` builds and launches the client; it does not install the service or the capture library. Use an installed package to test incoming Wayland sessions.

### Windows, macOS, and Android

Follow the matching job in [Build installers](.github/workflows/build-installers.yml) for the native dependencies, Cargo features, and packaging commands. These jobs set `VCPKG_ROOT` and install dependencies using the [CI vcpkg manifest](.github/vcpkg-build/vcpkg.json). Desktop uses WebView2 on Windows and WKWebView on macOS. Android uses the Dioxus CLI with the Android SDK, NDK, and JDK; it does not use Flutter or Flutter Rust Bridge.

### UI Development

`assets/styles/tailwind.css` is checked in. After changing UI classes, rebuild it with `npm ci` and `npm run build:css`. The Tailwind script includes classes from the pinned rust-ui checkout. Use `npm run watch:css` alongside the Dioxus CLI during development:

```sh
cargo install dioxus-cli --version 0.7.10 --locked
dx serve --platform desktop --renderer webview --bin rustdesk
```

On Linux, if the watcher reports `Too many open files`, check `/proc/sys/fs/inotify/max_user_instances`. Editors and other applications share this per-user limit. If it is exhausted, close unused watchers or apply the repository's [optional inotify settings](res/60-rustdesk-dev-inotify.conf):

```sh
sudo install -m 644 res/60-rustdesk-dev-inotify.conf /etc/sysctl.d/60-rustdesk-dev-inotify.conf
sudo sysctl -p /etc/sysctl.d/60-rustdesk-dev-inotify.conf
```

## How to Build with Docker

From the root of the branch checkout, build the Debian-based image and run Cargo inside it:

```sh
docker build -t rustdesk-builder .
docker run --rm -it \
    -v "$PWD:/home/user/rustdesk" \
    -v rustdesk-git-cache:/home/user/.cargo/git \
    -v rustdesk-registry-cache:/home/user/.cargo/registry \
    rustdesk-builder --release --bin rustdesk
```

The entrypoint runs `cargo build --locked` with the supplied arguments. The binary is written to `target/release/rustdesk` (or `target/debug/rustdesk` without `--release`). The container runs as root, so build outputs in the mounted checkout may be owned by root. The binary links against the container's system libraries; use a compatible host to run it. This command does not create an installer.

## File Structure

- **[libs/hbb_common](libs/hbb_common)**: shared configuration, transport, and rendezvous types (Git submodule)
- **[libs/base](libs/base)**: client-only protocol types, option keys, file transfer, keyboard, and platform helpers
- **[libs/scrap](libs/scrap)**: screen capture and video codecs
- **[libs/enigo](libs/enigo)**: keyboard and mouse control
- **[libs/clipboard](libs/clipboard)**: clipboard and file copy/paste
- **[src/dioxus_ui/](src/dioxus_ui/)**: native desktop and Android interface
- **[src/server](src/server)** and **[src/client.rs](src/client.rs)**: controlled-side services and client sessions
- **[src/rendezvous_mediator.rs](src/rendezvous_mediator.rs)**: registration and connection setup with [rustdesk-server](https://github.com/rustdesk/rustdesk-server)
- **[src/platform](src/platform)**: platform-specific code
- **[third_party/hwcodec-vendor](third_party/hwcodec-vendor)** and **[src/hwcodec_diagnostics.rs](src/hwcodec_diagnostics.rs)**: hardware codec backend, capability probes, and benchmarks

See the [contribution guide](docs/CONTRIBUTING.md) and the [license](LICENCE) for project information.

