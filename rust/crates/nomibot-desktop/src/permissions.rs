use std::path::{Path, PathBuf};

pub const PERMISSIONS_COMPLETED_META_KEY: &str = "onboarding.permissions_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputerPermissionKind {
    ScreenRecording,
    Accessibility,
}

impl ComputerPermissionKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::ScreenRecording => "Screen Recording",
            Self::Accessibility => "Accessibility",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ScreenRecording => {
                "Lets NomiBot see app windows.\nIf the switch is already on, remove NomiBot from Screen & System Audio Recording with − and add it again. Then restart NomiBot."
            }
            Self::Accessibility => "Lets NomiBot click and type.",
        }
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn overlay_title(self) -> &'static str {
        match self {
            Self::ScreenRecording => "Turn on Screen Recording",
            Self::Accessibility => "Turn on Accessibility",
        }
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn overlay_body(self) -> &'static str {
        "Turn on the switch next to NomiBot.\nIf it's missing, drag the app into the list."
    }

    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn settings_url(self) -> &'static str {
        match self {
            Self::ScreenRecording => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
            }
            Self::Accessibility => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputerPermissionsState {
    pub screen_recording_granted: bool,
    pub accessibility_granted: bool,
    pub completed: bool,
    pub active_guide: Option<ComputerPermissionKind>,
    pub app_path: PathBuf,
}

impl ComputerPermissionsState {
    pub fn new(completed: bool) -> Self {
        let (screen_recording_granted, accessibility_granted) = probe_system_permissions();
        Self {
            screen_recording_granted,
            accessibility_granted,
            completed,
            active_guide: None,
            app_path: current_app_bundle_path(),
        }
    }

    pub fn is_granted(&self, kind: ComputerPermissionKind) -> bool {
        match kind {
            ComputerPermissionKind::ScreenRecording => self.screen_recording_granted,
            ComputerPermissionKind::Accessibility => self.accessibility_granted,
        }
    }

    pub fn all_granted(&self) -> bool {
        self.screen_recording_granted && self.accessibility_granted
    }

    pub fn refresh(&mut self) -> bool {
        let (sr, ax) = probe_system_permissions();
        let changed = sr != self.screen_recording_granted || ax != self.accessibility_granted;
        self.screen_recording_granted = sr;
        self.accessibility_granted = ax;
        if let Some(guide) = self.active_guide {
            if self.is_granted(guide) {
                self.active_guide = None;
            }
        }
        changed
    }
}

pub fn resolve_app_bundle_path(exe_path: &Path) -> PathBuf {
    for ancestor in exe_path.ancestors() {
        if ancestor.extension().and_then(|ext| ext.to_str()) == Some("app") {
            return ancestor.to_path_buf();
        }
    }
    exe_path.to_path_buf()
}

pub fn current_app_bundle_path() -> PathBuf {
    std::env::current_exe()
        .map(|p| resolve_app_bundle_path(&p))
        .unwrap_or_else(|_| PathBuf::from("/Applications/NomiBot.app"))
}

pub fn probe_system_permissions() -> (bool, bool) {
    #[cfg(target_os = "macos")]
    {
        (macos_screen_recording_granted(), macos_accessibility_granted())
    }
    #[cfg(not(target_os = "macos"))]
    {
        (true, true)
    }
}

pub fn open_system_settings(kind: ComputerPermissionKind) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg(kind.settings_url())
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = kind;
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn reveal_app_in_finder(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn start_macos_file_drag(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        macos_drag::begin_file_drag(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

#[cfg(target_os = "macos")]
fn macos_screen_recording_granted() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
    }
    unsafe { CGPreflightScreenCaptureAccess() }
}

#[cfg(target_os = "macos")]
fn macos_accessibility_granted() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    unsafe { AXIsProcessTrusted() }
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
mod macos_drag {
    use objc::declare::ClassDecl;
    use objc::runtime::{Class, Object, Sel};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::CString;
    use std::path::Path;
    use std::sync::OnceLock;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct NSRect {
        origin: NSPoint,
        size: NSSize,
    }

    unsafe impl objc::Encode for NSPoint {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGPoint=dd}") }
        }
    }

    unsafe impl objc::Encode for NSSize {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGSize=dd}") }
        }
    }

    unsafe impl objc::Encode for NSRect {
        fn encode() -> objc::Encoding {
            unsafe { objc::Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
        }
    }

    extern "C" fn drag_operation_mask(
        _this: &Object,
        _cmd: Sel,
        _session: *mut Object,
        _context: usize,
    ) -> usize {
        // NSDragOperationCopy (1) | NSDragOperationLink (2) | NSDragOperationGeneric (4)
        1 | 2 | 4
    }

    fn drag_source_class() -> &'static Class {
        static CLASS: OnceLock<&'static Class> = OnceLock::new();
        CLASS.get_or_init(|| {
            if let Some(existing) = Class::get("NomiBotFileDragSource") {
                return existing;
            }
            let superclass = class!(NSObject);
            let mut decl = ClassDecl::new("NomiBotFileDragSource", superclass)
                .expect("declare NomiBotFileDragSource");
            unsafe {
                decl.add_method(
                    sel!(draggingSession:sourceOperationMaskForDraggingContext:),
                    drag_operation_mask
                        as extern "C" fn(&Object, Sel, *mut Object, usize) -> usize,
                );
            }
            decl.register()
        })
    }

    pub fn begin_file_drag(path: &Path) -> bool {
        let Some(path_str) = path.to_str() else {
            return false;
        };
        let Ok(c_path) = CString::new(path_str) else {
            return false;
        };

        unsafe {
            let ns_app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
            if ns_app.is_null() {
                return false;
            }
            let event: *mut Object = msg_send![ns_app, currentEvent];
            if event.is_null() {
                return false;
            }
            let mut ns_window: *mut Object = msg_send![event, window];
            if ns_window.is_null() {
                ns_window = msg_send![ns_app, keyWindow];
            }
            if ns_window.is_null() {
                ns_window = msg_send![ns_app, mainWindow];
            }
            if ns_window.is_null() {
                return false;
            }
            let content_view: *mut Object = msg_send![ns_window, contentView];
            if content_view.is_null() {
                return false;
            }

            let ns_path: *mut Object =
                msg_send![class!(NSString), stringWithUTF8String: c_path.as_ptr()];
            if ns_path.is_null() {
                return false;
            }
            let ns_url: *mut Object = msg_send![class!(NSURL), fileURLWithPath: ns_path];
            if ns_url.is_null() {
                return false;
            }

            let drag_item_alloc: *mut Object = msg_send![class!(NSDraggingItem), alloc];
            let drag_item: *mut Object =
                msg_send![drag_item_alloc, initWithPasteboardWriter: ns_url];
            if drag_item.is_null() {
                return false;
            }

            let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
            let icon: *mut Object = msg_send![workspace, iconForFile: ns_path];

            let win_pt: NSPoint = msg_send![event, locationInWindow];
            let view_pt: NSPoint =
                msg_send![content_view, convertPoint: win_pt fromView: std::ptr::null::<Object>()];
            let rect = NSRect {
                origin: NSPoint {
                    x: view_pt.x - 24.0,
                    y: view_pt.y - 24.0,
                },
                size: NSSize {
                    width: 48.0,
                    height: 48.0,
                },
            };
            let _: () = msg_send![drag_item, setDraggingFrame: rect contents: icon];

            let items: *mut Object = msg_send![class!(NSArray), arrayWithObject: drag_item];
            let source_cls = drag_source_class();
            let source_alloc: *mut Object = msg_send![source_cls, alloc];
            let source: *mut Object = msg_send![source_alloc, init];
            let _: *mut Object = msg_send![source, autorelease];
            let _: *mut Object = msg_send![drag_item, autorelease];

            let session: *mut Object = msg_send![
                content_view,
                beginDraggingSessionWithItems: items
                event: event
                source: source
            ];
            !session.is_null()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_kinds_expose_macos_privacy_urls_and_copy() {
        assert_eq!(
            ComputerPermissionKind::ScreenRecording.settings_url(),
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        );
        assert_eq!(
            ComputerPermissionKind::Accessibility.settings_url(),
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        );
        assert_eq!(
            ComputerPermissionKind::ScreenRecording.overlay_title(),
            "Turn on Screen Recording"
        );
        assert_eq!(
            ComputerPermissionKind::Accessibility.overlay_title(),
            "Turn on Accessibility"
        );
    }

    #[test]
    fn resolve_app_bundle_path_walks_up_to_dot_app_bundle_or_keeps_exe() {
        let bundled = Path::new("/Applications/NomiBot.app/Contents/MacOS/nomibot-desktop");
        assert_eq!(
            resolve_app_bundle_path(bundled),
            PathBuf::from("/Applications/NomiBot.app")
        );

        let dev_bin = Path::new("/Users/dev/nomi-bot/rust/target/debug/nomibot-desktop");
        assert_eq!(resolve_app_bundle_path(dev_bin), dev_bin.to_path_buf());
    }

    #[test]
    fn permissions_state_tracks_grants_and_clears_resolved_guide() {
        let mut st = ComputerPermissionsState {
            screen_recording_granted: false,
            accessibility_granted: false,
            completed: false,
            active_guide: Some(ComputerPermissionKind::ScreenRecording),
            app_path: PathBuf::from("/Applications/NomiBot.app"),
        };
        assert!(!st.all_granted());
        assert!(!st.is_granted(ComputerPermissionKind::ScreenRecording));
        st.screen_recording_granted = true;
        assert!(st.is_granted(ComputerPermissionKind::ScreenRecording));
        assert!(!st.all_granted());
        st.accessibility_granted = true;
        assert!(st.all_granted());
    }
}
