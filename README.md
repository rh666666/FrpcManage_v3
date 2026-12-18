# FrpcManager v3

FrpcManager v3 是 Windows 上的 frpc 桌面管理器：在一个窗口里管理多份 [frpc](https://github.com/fatedier/frp) 配置，以及由这些配置启动的客户端进程。

## 主要功能

- **配置管理**：表单或 TOML 源码编辑，支持批量导入。
- **运行监控**：多实例独立启停，实时查看彩色日志。
- **桌面体验**：多套主题、系统托盘和快捷键。

## 环境要求

- Windows 10 / 11
- 自行准备 [frpc](https://github.com/fatedier/frp/releases)，配置格式按 frp 0.52+ 的 TOML（`serverAddr`、`[[proxies]]`、`[[visitors]]`）。
- 开发还需 Node.js、[pnpm](https://pnpm.io/)、Rust 和 [Tauri 2 前置依赖](https://v2.tauri.app/start/prerequisites/)。

## 快速开始

1. 安装或解压 frpc，记下 `frpc.exe` 的位置。
2. 打开 FrpcManager v3，在侧栏 **设置** 中选择该可执行文件。
3. 到 **配置管理** 新建或编辑 TOML 配置并保存。
4. 到 **运行监控** 新增实例并启动，在日志区查看输出。

主题和关闭窗口的行为也在 **设置** 中调整。

常用快捷键：`Ctrl+1` 运行监控，`Ctrl+2` 配置管理（焦点在输入框时不生效），`Ctrl+S` 保存当前配置。

配置、设置和实例记录保存在 `%APPDATA%\frpcManagerV3\`（具体位置随系统设置可能不同）。备份或迁移时一并保留该目录；其中的配置可能包含敏感信息，请勿提交到公开仓库。

## 开发

包管理器固定为 pnpm。参与开发前请阅读 [AGENTS.md](AGENTS.md) 的协作约定。

```bash
pnpm install
pnpm tauri dev
```

`pnpm tauri dev` 启动完整桌面应用，开发端口 `1420` 须空闲。

```bash
pnpm build                               # 严格类型检查并构建前端
pnpm tauri build --no-bundle             # 构建 Windows 发布版（不生成安装包）
cd src-tauri && cargo test               # 运行 Rust 测试
```

## 相关项目

[MoonProxy](https://github.com/MoonProxyHQ/moonproxy-desktop) — 跨平台 FRP 桌面客户端（Tauri v2 + Rust），可视化代理规则、实时流量监控、系统托盘常驻。

## 反馈

遇到问题或有改进建议，请到 [GitHub Issues](https://github.com/rh666666/FrpcManage_v3/issues) 反馈。

## 许可证

本项目以 [MIT License](LICENSE) 开源。
