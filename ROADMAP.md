# Roadmap · 路线图

These are proposed priorities, with no promised release dates. See the [changelog](CHANGELOG.md) for shipped work.

以下是计划方向，不代表发布日期承诺。已发布功能见[更新日志](CHANGELOG.md)。

## 1.2.0 · Desktop validation · 桌面验证

Current priorities include checking automatic AI updates with real accounts and testing Adaptive and Vinyl on multi-monitor desktops. See the [live release checks](docs/release-checks.md).

当前重点是用真实账号验证 AI 自动获取，并在多屏桌面上测试自适应与黑胶主题。详见[真机验收清单](docs/release-checks.md)。

| Goal · 目标 | What success looks like · 验收方式 |
| --- | --- |
| AI usage · AI 用量 | Compare limits, turns and balances with their sources. Verify hook removal, failed sync and recovery. 对照来源核验额度、轮次和余额，检查钩子移除、同步失败与恢复。 |
| English interface · 英文界面 | Switch the player, shelf, monitor and preferences between English and Simplified Chinese without clipping. 切换中英文时，播放器、文件暂存、监控和设置面板文字完整可读。 |
| Reliable display changes · 多屏稳定性 | Check clock alignment after hotplug, mixed scaling and changing the primary display. 验证热插拔、混合缩放和切换主屏后的时钟对齐。 |
| Clearer chat hints · 消息提醒 | Keep urgent system actions accessible and avoid a second hint for the same notification. 紧急操作仍可用，同一条消息不重复提醒。 |

## Exploring · 待评估

- **More GNOME versions** — test each Shell release on a live desktop before adding it to the compatibility list. 扩展 GNOME 适配范围，逐个版本实测后再宣布支持。
- **Calendar sync** — expand recurring events and sync completed tasks. 展开重复日程，支持待办完成状态同步。

## Help choose · 参与选择

[Suggest a use case](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml) or add an example to an existing issue. Include the action you repeat, the interruption it causes, and the result you want.

欢迎[提交使用场景](https://github.com/jience/ripplebar/issues/new?template=feature_request.yml)，或在现有讨论里补充实例。说说你经常做什么、在哪一步被打断、希望看到什么结果。
