# WT-Toolkit | 战雷工具箱

[![Dependabot Updates](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/dependabot/dependabot-updates) [![CI](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/lint.yml/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/lint.yml) [![Release](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/release.yml/badge.svg)](https://github.com/axiangcoding/WT-Toolkit/actions/workflows/release.yml)

Select language: English | [简体中文](README.zh-CN.md)

## Introduction

This is a toolkit designed for War Thunder players to provide some useful features to help them manage the game better.

> [!warning]
> This project is still under development, and some features may not work properly. Please report any issues you encounter.

## Features

- [x] User customised skin management
- [x] User customised sight management
- [x] GUI support for [wt_ext_cli](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli) (requires wt_ext_cli v0.6.6 or newer)
- [x] Multi-language support (English / 简体中文)
- [x] In-app update

## Installation

You can install the toolkit by downloading the latest release from the [release page](https://github.com/axiangcoding/WT-Toolkit/releases)

## Usage

**Document is still working in progress.**

The "WT Resource Extractor" page wraps the external `wt_ext_cli` binary. Download it from the [wt_ext_cli releases](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli/releases), then select the folder that contains the executable in "Settings".

## Development

Prerequisites: Node.js >= 22.12, Rust >= 1.94, Yarn 1 (through Corepack) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform.

```bash
yarn install      # install frontend dependencies
yarn tauri dev    # run the app in development
yarn verify       # type-check, lint, unit tests, cargo fmt / clippy / test
yarn tauri build  # production build
```

The guide for AI coding agents (and contributors) lives in [AGENTS.md](AGENTS.md), with deeper documentation in [docs/agents](docs/agents).

## Contributing

**Document is still working in progress.**

## License

This project is licensed under the GPL-3.0 License - see the [LICENSE](LICENSE) file for details.
