# Changelog

## [Unreleased]

### Changed
- 品牌更名为 **LibreTV-App Plus**（桌面端 `productName`/窗口标题、Android `app_name`、前端页面标题、README 与 Release 产物命名），与上游原版仓库明确区分。

## [2.0.0-alpha.1] - 2026-12-29

### Changed
- Fork 自 `KeyRotate/LibreTV-App` 独立维护，包名迁移至 `com.daylight555.libretv`。
- 彻底去部署化：移除原 Web/Docker/Vercel/Netlify/Nginx/Express 遗留文件及根目录重复前端文件。
- 将 `src-tauri` 从 `tauri 2.0.0-rc.13` 升级至 Tauri 2 正式版，恢复 `tauri-plugin-log`。
- 引入 Rust Workspace，新建独立核心库 `crates/libretv-core`（空壳化 Source Schema v1、并发聚合搜索、复用连接池代理、m3u8 切片过滤基础、本地存储）。
- 修复桌面端默认窗口配置（恢复原生标题栏，取消强制启动最大化）。
- 重写 `.github/workflows/ci.yml` 与 `release.yml`，移除废弃 Actions 与退场 runner。
