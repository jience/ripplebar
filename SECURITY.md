# Security policy · 安全反馈

## Report privately · 私下报告

Please keep vulnerability details out of public issues, pull requests and screenshots. Open [RippleBar’s security page](https://github.com/jience/ripplebar/security) and use **Report a vulnerability** if the button is available.

请勿在公开 Issue、PR 或截图中披露漏洞细节。打开 [RippleBar 安全页面](https://github.com/jience/ripplebar/security)，如果页面提供 **Report a vulnerability** 按钮，请通过它私下报告。

If the button is missing, [request a private contact](https://github.com/jience/ripplebar/issues/new?title=Request%20a%20private%20security%20contact). Post only the request for a contact channel. Wait for a private channel before sharing technical details.

如果没有该按钮，请[请求私下联系方式](https://github.com/jience/ripplebar/issues/new?title=Request%20a%20private%20security%20contact)。公开内容只写“希望获得安全问题的私下反馈渠道”，拿到私下联系方式后再提供详情。

## What to include · 报告内容

- Affected version or commit, installation method, Ubuntu and GNOME Shell versions. 版本或提交号、安装方式、Ubuntu 和 GNOME Shell 版本。
- Expected behavior, observed impact, and minimal steps using a test account and disposable data. 预期行为、实际影响，以及用测试账号和虚构数据复现的最少步骤。
- Any workaround you have verified. 已验证的临时处理办法。

Do not include credentials, live messages, private file paths or unredacted logs. A short example using dummy data is usually enough.

请勿附上凭据、真实聊天内容、私人文件路径或未经脱敏的日志。优先提供最小化的虚构示例。

## Scope · 反馈范围

Examples include unintended disclosure of notification text, unexpected access to local files, and actions accepted from an unrelated D-Bus client. For an ordinary display or compatibility problem, use the [bug form](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml).

如果发现通知内容意外泄露、越权访问本地文件或接受了无关 D-Bus 客户端的控制请求，请使用私下反馈渠道。一般显示和兼容问题请使用[问题表单](https://github.com/jience/ripplebar/issues/new?template=bug_report.yml)。

Please specify whether the issue affects the [current release](https://github.com/jience/ripplebar/releases) or `main`. There is no published long-term support or response-time commitment.

请注明问题出现于[当前发行版](https://github.com/jience/ripplebar/releases)还是 `main` 分支。项目尚未公布长期支持或响应时限承诺。
