<div align="center">

# LibreTV-App Plus

### 用 Rust 重写核心的跨平台纯客户端 —— 全平台直装、零部署、数据只留在本机

[![Stars](https://img.shields.io/github/stars/daylight555/LibreTV-App?style=flat-square&label=Stars&color=40dec2)](https://github.com/daylight555/LibreTV-App/stargazers)
[![Forks](https://img.shields.io/github/forks/daylight555/LibreTV-App?style=flat-square&label=Forks&color=40dec2)](https://github.com/daylight555/LibreTV-App/network/members)
[![Release](https://img.shields.io/github/v/release/daylight555/LibreTV-App?include_prereleases&style=flat-square&label=Release&color=40dec2)](https://github.com/daylight555/LibreTV-App/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/daylight555/LibreTV-App/ci.yml?style=flat-square&label=CI)](https://github.com/daylight555/LibreTV-App/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Core-Rust%20Rewritten-dea584?style=flat-square&logo=rust&logoColor=black)](crates/libretv-core)
[![Tauri](https://img.shields.io/badge/Shell-Tauri%202-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Platforms](https://img.shields.io/badge/Platforms-Win%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-0078d4?style=flat-square)](https://github.com/daylight555/LibreTV-App/releases)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue?style=flat-square)](LICENSE)

[**下载 Windows 版（EXE · 3.3 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_x64-setup.exe) · [**下载 macOS Apple Silicon（DMG · 4.6 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_aarch64.dmg) · [**下载 macOS Intel（DMG · 4.7 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_x64.dmg) · [**下载 Android 正式签名版（APK · 26.5 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App-Plus_v2.0.0-alpha.2_app-universal-release.apk) · [**下载 Linux（DEB · 4.8 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_amd64.deb)

[全部历史版本 (Releases)](https://github.com/daylight555/LibreTV-App/releases) · [更新日志](CHANGELOG.md) · [问题反馈](https://github.com/daylight555/LibreTV-App/issues)

</div>

---

## 这是什么

**LibreTV-App Plus** 是基于 [KeyRotate/LibreTV-App](https://github.com/KeyRotate/LibreTV-App)（上游源自 [bestZwei/LibreTV](https://github.com/bestZwei/LibreTV)）**深度重构并长期维护的纯客户端版本**。

与需要自行搭建 Docker / Node.js 服务的网页版，或动辄上百 MB 的 Electron 封装不同，本项目将核心业务全面用 **Rust 重写** 为独立引擎 **`libretv-core`**，配合 **Tauri 2** 轻量壳层，真正做到：

- **Rust 原生核心重写**：数据源注册表、远程订阅拉取、多源并发聚合搜索、一键并发测速、连接池 HTTP/图床防盗链代理、m3u8 切片过滤与本地原子存储，全部由纯 Rust 驱动——启动更快、内存更低、类型安全且可独立单测。
- **全平台直装免部署**：支持 **Windows、macOS（Apple Silicon & Intel）、Linux、Android 手机/平板** 及持续适配中的 **Android TV**，无需 Node.js、Docker 或任何自建后端。
- **纯空壳、隐私优先**：默认**不内置任何第三方影视源**，所有片源配置与记录**全部保存在你的本机设备**——无账号、无遥测、无广告、无 Web 密码弹窗干扰。

---

## 和原版有什么不同

| 对比维度 | 本项目（Rust + Tauri 2） | 原版 Web LibreTV / 停更旧版客户端 |
| --- | --- | --- |
| **核心架构** | **纯 Rust 重写核心引擎 (`crates/libretv-core`)**，解耦 UI 与业务 | JS 前端拼接请求 + 散落代理脚本 / 硬编码 Rust 源 |
| **部署方式** | **纯 APP 直装免部署**，彻底剥离 Docker / Vercel / Express 遗留代码 | 需自建 Docker / Serverless，或仓库混杂服务端代码 |
| **全平台与体积** | Tauri 2 正式版轻量打包，覆盖 Win / macOS / Linux / Android / TV | 旧版停留在 `tauri 2.0.0-rc.13`，CI 依赖已废弃 |
| **数据源模式** | **空壳化（Source Schema v1）**：支持远程订阅 URL、JSON 导入/导出、一键并发测速 | 内置写死源，失效后难以修改 |
| **图床与代理** | Rust 连接池复用代理 + 自动 Referer 注入（解决豆瓣封面防盗链） | 单次重建客户端，移动端封面易裂图 |
| **桌面窗口体验** | 原生系统标题栏与合理默认尺寸，告别启动强制全屏卡死 | 写死无边框 + 启动强制最大化 |

---

## 快速上手

1. 直接下载对应平台最新安装包（当前版本 **`v2.0.0-alpha.2`**）：
   - **Windows**：[**下载 `.exe` 安装包（3.3 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_x64-setup.exe) 直接安装。
   - **macOS**：[**Apple Silicon `.dmg`（4.6 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_aarch64.dmg) / [**Intel `.dmg`（4.7 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_x64.dmg) 拖入应用程序；若首次打开提示“无法验证开发者”，在终端执行 `xattr -cr "/Applications/LibreTV-App Plus.app"`。
   - **Android（手机 / 平板 / TV）**：[**下载正式签名 `.apk`（26.5 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App-Plus_v2.0.0-alpha.2_app-universal-release.apk) 直接安装。
   - **Linux**：[**下载 `.deb`（4.8 MB）**](https://github.com/daylight555/LibreTV-App/releases/download/v2.0.0-alpha.2/LibreTV-App.Plus_2.0.0-alpha.2_amd64.deb) 或前往 [Releases](https://github.com/daylight555/LibreTV-App/releases/tag/v2.0.0-alpha.2) 下载 `.AppImage`。
2. 首次打开应用为空壳状态，进入 **「设置 → 数据源设置（Rust 空壳引擎）」**：
   - 粘贴你的远程订阅 JSON 地址点击 **「拉取订阅」**，或点击 **「导入源 JSON」** 导入本地配置。
   - 点击 **「一键测速」** 查看各数据源延迟与可用状态。
3. 返回搜索页，即可通过 Rust 并发引擎聚合检索并播放。

### 数据源 JSON 格式（Source Schema v1）

```json
{
  "schema_version": 1,
  "name": "My Sources",
  "sources": [
    {
      "id": "demo-cms",
      "name": "示例资源站",
      "api_url": "https://example.com",
      "api_type": "json",
      "enabled": true,
      "group": "默认分组",
      "timeout_secs": 20
    }
  ]
}
```

> 同样兼容直接导入 `sources` 对应的 JSON 数组。

---

## 常见问题

**Q：需要账号、密码或自己搭服务器吗？**
不需要。本应用是完全运行在本地设备上的纯客户端，已移除原 Web 部署版的环境变量密码门禁，所有配置仅保存在你的本机。

**Q：为什么打开后搜索没有内容？**
本项目采用**空壳化设计**，默认不内置任何第三方影视源。请先在「设置」中导入你自己的 JSON 源配置或拉取远程订阅链接。

**Q：为什么用 Rust 重写核心，而不是纯 JS 或 Electron？**
一方面彻底摆脱 Electron 的大体积和高内存占用；另一方面，将并发搜索、源测速、防盗链代理、m3u8 过滤与本地存储沉入独立的 `crates/libretv-core` 后，核心引擎性能高、稳定性强、自带离线集成测试，且未来可无缝复用到任何 UI 壳层。

**Q：播放时遇到源站自带广告怎么办？**
本应用自身绝不投放任何广告。部分第三方片源流中会插入广告切片，建议在「一键测速」后切换更干净的数据源（Rust 侧 m3u8 切片过滤能力也在持续增强中）。

---

## 参与共建

欢迎任何形式的贡献 ⭐

- **点个 Star** —— 让更多人看到这个基于 Rust + Tauri 2 重构的跨平台版本。
- **报 Issue** —— 欢迎反馈各平台（尤其是 macOS、Linux、Android 手机与 Android TV）的真机问题。
- **提 PR** —— 欢迎一起完善 `libretv-core`（如更强的 m3u8 去广告、SQLite 历史记录）、播放器体验和 TV 遥控器适配。

---

## 从源码构建

### 环境要求

- **Rust**（stable 1.77.2+；Windows 需安装 Visual Studio C++ Build Tools）
- **Node.js**（20 / 22 LTS）
- **Linux 额外依赖**：`libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`
- **Android 额外依赖**：JDK 17、Android SDK & NDK

### 常用命令

```bash
# 安装前端工具依赖（Tauri CLI / Tailwind）
npm install

# 运行 Rust 核心单元测试 + 本地 Mock CMS 端到端集成测试
cargo test -p libretv-core --all-targets

# 运行 Workspace 静态检查
cargo clippy --workspace --all-targets -- -D warnings

# 启动桌面端开发模式
npm run dev

# 打包当前平台桌面客户端
npm run build

# 打包 Android APK
npm run android:build
```

> 全平台正式安装包与签名 APK 均由 [GitHub Actions](.github/workflows/release.yml) 在推送 `v*` 标签时自动构建发布，签名密钥不进入代码仓库。

---

## 上游与许可

本项目为独立维护的衍生重构版本，完整保留上游项目与原作者的署名及贡献：

- 直接 Fork 自：[KeyRotate/LibreTV-App](https://github.com/KeyRotate/LibreTV-App)（原上游：[bestZwei/LibreTV](https://github.com/bestZwei/LibreTV)）
- 本仓库核心演进：纯 APP 去部署化瘦身、**Rust 核心库 `crates/libretv-core` 重写**、Tauri 2 正式版升级、空壳化数据源与并发测速、图床防盗链代理、现代化全平台 CI/CD。

本项目遵循 **[Apache-2.0](LICENSE)** 开源协议。

## 项目性质

本项目完全出于个人兴趣与技术实践而维护：免费、开源、无广告、无任何商业化收费，也不收集任何用户数据。

> 本软件仅提供本地客户端与通用播放工具能力，**不制作、不托管、不内置任何影视内容**。请仅使用合法合规且您有权访问的数据源。
