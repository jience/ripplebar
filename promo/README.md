# RippleBar · 22-second demo

[English and Chinese launch copy · 中英文发布文案](launch.md) · [Project · 项目首页](../README.md)

**Hover for music. Click for your calendar.**

![RippleBar revealing the player below the clock · 涟漪岛时钟播放器](cover.png)

This silent video uses RippleBar’s Rust layout, motion and Cairo drawing code with bilingual on-screen captions. The desktop frame, pointer, monitor arrangement and file movements are staged. Track names and files are sample data. It is a product demonstration, not a live Wayland test.

这段 22 秒的静音演示使用 RippleBar 的 Rust 布局、动画和 Cairo 绘制代码。画面包含中英文字幕。桌面、指针、显示器和拖放过程为模拟场景，歌曲与文件为示例数据。真机兼容性仍需单独验证。

## Timeline · 时间线

| Time | Interaction | 画面 |
| --- | --- | --- |
| 00–03 s | Hover to reveal | 悬停系统时间，水波展开 |
| 03–06 s | Skip a track | 点击下一首，进度归零 |
| 06–09 s | See an unread hint | 通用微信提醒短暂接替播放器 |
| 09–13 s | Carry a PDF between displays | 将 PDF 拖进暂存区，再拖到副屏 |
| 13–16 s | Adjust volume and brightness | 音量与亮度数值随操作变化 |
| 16–19 s | Compare four effects | 水波、极光、星尘、果冻依次展开 |
| 19–22 s | Find the repository | RippleBar 标志、目标桌面环境和仓库地址 |

## Render locally · 本地生成

Use Ubuntu 24.04 with the [project dependencies](../docs/guide.md#build-and-test), Rust 1.85+, librsvg 2, CJK fonts and a full FFmpeg build with libx264. From the repository root, run

在项目根目录执行以下命令。需要[项目依赖](../docs/guide.zh-CN.md#构建与检查)、Rust 1.85 以上版本、librsvg 2、中文字体和带 libx264 的完整 FFmpeg。

```bash
sudo apt install ffmpeg librsvg2-2 fonts-noto-cjk
bash promo/render.sh --stills
bash promo/render.sh
bash promo/render.sh --web
```

The script compiles a temporary copy of the renderer under `target/` and leaves the application sources untouched. The logo comes from [the project SVG](../docs/assets/ripplebar.svg). If the system WeChat icon is unavailable, the app draws a generic message icon. A rebuild can vary with system fonts, icons and the video encoder.

脚本在 `target/` 内编译临时副本，复用[项目 Logo](../docs/assets/ripplebar.svg)。未安装微信图标时使用通用消息图标。系统字体、图标和编码器不同可能造成细微差异。

- `dist/launch/ripplebar-0.4.0.mp4` — H.264, 1920 × 1080, 30 fps, 660 frames, no audio.
- `dist/launch/ripplebar-0.4.0-web.mp4` — smaller sharing copy with the same timing and resolution.
- `dist/launch/frame-077.png` — expanded player, suitable for a still preview.
- `dist/launch/frame-504.png` — four hover effects in one frame.

The output directory is ignored by Git. Attach the MP4 directly to a post or release when you are ready to publish it. The [source renderer](film.rs) contains the timing, captions and demo states.

成片保存在 Git 忽略的输出目录。发布时可以直接上传视频。修改时长、字幕或示例状态请编辑[渲染源文件](film.rs)。
