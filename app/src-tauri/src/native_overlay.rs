#[cfg(target_os = "macos")]
use objc2::{rc::Retained, MainThreadMarker, MainThreadOnly};
#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPanel, NSView, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
#[cfg(target_os = "macos")]
use objc2_foundation::NSPoint;

#[cfg(target_os = "macos")]
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct OverlayPanels {
    #[cfg(target_os = "macos")]
    panels: Mutex<HashMap<String, Retained<NSPanel>>>,
    #[cfg(not(target_os = "macos"))]
    _phantom: (),
}

unsafe impl Send for OverlayPanels {}
unsafe impl Sync for OverlayPanels {}

impl OverlayPanels {
    pub fn new() -> Self {
        Self {
            #[cfg(target_os = "macos")]
            panels: Mutex::new(HashMap::new()),
            #[cfg(not(target_os = "macos"))]
            _phantom: (),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn convert_window(&self, label: &str, window: &tauri::WebviewWindow) -> bool {
        let ns_ptr = match window.ns_window() {
            Ok(ptr) => ptr,
            Err(e) => {
                eprintln!("[overlay] failed to get ns_window for {}: {}", label, e);
                return false;
            }
        };

        let mtm = match MainThreadMarker::new() {
            Some(m) => m,
            None => {
                eprintln!("[overlay] convert_window must be called from main thread");
                return false;
            }
        };

        unsafe {
            let ns_win: &NSWindow = &*(ns_ptr as *const NSWindow);
            let frame = ns_win.frame();

            let content_view: Retained<NSView> = match ns_win.contentView() {
                Some(v) => v,
                None => {
                    eprintln!("[overlay] no contentView for {}", label);
                    return false;
                }
            };

            let style = NSWindowStyleMask::Borderless
                | NSWindowStyleMask::NonactivatingPanel;

            let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
                NSPanel::alloc(mtm),
                frame,
                style,
                NSBackingStoreType::Buffered,
                false,
            );

            panel.setFloatingPanel(true);
            panel.setBecomesKeyOnlyIfNeeded(true);
            panel.setWorksWhenModal(true);
            panel.setLevel(1000);

            let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle;
            panel.setCollectionBehavior(behavior);

            panel.setOpaque(false);
            panel.setBackgroundColor(Some(&NSColor::clearColor()));
            panel.setHasShadow(false);

            panel.setContentView(Some(&content_view));

            ns_win.orderOut(None);

            println!("[overlay] {} converted to NSPanel", label);

            self.panels.lock().unwrap().insert(label.to_string(), panel);
        }

        true
    }
}

#[tauri::command]
pub fn overlay_show(label: String, app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let panels = app.state::<OverlayPanels>();
        let map = panels.panels.lock().unwrap();
        if let Some(panel) = map.get(&label) {
            panel.orderFrontRegardless();
            return Ok(());
        }
    }
    if let Some(win) = app.get_webview_window(&label) {
        win.show().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn overlay_hide(label: String, app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let panels = app.state::<OverlayPanels>();
        let map = panels.panels.lock().unwrap();
        if let Some(panel) = map.get(&label) {
            panel.orderOut(None);
            return Ok(());
        }
    }
    if let Some(win) = app.get_webview_window(&label) {
        win.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn overlay_set_position(label: String, x: f64, y: f64, app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let panels = app.state::<OverlayPanels>();
        let map = panels.panels.lock().unwrap();
        if let Some(panel) = map.get(&label) {
            // macOS uses bottom-left origin; Tauri/screen coords use top-left.
            let screen_frame = panel.screen()
                .map(|s| s.frame())
                .unwrap_or_else(|| panel.frame());
            let panel_height = panel.frame().size.height;
            let flipped_y = screen_frame.size.height - y - panel_height;
            panel.setFrameOrigin(NSPoint { x, y: flipped_y });
            return Ok(());
        }
    }
    if let Some(win) = app.get_webview_window(&label) {
        use tauri::PhysicalPosition;
        win.set_position(PhysicalPosition::new(x as i32, y as i32))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
