//! Window decorations for Bubble Comp.
//!
//! Provides server-side decoration structure: shadow and title bar
//! for xdg_toplevel windows.
//!
//! The actual rendering is integrated into `winit.rs` via the existing
//! `render_output` pipeline. This module defines the decoration geometry
//! and state used by the compositor.

use smithay::{
    utils::{Physical, Point, Rectangle, Size},
};
use crate::state::BubbleComp;

/// Geometry constants for window decorations (Softform light theme).
pub mod geometry {
    /// Shadow offset outside the window area.
    pub const SHADOW_OFFSET: i32 = 12;
    /// Title bar height.
    pub const TITLE_BAR_HEIGHT: i32 = 32;
    /// Button size (close/minimize/maximize).
    pub const BUTTON_SIZE: i32 = 20;
    /// Horizontal padding between buttons and between buttons and window edge.
    pub const BUTTON_PADDING: i32 = 8;
    /// Vertical padding inside title bar.
    pub const TITLE_PADDING: i32 = 4;
    /// Gravitational response time for decoration animations in seconds.
    pub const DECORATION_RESPONSE: f64 = 0.4;
    /// Dampening ratio for decoration animations (critical damping).
    pub const DECORATION_DAMPING: f64 = 1.0;
}

/// Colors for decorations (Softform light theme).
pub mod colors {
    /// Shadow color (semi-transparent black).
    pub const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.4];
    /// Title bar background.
    pub const TITLE_BAR: [f32; 4] = [0.12, 0.16, 0.24, 1.0];
    /// Inactive title bar background.
    pub const TITLE_BAR_INACTIVE: [f32; 4] = [0.08, 0.10, 0.16, 1.0];
    /// Button default background.
    pub const BUTTON_DEFAULT: [f32; 4] = [0.2, 0.26, 0.34, 1.0];
    /// Button hover background.
    pub const BUTTON_HOVER: [f32; 4] = [0.28, 0.34, 0.44, 1.0];
    /// Button pressed background.
    pub const BUTTON_PRESSED: [f32; 4] = [0.35, 0.42, 0.52, 1.0];
    /// Text color on title bar.
    pub const TEXT: [f32; 4] = [0.9, 0.92, 0.94, 1.0];
    /// Inactive text color.
    pub const TEXT_INACTIVE: [f32; 4] = [0.6, 0.65, 0.7, 1.0];
}

/// A decoration element drawn over a window: shadow + title bar.
#[derive(Debug, Clone)]
pub struct DecorationElement {
    /// The logical window rectangle (toplevel area inside decorations).
    pub client_rect: Rectangle<i32, Physical>,
    /// The window title for the title bar.
    pub title: String,
    /// Whether the window is active (focused).
    pub active: bool,
}

impl DecorationElement {
    /// Create a new decoration element for the given window.
    pub fn new(
        client_rect: Rectangle<i32, Physical>,
        title: String,
        active: bool,
    ) -> Self {
        Self {
            client_rect,
            title,
            active,
        }
    }

    /// Update the window active state.
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// Get the title bar rectangle (physical).
    pub fn title_bar_rect(&self) -> Rectangle<i32, Physical> {
        Rectangle::new(
            Point::new(self.client_rect.loc.x, self.client_rect.loc.y),
            Size::new(
                self.client_rect.size.w,
                geometry::TITLE_BAR_HEIGHT,
            ),
        )
    }

    /// Get the client area inside the decorations (where content goes).
    pub fn client_area(&self) -> Rectangle<i32, Physical> {
        Rectangle::new(
            Point::new(
                self.client_rect.loc.x,
                self.client_rect.loc.y + geometry::TITLE_BAR_HEIGHT,
            ),
            Size::new(
                self.client_rect.size.w,
                self.client_rect.size.h.saturating_sub(geometry::TITLE_BAR_HEIGHT),
            ),
        )
    }
}

impl Default for DecorationElement {
    fn default() -> Self {
        Self::new(
            Rectangle::new(Point::new(0, 0), Size::new(800, 600)),
            String::default(),
            false,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoration_can_be_created() {
        let dec = DecorationElement::new(
            Rectangle::new(Point::new(100, 100), Size::new(800, 600)),
            "Bubble OS".to_string(),
            true,
        );
        assert_eq!(dec.title, "Bubble OS");
        assert!(dec.active);
        assert_eq!(dec.client_rect.size.w, 800);
        assert_eq!(dec.client_rect.size.h, 600);
    }

    #[test]
    fn decoration_title_bar_rect() {
        let dec = DecorationElement::new(
            Rectangle::new(Point::new(100, 100), Size::new(800, 200)),
            "Test".to_string(),
            false,
        );
        let rect = dec.title_bar_rect();
        assert_eq!(rect.size.w, 800);
        assert_eq!(rect.size.h, 32);
        assert_eq!(rect.loc.x, 100);
        assert_eq!(rect.loc.y, 100);
    }

    #[test]
    fn decoration_client_area() {
        let dec = DecorationElement::new(
            Rectangle::new(Point::new(100, 100), Size::new(800, 600)),
            "Test".to_string(),
            true,
        );
        let client = dec.client_area();
        // Height should be 600 - 32 (title bar) = 568
        assert_eq!(client.size.w, 800);
        assert_eq!(client.size.h, 568);
        assert_eq!(client.loc.x, 100);
        assert_eq!(client.loc.y, 132); // 100 + 32
    }

    #[test]
    fn decoration_set_active() {
        let mut dec = DecorationElement::new(
            Rectangle::new(Point::new(0, 0), Size::new(800, 600)),
            "Test".to_string(),
            false,
        );
        dec.set_active(true);
        assert!(dec.active);
        dec.set_active(false);
        assert!(!dec.active);
    }
}