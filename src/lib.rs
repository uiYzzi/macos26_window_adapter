//! Window adapter for macOS 26+ modern window design
//!
//! macOS 26 introduces a new window design with larger rounded corners and updated traffic light positioning.
//! This crate provides an easy way to adapt your application windows to match the system style.
//!
//! # Quick Start
//!
//! ```no_run
//! use macos26_window_adapter::setup_window;
//!
//! // Setup window with default macOS 26 style (one call does everything!)
//! setup_window(&window).unwrap();
//! ```
//!
//! # Custom Configuration
//!
//! ```no_run
//! use macos26_window_adapter::{setup_window_with_options, WindowAdapterOptions};
//!
//! let options = WindowAdapterOptions {
//!     corner_radius: 26.0,
//!     auto_resize_traffic_lights: true,
//! };
//! setup_window_with_options(&window, options).unwrap();
//! ```

use raw_window_handle::{AppKitWindowHandle, HasWindowHandle, RawWindowHandle};
use std::ffi::CStr;

#[cfg(target_os = "macos")]
use objc2::msg_send;

/// macOS corner radius for macOS 26+ (26px is the system default)
pub const MACOS26_CORNER_RADIUS: f64 = 26.0;

/// Minimum supported macOS major version (macOS 15 = Sequoia)
/// This adapter is designed for macOS 26+, but we set the minimum to 15 for compatibility checks
pub const MIN_SUPPORTED_MACOS_VERSION: i64 = 25;

/// Traffic light horizontal padding for macOS 26+
pub const TRAFFIC_LIGHT_PAD_X: f64 = 6.0;

/// Traffic light vertical padding for macOS 26+
pub const TRAFFIC_LIGHT_PAD_Y: f64 = 20.0;

/// Configuration options for window adapter
#[derive(Debug, Clone)]
pub struct WindowAdapterOptions {
    /// Corner radius for the window (default: 26.0 for macOS 26)
    pub corner_radius: f64,
}

impl Default for WindowAdapterOptions {
    fn default() -> Self {
        Self {
            corner_radius: MACOS26_CORNER_RADIUS,
        }
    }
}

/// Setup window with macOS 26+ modern design (recommended API)
///
/// This is the recommended way to adapt your window to macOS 26 style.
/// It applies rounded corners and sets up automatic traffic light positioning in one call.
///
/// # Example
///
/// ```no_run
/// use macos26_window_adapter::setup_window;
///
/// setup_window(&window).unwrap();
/// ```
#[cfg(target_os = "macos")]
pub fn setup_window(window_handle: &dyn HasWindowHandle) -> Result<(), String> {
    setup_window_with_options(window_handle, WindowAdapterOptions::default())
}

/// Setup window with custom options
///
/// Use this if you need to customize the corner radius.
///
/// # Example
///
/// ```no_run
/// use macos26_window_adapter::{setup_window_with_options, WindowAdapterOptions};
///
/// let options = WindowAdapterOptions {
///     corner_radius: 20.0,
/// };
/// setup_window_with_options(&window, options).unwrap();
/// ```
#[cfg(target_os = "macos")]
pub fn setup_window_with_options(
    window_handle: &dyn HasWindowHandle,
    options: WindowAdapterOptions,
) -> Result<(), String> {
    // Check macOS version - skip if running on older versions
    let major_version = get_macos_major_version();
    if major_version <= MIN_SUPPORTED_MACOS_VERSION {
        // Silently skip on older macOS versions
        return Ok(());
    }

    // Apply rounded corners
    apply_macos26_window_corners(window_handle, options.corner_radius)?;

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn setup_window(_window_handle: &dyn HasWindowHandle) -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn setup_window_with_options(
    _window_handle: &dyn HasWindowHandle,
    _options: WindowAdapterOptions,
) -> Result<(), String> {
    Ok(())
}

/// Applies rounded corners to the NSWindow for macOS 13+.
///
/// **Note:** This is a low-level API. Consider using [`setup_window`] instead,
/// which combines this with automatic traffic light positioning.
///
/// This should be called after the window is fully initialized.
#[cfg(target_os = "macos")]
pub fn apply_macos26_window_corners(
    window_handle: &dyn HasWindowHandle,
    corner_radius: f64,
) -> Result<(), String> {
    let handle = window_handle
        .window_handle()
        .map_err(|e| format!("Failed to get window handle: {:?}", e))?;

    match handle.as_raw() {
        RawWindowHandle::AppKit(appkit_handle) => {
            apply_corners_to_ns_view(&appkit_handle, corner_radius);
            Ok(())
        }
        _ => Err("Unsupported window handle type".to_string()),
    }
}


#[cfg(target_os = "macos")]
fn apply_corners_to_ns_view(appkit_handle: &AppKitWindowHandle, corner_radius: f64) {
    use objc2::runtime::Bool;
    use std::os::raw::c_long;

    let ns_view_ptr = appkit_handle.ns_view.as_ptr();

    unsafe {
        // Cast the raw pointer to NSView
        let ns_view: *mut objc2::runtime::AnyObject = ns_view_ptr as *mut _;
        if ns_view.is_null() {
            return;
        }

        // Get NSWindow from NSView
        let ns_window: *mut objc2::runtime::AnyObject = msg_send![ns_view, window];
        if ns_window.is_null() {
            return;
        }

        // Set window title visibility to hidden (NSWindowTitleHidden = 0)
        // Must use c_long (NSInteger on 64-bit) instead of i32
        let title_hidden: c_long = 0;
        let _: () = msg_send![ns_window, setTitleVisibility: title_hidden];

        // Set title bar to be transparent
        let _: () = msg_send![ns_window, setTitlebarAppearsTransparent: Bool::YES];

        // Make window non-opaque
        let _: () = msg_send![ns_window, setOpaque: Bool::NO];

        // Ensure window background is transparent, otherwise corners will show white/black background
        if let Some(ns_color_class) =
            objc2::runtime::AnyClass::get(CStr::from_bytes_with_nul(b"NSColor\0").unwrap())
        {
            let ns_color: *mut objc2::runtime::AnyObject = msg_send![ns_color_class, clearColor];
            if !ns_color.is_null() {
                let _: () = msg_send![ns_window, setBackgroundColor: ns_color];
            }
        }

        // Get the content view
        let content_view: *mut objc2::runtime::AnyObject = msg_send![ns_window, contentView];
        if content_view.is_null() {
            return;
        }

        // Get the superview of content view (NSThemeFrame/FrameView)
        // This is the real view containing window shadow and border
        let frame_view: *mut objc2::runtime::AnyObject = msg_send![content_view, superview];
        if frame_view.is_null() {
            return;
        }

        // Force enable layers and set corner radius
        let _: () = msg_send![frame_view, setWantsLayer: Bool::YES];

        // Get the layer
        let layer: *mut objc2::runtime::AnyObject = msg_send![frame_view, layer];
        if layer.is_null() {
            return;
        }

        // Set corner radius
        let _: () = msg_send![layer, setCornerRadius: corner_radius];

        // Configure masked corners (all four corners)
        // kCACornerAll = 0xF (all four corners)
        let k_cac_corner_all: u64 = 0xF;
        let _: () = msg_send![layer, setMasksToBounds: Bool::YES];
        let _: () = msg_send![layer, setMaskedCorners: k_cac_corner_all];

        // Fix shadow path
        // If we only clip the layer, the shadow may still be square
        // We need to notify the window to recalculate its shape
        let _: () = msg_send![ns_window, setHasShadow: Bool::NO];
        let _: () = msg_send![ns_window, setHasShadow: Bool::YES];

        // Adjust traffic light positions for large corner radius
        adjust_traffic_lights_inner(ns_window);
    }
}

#[cfg(target_os = "macos")]
unsafe fn adjust_traffic_lights_inner(ns_window: *mut objc2::runtime::AnyObject) {
    // Use fixed padding values for macOS 26+
    // Since we already check the OS version at entry point, we only need one set of values
    unsafe {
        position_traffic_lights(ns_window, TRAFFIC_LIGHT_PAD_X, TRAFFIC_LIGHT_PAD_Y);
    }
}

/// Get the macOS major version number
#[cfg(target_os = "macos")]
fn get_macos_major_version() -> i64 {
    use objc2::runtime::AnyClass;

    unsafe {
        // Get NSProcessInfo class
        let process_info_class =
            match AnyClass::get(CStr::from_bytes_with_nul(b"NSProcessInfo\0").unwrap()) {
                Some(cls) => cls,
                None => return 0,
            };

        // Get shared instance
        let process_info: *mut objc2::runtime::AnyObject =
            msg_send![process_info_class, processInfo];
        if process_info.is_null() {
            return 0;
        }

        // Get operatingSystemVersion
        let version: NSOperatingSystemVersion = msg_send![process_info, operatingSystemVersion];
        version.major_version
    }
}

// Define Foundation geometry types
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NSPoint {
    x: f64,
    y: f64,
}

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NSSize {
    width: f64,
    height: f64,
}

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NSRect {
    origin: NSPoint,
    size: NSSize,
}

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct NSOperatingSystemVersion {
    major_version: i64,
    minor_version: i64,
    patch_version: i64,
}

// Implement Encode trait for objc2 msg_send! macro
#[cfg(target_os = "macos")]
unsafe impl objc2::Encode for NSPoint {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}

#[cfg(target_os = "macos")]
unsafe impl objc2::Encode for NSSize {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}

#[cfg(target_os = "macos")]
unsafe impl objc2::Encode for NSRect {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("CGRect", &[NSPoint::ENCODING, NSSize::ENCODING]);
}

#[cfg(target_os = "macos")]
unsafe impl objc2::Encode for NSOperatingSystemVersion {
    const ENCODING: objc2::Encoding =
        objc2::Encoding::Struct("?", &[i64::ENCODING, i64::ENCODING, i64::ENCODING]);
}

#[cfg(target_os = "macos")]

/// Core function to position traffic light buttons at specified coordinates
#[cfg(target_os = "macos")]
unsafe fn position_traffic_lights(ns_window: *mut objc2::runtime::AnyObject, x: f64, y: f64) {
    use objc2::runtime::Bool;
    use std::os::raw::c_long;

    // Validate window pointer
    if ns_window.is_null() {
        return;
    }

    // NSWindowButton enum values
    const NS_WINDOW_CLOSE_BUTTON: c_long = 0;
    const NS_WINDOW_MINIATURIZE_BUTTON: c_long = 1;
    const NS_WINDOW_ZOOM_BUTTON: c_long = 2;

    // Get the standard window buttons
    let close_button: *mut objc2::runtime::AnyObject =
        msg_send![ns_window, standardWindowButton: NS_WINDOW_CLOSE_BUTTON];
    let miniaturize_button: *mut objc2::runtime::AnyObject =
        msg_send![ns_window, standardWindowButton: NS_WINDOW_MINIATURIZE_BUTTON];
    let zoom_button: *mut objc2::runtime::AnyObject =
        msg_send![ns_window, standardWindowButton: NS_WINDOW_ZOOM_BUTTON];

    if close_button.is_null() || miniaturize_button.is_null() || zoom_button.is_null() {
        return;
    }

    // Get the button container view (direct superview of buttons)
    let button_superview: *mut objc2::runtime::AnyObject = msg_send![close_button, superview];
    if button_superview.is_null() {
        return;
    }

    let title_bar_container: *mut objc2::runtime::AnyObject =
        msg_send![button_superview, superview];
    if title_bar_container.is_null() {
        return;
    }

    // Get the close button's frame to calculate button height
    let close_frame: NSRect = msg_send![close_button, frame];
    let button_height = close_frame.size.height;

    // Validate button height to prevent invalid calculations
    if button_height <= 0.0 || button_height > 1000.0 {
        return;
    }

    // Adjust title bar container height
    let title_bar_frame_height = button_height + y;
    let mut title_bar_rect: NSRect = msg_send![title_bar_container, frame];
    let window_frame: NSRect = msg_send![ns_window, frame];

    // Validate frame dimensions
    if window_frame.size.height <= 0.0 || title_bar_frame_height < 0.0 {
        return;
    }

    title_bar_rect.size.height = title_bar_frame_height;
    title_bar_rect.origin.y = window_frame.size.height - title_bar_frame_height;
    let _: () = msg_send![title_bar_container, setFrame: title_bar_rect];

    // Move the button container (superview) to apply horizontal offset
    // This is more reliable than moving individual buttons
    let mut superview_frame: NSRect = msg_send![button_superview, frame];
    superview_frame.origin.x = x;

    // Disable autoresizing mask to prevent automatic layout from overriding our position
    // NSAutoresizingMaskOptions is NSUInteger (c_ulong on 64-bit macOS)
    let no_autoresizing_mask: std::os::raw::c_ulong = 0;
    let _: () = msg_send![button_superview, setAutoresizingMask: no_autoresizing_mask];
    let _: () =
        msg_send![button_superview, setTranslatesAutoresizingMaskIntoConstraints: Bool::YES];
    let _: () = msg_send![button_superview, setFrame: superview_frame];

    // Force layout update
    let _: () = msg_send![button_superview, setNeedsLayout: Bool::YES];
    let _: () = msg_send![title_bar_container, setNeedsLayout: Bool::YES];
}

#[cfg(not(target_os = "macos"))]
pub fn apply_macos26_window_corners(
    _window_handle: &dyn HasWindowHandle,
    _corner_radius: f64,
) -> Result<(), String> {
    Ok(())
}

