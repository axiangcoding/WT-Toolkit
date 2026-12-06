# WT-Toolkit | 战雷工具箱

[![Dependabot 更新](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/dependabot/dependabot-updates) [![CI](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/lint.yml/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/lint.yml) [![发布](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/release.yml/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/release.yml)

选择语言: [English](README.md) | 简体中文

## 简介

这是一个为《战争雷霆》玩家设计的工具箱，提供一些有用的功能，帮助他们更好地管理游戏。

> [!warning]
> 本项目仍在开发中，一些功能可能无法正常工作。请报告您遇到的任何问题。

## 功能

- [x] 用户自定义皮肤管理
- [x] 用户自定义瞄准镜管理
- [x] 为 [wt_ext_cli](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli) 提供 GUI 支持（需要 wt_ext_cli v0.6.6 或更高版本）
- [x] 多语言支持（English / 简体中文）
- [x] 应用内更新

## 安装

您可以从[发布页面](https://github.com/axiangcoding/WT-Toolkit/releases)下载最新版本的工具箱进行安装。

## 使用

**文档仍在编写中。**

“解包工具”页面封装了外部的 `wt_ext_cli` 可执行文件。请从 [wt_ext_cli 发布页面](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli/releases)下载它，然后在“设置”中选择包含该可执行文件的文件夹。

## 开发

前置条件：Node.js >= 22.12、Rust >= 1.94、Yarn 1（通过 Corepack），以及对应平台的 [Tauri 前置依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
yarn install      # 安装前端依赖
yarn tauri dev    # 以开发模式运行应用
yarn verify       # 类型检查、代码风格、单元测试、cargo fmt / clippy / test
yarn tauri build  # 生产构建
```

面向 AI 编程代理（以及贡献者）的指南位于 [AGENTS.md](AGENTS.md)，更详细的文档位于 [docs/agents](docs/agents)。

## 贡献

**文档仍在编写中。**

## 许可证

本项目基于 GPL-3.0 许可证 - 详情请参见 [LICENSE](LICENSE) 文件。
