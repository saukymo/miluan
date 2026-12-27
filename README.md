# 奇境手册

《Dota 2》迷乱奇境的非官方桌面助手。按英雄查看对局配装、装备合成、纪念品和强化，模拟齿轮加点，记录 N5 通关与收集进度。图鉴、配装和图标均内置，支持离线使用。

## 下载

- [Windows x64](https://github.com/saukymo/miluan/releases/latest/download/Miluan.exe) · 下载后直接运行，无需另拷数据目录。
- [macOS Apple 芯片](https://github.com/saukymo/miluan/releases/latest/download/Miluan-macOS-arm64.zip) · 解压后将「奇境手册」移到「应用程序」。当前使用本地签名，未经 Apple 公证。

正式版启动时在后台检查 [GitHub Releases](https://github.com/saukymo/miluan/releases/latest)，验证更新签名和文件哈希后自动安装，下次打开生效。点击左上角「奇境手册」可手动检查。使用 `--no-update` 启动可跳过自动检查。

进度保存在本机的 `progress.json`，Windows 位于 `%LOCALAPPDATA%\Miluan`，macOS 位于 `~/Library/Application Support/Miluan`。

## 构建与发布

安装 Rustup 和对应平台的编译工具，运行 `cargo build --release --locked`。macOS 可直接运行 `./macos/install.sh` 打包并安装。

更新 `Cargo.toml` 和 `Cargo.lock` 后推送同版本的 `vX.Y.Z` 标签。[GitHub Actions](https://github.com/saukymo/miluan/actions/workflows/release.yml) 会测试两个平台、打包、用仓库密钥 `MILUAN_UPDATE_KEY` 签署更新清单并发布。在分支上手动运行只测试和打包。

游戏素材归 Valve 及各自权利人所有。资料参考 [迷乱奇境图鉴](https://miluantujian.com/) 和 [Midway Stats](https://midwaystats.com/)。
