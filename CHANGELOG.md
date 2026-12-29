# Changelog

## [2.0.0-alpha.2] - 2026-12-29

### Added
- **Bilibili 风格播放器控制栏与布局**：播放器底部内置清晰度切换（`4K/1080P 高清/720P 清晰/自动`）、悬停倍速浮窗（`0.5x~3.0x`）、画中画（PiP）、桌面宽屏模式，以及桌面端「左播放 + 右选集」双栏布局。
- **桌面端与 Android 端 UI 彻底分离**：Rust 侧提供 `get_platform()` 精确识别，Windows/macOS/Linux 采用左侧 224px 原生侧边栏与宽屏双栏设置，Android 保持移动端底部导航栏。
- **Rust 观看历史与收藏持久化引擎**（`history.json` / `favorites.json`）及 Android TV D-Pad 遥控器空间焦点导航。
- **Android 正式签名 APK 发布**（已配置专属 Release Keystore Secrets，手机/电视可直接安装）。
- 兼容 `{ name, url }` 简写源格式及完整 `/api.php/provide/vod` 路径，全局 `<img>` 裂图自动降级走 Rust 防盗链代理。

### Fixed
- 开启 `withGlobalTauri: true` 彻底修复 Tauri 2 前端调用 Rust 命令提示非客户端的问题。
- 优化 HLS.js 缓冲与 ABR 策略并移除 MSE 冲突节点，消除高码率播放卡顿。
- 强化 Rust 代理 URL 协议校验与 10 MiB 图片上限，清理 8 个未引用历史死 JS 与无效 PWA 残留。

### Changed
- 品牌正式更名为 **LibreTV-App Plus**（全平台窗口、Android 应用名、README 与 Release 产物命名）。

## [2.0.0-alpha.1] - 2026-12-29

### Changed
- Fork 自 `KeyRotate/LibreTV-App` 独立维护，包名迁移至 `com.daylight555.libretv`。
- 彻底去部署化：移除原 Web/Docker/Vercel/Netlify/Nginx/Express 遗留文件及根目录重复前端文件。
- 将 `src-tauri` 从 `tauri 2.0.0-rc.13` 升级至 Tauri 2 正式版，恢复 `tauri-plugin-log`。
- 引入 Rust Workspace，新建独立核心库 `crates/libretv-core`（空壳化 Source Schema v1、并发聚合搜索、复用连接池代理、m3u8 切片过滤基础、本地存储）。
- 修复桌面端默认窗口配置（恢复原生标题栏，取消强制启动最大化）。
- 重写 `.github/workflows/ci.yml` 与 `release.yml`，移除废弃 Actions 与退场 runner。
