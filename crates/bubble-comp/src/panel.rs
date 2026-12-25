//! Panel for Bubble Comp.
//!
//! Provides a bottom panel with:
//! - Application launcher/search
//! - Windows switcher button (Task View style)
//! - System indicators
//!
//! The panel is a Slint-based UI that communicates with the
//! compositor through the Wayland protocol.

use crate::{BubbleComp, CalloopData};
use smithay::{
    desktop::Window, input::pointer::MotionEvent,
    reexports::wayland_server::protocol::wl_surface::WlSurface, utils::Physical,
};

/// Panel alignment positions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanelPosition {
    Bottom,
    Top,
    Left,
    Right,
}

/// Panel button action.
#[derive(Debug, Clone, PartialEq)]
pub enum PanelAction {
    /// Show windows switcher (Task View style)
    SwitchWindows,
    /// Launch application by name
    LaunchApp(String),
    /// None (separator/empty)
    None,
}

/// Represents a panel button configuration.
#[derive(Debug, Clone)]
pub struct PanelButton {
    pub id: String,
    pub label: String,
    pub action: PanelAction,
    /// Optional tooltip text.
    pub tooltip: Option<String>,
}

impl PanelButton {
    /// Create a new panel button.
    pub fn new(id: &str, label: &str, action: PanelAction) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            action,
            tooltip: None,
        }
    }

    /// Create a new panel button with tooltip.
    #[allow(unused)]
    pub fn new_with_tooltip(id: &str, label: &str, tooltip: &str, action: PanelAction) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            action,
            tooltip: Some(tooltip.to_string()),
        }
    }
}

/// Default panel buttons for the Softform theme.
/// Includes: application launcher, windows switcher, and common apps.
pub fn default_panel_buttons() -> Vec<PanelButton> {
    vec![
        // Application launcher (shows all available apps)
        PanelButton::new("launcher", "□", PanelAction::None),
        // Separator
        PanelButton::new("sep1", "", PanelAction::None),
        // Firefox
        PanelButton::new(
            "firefox",
            "Firefox",
            PanelAction::LaunchApp("firefox".to_string()),
        ),
        // Gmail (opens Firefox with Gmail)
        PanelButton::new(
            "gmail",
            "Gmail",
            PanelAction::LaunchApp("firefox -p default".to_string()),
        ),
        // WPS Office
        PanelButton::new(
            "wps",
            "WPS Office",
            PanelAction::LaunchApp("wps".to_string()),
        ),
        // Separator
        PanelButton::new("sep2", "", PanelAction::None),
        // Windows switcher (Task View style)
        PanelButton::new("switcher", "⎋", PanelAction::SwitchWindows),
    ]
}

/// Translate a panel action into a command for the compositor.
/// This sends a request through the Wayland protocol or can be used
/// to launch clients inside the Bubble Comp session.
pub fn panel_action_to_command(action: PanelAction) -> Option<String> {
    match action {
        PanelAction::SwitchWindows => Some("switcher".to_string()),
        PanelAction::LaunchApp(app_name) => Some(app_name),
        PanelAction::None => None,
    }
}

/// Get the default panel position for Softform theme.
pub fn default_panel_position() -> PanelPosition {
    PanelPosition::Bottom
}

/// Panel theme colors (Softform light).
pub mod colors {
    /// Panel background (transparent semi-transparent).
    pub const BG: [f32; 4] = [0.0, 0.0, 0.0, 0.8];
    /// Active button background.
    pub const ACTIVE_BG: [f32; 4] = [0.12, 0.16, 0.24, 1.0];
    /// Inactive button background.
    pub const INACTIVE_BG: [f32; 4] = [0.08, 0.10, 0.16, 1.0];
    /// Button text color.
    pub const TEXT: [f32; 4] = [0.9, 0.92, 0.94, 1.0];
    /// Separator color.
    pub const SEPARATOR: [f32; 4] = [0.2, 0.26, 0.34, 1.0];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_panel_buttons_has_required_apps() {
        let buttons = default_panel_buttons();
        let labels: Vec<&str> = buttons.iter().map(|b| b.label.as_str()).collect();
        // Should have Firefox, Gmail, WPS Office
        assert!(labels.contains(&"Firefox"));
        assert!(labels.contains(&"Gmail"));
        assert!(labels.contains(&"WPS Office"));
        // Should have a switcher
        assert!(labels.contains(&"⎋"));
    }

    #[test]
    fn panel_action_to_command_switcher() {
        let cmd = panel_action_to_command(PanelAction::SwitchWindows);
        assert_eq!(cmd, Some("switcher".to_string()));
    }

    #[test]
    fn panel_action_to_command_launch() {
        let cmd = panel_action_to_command(PanelAction::LaunchApp("firefox".to_string()));
        assert_eq!(cmd, Some("firefox".to_string()));
    }
}
