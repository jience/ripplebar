# Contributing to RippleBar · 参与涟漪岛

You can help by reproducing a bug, testing a second monitor, improving a translation, or sending a patch. English and Simplified Chinese are both welcome.

欢迎用简体中文或英文参与。复现问题、测试双屏、改进翻译和提交代码都对项目有帮助。

## Start here · 从这里开始

- [Report a bug · 反馈问题](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml) — include what you did, what happened, and whether you can repeat it. 请说明具体操作、实际结果和复现频率。
- [Suggest a feature · 提出建议](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) — describe the task you want to finish. 请先说明想解决的实际问题。
- [Report a security concern privately · 私下反馈安全问题](SECURITY.md) — keep vulnerability details out of public reports. 请勿公开漏洞细节。

Check the [roadmap](ROADMAP.md) and existing issues before starting a larger change. For a small fix, a focused pull request is welcome.

较大的改动建议先看[路线图](ROADMAP.md)和已有 Issue，避免重复工作。小修复可以直接提 PR。

## Run from source · 本地运行

Use Ubuntu 24.04, GNOME Shell 46 on Wayland and Rust 1.85+ with Cargo, rustfmt and Clippy. GJS and Node.js are used for extension tests. Run the commands below in a clone of your fork.

建议使用 Ubuntu 24.04、GNOME Shell 46、Wayland 和 Rust 1.85 以上的工具链。扩展测试还需要 GJS 和 Node.js。在自己的 Fork 副本中执行下列命令。

```bash
git switch -c fix/clock-hover
cargo run --release --locked --offline -- --standalone-demo
```

The standalone window uses sample media. To test the real clock, install the extension and use `target/release/island --demo`. See the [English guide](docs/guide.md) or [中文指南](docs/guide.zh-CN.md). Stop the demo with `target/release/island --end-demo`.

独立窗口使用示例数据。检查时钟定位、日历点击和跨屏拖放时，需要启用扩展并在真实 GNOME 会话中测试。修改扩展模块后，可能需要注销并重新登录。

## Verify a change · 验证改动

Start with the smallest relevant test. For a bug fix, include a regression test when possible. The [CI workflow](.github/workflows/ci.yml) runs the following checks and builds a Debian package.

先执行能直接验证改动的测试。修复缺陷时尽量补充回归用例，再按需运行以下检查。

```bash
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
G_DEBUG=fatal-warnings cargo test --locked --offline
for file in extension/*.js; do node --check --input-type=module < "$file"; done
gjs -m tests/banners.js
gjs -m tests/system.js
gjs -m tests/config.js
node --experimental-vm-modules tests/clock.mjs
bash scripts/package.sh
```

| If you change · 改动范围 | Check on the desktop · 桌面验证 |
| --- | --- |
| Clock or layout · 时钟与布局 | Hover, enter the player, click the calendar, unplug a monitor. 悬停、移入播放器、点击日历、断开副屏。 |
| Notifications · 消息提醒 | Use sample messages, check Do Not Disturb and native fallback. 使用虚构消息，验证免打扰和系统回退。 |
| Shelf · 文件暂存 | Drag local test files across windows, clear the shelf, verify originals. 跨窗口拖放测试文件，清空后核对原件。 |

## Submit · 提交

Use a short English [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) subject. Keep one purpose per commit and target `main`. Separate generated packages and local configuration from source changes.

提交标题使用英文，按改动目的拆分，PR 目标分支为 `main`。不要提交本机配置、构建产物或含私人信息的截图。

```text
fix(clock): keep the player open when crossing the panel edge
docs: clarify the Wayland login step
```

In the PR, list checks that passed and anything you could not verify. Distinguish a rendered demo from a live desktop test. Keep both README versions in sync when changing user-facing instructions.

请写清通过和未执行的检查，区分渲染预览与桌面实测。修改用户说明时，请同步维护中英文 README。
