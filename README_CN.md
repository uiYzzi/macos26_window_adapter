# macos26-window-adapter

> **警告：这是演示项目，不建议用于生产环境。**

[English Documentation](README.md)

用于 macOS 26+ 现代窗口设计的窗口适配器，支持圆角和交通灯按钮定位。

## 概述

macOS 26 引入了新的窗口设计，具有更大的圆角和更新后的交通灯按钮位置。本库提供了便捷的方式让您的应用程序窗口匹配系统样式。

## 快速开始

```rust
use macos26_window_adapter::setup_window;

// 使用默认 macOS 26 风格设置窗口（一键完成！）
setup_window(&window).unwrap();
```

## 自定义配置

```rust
use macos26_window_adapter::{setup_window_with_options, WindowAdapterOptions};

let options = WindowAdapterOptions {
    corner_radius: 26.0,
    auto_resize_traffic_lights: true,
};
setup_window_with_options(&window, options).unwrap();
```

## 功能特性

- 为 NSWindow 应用圆角
- 调整交通灯（窗口控制按钮）位置
- 自动检测 macOS 版本（旧版本静默跳过）
- 无侵入：不永久修改窗口

## 限制

- 这是一个 **演示/概念验证** 库
- 使用私有 Objective-C API，可能在未来的 macOS 更新中失效
- 未经过充分测试
- 某些窗口配置可能存在边界情况
- 在生产环境中使用风险自负

## 平台支持

- **macOS 26+**：完整功能
- **其他平台**：空操作（可安全跨平台使用）

## 依赖

- Rust 2024 Edition
- macOS: `objc2`, `raw-window-handle`

## 贡献

由于这是演示项目，不期待贡献。如果您发现问题，请提交 issues 以供参考。

## 许可证

MIT 许可证 - 详情请参阅 [LICENSE](LICENSE) 文件。
