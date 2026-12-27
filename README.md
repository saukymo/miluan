# 奇境手册

《Dota 2》迷乱奇境的非官方桌面助手。按英雄查看对局配装、装备合成、纪念品和强化，模拟齿轮加点，记录 N5 通关与收集进度。图鉴、配装和图标均内置，支持离线使用。

![奇境手册中的电炎绝手配装、装备合成清单和英雄 N5 通关进度](docs/snapfire.png)

## 下载

- [Windows x64](https://github.com/saukymo/miluan/releases/latest/download/Miluan.exe) · 下载后直接运行，无需另拷数据目录。
- [macOS Apple 芯片](https://github.com/saukymo/miluan/releases/latest/download/Miluan-macOS-arm64.zip) · 解压后将「奇境手册」移到「应用程序」。当前使用本地签名，未经 Apple 公证。

### 首次打开

确认文件来自本仓库的 [Releases](https://github.com/saukymo/miluan/releases)，且系统只提示无法验证发布者时，可按以下步骤打开。

- **Windows** · 在 SmartScreen 提示中选择「更多信息」→「仍要运行」。
- **macOS** · 先双击应用，再到「系统设置」→「隐私与安全性」→「仍要打开」，按提示确认。

如果系统报告恶意软件或文件损坏，请停止运行。

## 更新与存档

点击左侧栏底部的「检查更新」可手动检查并安装新版。正式版启动时也会在后台检查 [GitHub Releases](https://github.com/saukymo/miluan/releases/latest)，验证更新签名和文件哈希后自动安装，下次打开生效。使用 `--no-update` 启动可跳过自动检查。

进度保存在本机的 `progress.json`，Windows 位于 `%LOCALAPPDATA%\Miluan`，macOS 位于 `~/Library/Application Support/Miluan`。

## 构建与发布

安装 Rustup 和对应平台的编译工具，运行 `cargo build --release --locked`。macOS 可直接运行 `./macos/install.sh` 打包并安装。

更新 `Cargo.toml` 和 `Cargo.lock` 后推送同版本的 `vX.Y.Z` 标签。[GitHub Actions](https://github.com/saukymo/miluan/actions/workflows/release.yml) 会测试两个平台、打包、用仓库密钥 `MILUAN_UPDATE_KEY` 签署更新清单并发布。在分支上手动运行只测试和打包。
