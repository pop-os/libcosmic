// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use crate::config::CosmicTk;
use crate::direction::Direction;
use crate::keyboard_nav;
use crate::theme::Theme;
use crate::widget::nav_bar;
#[cfg(wayland_platform)]
use cctk::sctk::reexports::csd_frame::{WindowManagerCapabilities, WindowState};
use cosmic_theme::ThemeMode;

/// A message managed internally by COSMIC.
#[derive(Clone, Debug)]
pub enum Action {
    /// Activate the application
    Activate(String),
    /// Application requests theme change.
    AppThemeChange(Theme),
    /// Requests to close the window.
    Close,
    /// Closes or shows the context drawer.
    ContextDrawer(bool),
    Direction(
        iced::window::Id,
        Direction,
        crate::direction::DirectionalInput,
    ),
    /// A gamepad event, for the focused window.
    Gamepad(iced::window::Id, iced::event::gamepad::Event),
    /// Updates the gamepad's left stick, scrolling the focused area.
    Stick(iced::window::Id, iced::event::gamepad::Axis, f32),
    /// Repeats the left stick scroll while it is held.
    ScrollTick(iced::window::Id),
    #[cfg(feature = "single-instance")]
    DbusConnection(zbus::Connection),
    /// Requests to drag the window.
    Drag,
    /// Window focus changed
    Focus(iced::window::Id),
    /// Keyboard shortcuts managed by libcosmic.
    KeyboardNav(keyboard_nav::Action),
    /// Requests to maximize the window.
    Maximize,
    /// Requests to minimize the window.
    Minimize,
    /// Activates a navigation element from the nav bar.
    NavBar(nav_bar::Id),
    /// Activates a context menu for an item from the nav bar.
    NavBarContext(nav_bar::Id),
    /// A new window was opened.
    Opened(iced::window::Id),
    /// Set scaling factor
    ScaleFactor(f32),
    /// Show the window menu
    ShowWindowMenu,
    /// Tracks updates to window suggested size.
    #[cfg(feature = "applet")]
    SuggestedBounds(Option<iced::Size>),
    /// Settings of the panel this applet is embedded in changed.
    #[cfg(all(feature = "applet", wayland_platform))]
    AppletSettings(iced::event::wayland::PanelAppletSettings),
    /// Notifies that a surface was closed.
    /// Any data relating to the surface should be cleaned up.
    SurfaceClosed(iced::window::Id),
    /// Notification of system theme changes.
    SystemThemeChange(Vec<&'static str>, Theme),
    /// Notification of system theme mode changes.
    SystemThemeModeChange(Vec<&'static str>, ThemeMode),
    /// Toggles visibility of the nav bar.
    ToggleNavBar,
    /// Toolkit configuration update
    ToolkitConfig(CosmicTk),
    /// Window focus lost
    Unfocus(iced::window::Id),
    /// Windowing system initialized
    WindowingSystemInitialized,
    /// Blur support enabled
    BlurEnabled,
    /// Updates the window maximized state
    WindowMaximized(iced::window::Id, bool),
    /// Updates the tracked window geometry.
    WindowResize(iced::window::Id, f32, f32),
    /// Tracks updates to window state.
    #[cfg(wayland_platform)]
    WindowState(iced::window::Id, WindowState),
    /// Capabilities the window manager supports
    #[cfg(wayland_platform)]
    WmCapabilities(iced::window::Id, WindowManagerCapabilities),
    #[cfg(xdg_portal)]
    DesktopSettings(crate::theme::portal::Desktop),
}
