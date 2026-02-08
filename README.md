# macos26-window-adapter

> **Warning: This is a demo project. Not recommended for production use.**

[中文文档](README_CN.md)

Window adapter for macOS 26+ modern window design with rounded corners and traffic light positioning.

## Overview

macOS 26 introduces a new window design with larger rounded corners and updated traffic light positioning. This crate provides an easy way to adapt your application windows to match the system style.

## Quick Start

```rust
use macos26_window_adapter::setup_window;

// Setup window with default macOS 26 style (one call does everything!)
setup_window(&window).unwrap();
```

## Custom Configuration

```rust
use macos26_window_adapter::{setup_window_with_options, WindowAdapterOptions};

let options = WindowAdapterOptions {
    corner_radius: 26.0,
    auto_resize_traffic_lights: true,
};
setup_window_with_options(&window, options).unwrap();
```

## Features

- Apply rounded corners to NSWindow
- Adjust traffic light (window controls) positioning
- Automatic macOS version detection (silently skips on older versions)
- Non-invasive: no permanent modifications to window

## Limitations

- This is a **demo/proof-of-concept** library
- Uses private Objective-C APIs which may break in future macOS updates
- Not extensively tested
- May have edge cases with certain window configurations
- Use at your own risk in production environments

## Platform Support

- **macOS 26+**: Full functionality
- **Other platforms**: No-op (safe to use cross-platform)

## Dependencies

- Rust 2024 Edition
- macOS: `objc2`, `raw-window-handle`

## Contributing

Since this is a demo project, contributions are not expected. If you find issues, please file them for reference.

## License

MIT License - see [LICENSE](LICENSE) file for details.
