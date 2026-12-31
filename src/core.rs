// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;

use crate::widget::nav_bar;
use crate::{Theme, theme};
use cosmic_config::CosmicConfigEntry;
use cosmic_theme::ThemeMode;
use enumflags2::{self, BitFlags, bitflags};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{Limits, Size, window};
use iced_core::window::Id;
use palette::Srgba;
use slotmap::Key;

const BORDER_PADDING: f32 = 8.0;
const MIN_CONTENT_WIDTH: f32 = 360.0;
const MIN_CONTEXT_WIDTH: f32 = 344.0;
const NAV_BAR_WIDTH: f32 = 280.0;

fn panel_animation(show: bool) -> Animation<bool> {
    Animation::new(show).quick().easing(Easing::EaseInOutQuint)
}

/// Status of the nav bar and its panels.
#[derive(Clone)]
pub struct NavBar {
    active: bool,
    context_id: crate::widget::nav_bar::Id,
    toggled: bool,
    toggled_condensed: bool,
    expanded: Animation<bool>,
}

/// COSMIC-specific settings for windows.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone)]
pub struct Window {
    /// Label to display as header bar title.
    pub header_title: String,
    pub use_template: bool,
    pub content_container: bool,
    pub context_is_overlay: bool,
    pub sharp_corners: bool,
    pub(self) show_context: bool,
    pub show_headerbar: bool,
    pub show_window_menu: bool,
    pub show_close: bool,
    pub show_maximize: bool,
    pub show_minimize: bool,
    pub is_maximized: bool,
    pub border_padding: Option<u16>,
    height: f32,
    width: f32,
}

#[bitflags]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Auto {
    /// Automatically apply effect to regular windows
    Window,
    /// Automatically apply effect to popups
    Popup,
    /// Automatically apply effect to system interface elements (layer shell surfaces)
    System,
}

/// COSMIC-specific application settings
#[derive(Clone)]
pub struct Core {
    /// Enables debug features in cosmic/iced.
    pub debug: bool,

    /// Whether the window is too small for the nav bar + main content.
    is_condensed: bool,

    /// Enables built in keyboard navigation
    pub(super) keyboard_nav: bool,

    /// Current status of the nav bar panel.
    nav_bar: NavBar,

    /// Animated visibility of the nav bar.
    nav_animation: Animation<bool>,

    /// Animated visibility of the context drawer.
    context_animation: Animation<bool>,

    /// The frame the animations are drawn at. Fixed between frames, so
    /// a view rebuilt within one frame lays out the same.
    animation_frame: Instant,

    /// Scaling factor used by the application
    scale_factor: f32,

    /// Window focus state
    pub(super) focused_window: Vec<window::Id>,

    pub(super) theme_sub_counter: u64,
    /// Last known system theme
    pub(super) system_theme: Theme,

    /// Configured theme mode
    pub(super) system_theme_mode: ThemeMode,

    pub(super) portal_is_dark: Option<bool>,

    pub(super) portal_accent: Option<Srgba>,

    pub(super) portal_is_high_contrast: Option<bool>,

    pub(super) title: HashMap<Id, String>,

    pub window: Window,

    #[cfg(feature = "applet")]
    pub applet: crate::applet::Context,

    #[cfg(all(feature = "single-instance", free_unix))]
    pub(crate) single_instance: bool,

    #[cfg(all(feature = "dbus-config", target_os = "linux"))]
    pub(crate) settings_daemon:
        Option<cosmic_settings_daemon_zbus::CosmicSettingsDaemonProxy<'static>>,

    pub(crate) main_window: Option<window::Id>,

    pub(crate) exit_on_main_window_closed: bool,

    pub(crate) menu_bars: HashMap<crate::widget::Id, (Limits, Size)>,

    pub(crate) auto_blur: BitFlags<Auto>,

    pub(crate) auto_corner_radius: BitFlags<Auto>,

    pub(crate) app_type: AppType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppType {
    /// A regular application
    Window,
    /// A system application
    System,
    /// An applet
    Applet,
}

impl Default for Core {
    fn default() -> Self {
        Self {
            debug: false,
            is_condensed: false,
            keyboard_nav: true,
            nav_bar: NavBar {
                active: true,
                context_id: crate::widget::nav_bar::Id::null(),
                toggled: true,
                toggled_condensed: false,
                expanded: panel_animation(false),
            },
            nav_animation: panel_animation(true),
            context_animation: panel_animation(false),
            animation_frame: Instant::now(),
            scale_factor: 1.0,
            title: HashMap::new(),
            theme_sub_counter: 0,
            system_theme: crate::theme::active(),
            system_theme_mode: ThemeMode::config()
                .map(|c| {
                    ThemeMode::get_entry(&c).unwrap_or_else(|(errors, mode)| {
                        for why in errors.into_iter().filter(cosmic_config::Error::is_err) {
                            tracing::error!(?why, "ThemeMode config entry error");
                        }
                        mode
                    })
                })
                .unwrap_or_default(),
            window: Window {
                header_title: String::new(),
                use_template: true,
                content_container: true,
                context_is_overlay: true,
                sharp_corners: false,
                show_context: false,
                show_headerbar: true,
                show_close: true,
                show_maximize: true,
                show_minimize: true,
                show_window_menu: false,
                is_maximized: false,
                height: 0.,
                width: 0.,
                border_padding: None,
            },
            focused_window: Vec::new(),
            #[cfg(feature = "applet")]
            applet: crate::applet::Context::default(),
            #[cfg(all(feature = "single-instance", free_unix))]
            single_instance: false,
            #[cfg(all(feature = "dbus-config", target_os = "linux"))]
            settings_daemon: None,
            portal_is_dark: None,
            portal_accent: None,
            portal_is_high_contrast: None,
            main_window: None,
            exit_on_main_window_closed: true,
            menu_bars: HashMap::new(),
            auto_blur: Auto::System | Auto::Popup | Auto::Window,
            auto_corner_radius: Auto::System | Auto::Popup | Auto::Window,
            app_type: AppType::Window,
        }
    }
}

impl Core {
    /// Whether the window is too small for the nav bar + main content.
    #[must_use]
    #[inline]
    pub const fn is_condensed(&self) -> bool {
        self.is_condensed
    }

    /// The scaling factor used by the application.
    #[must_use]
    #[inline]
    pub const fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    /// Enable or disable keyboard navigation
    #[inline]
    pub const fn set_keyboard_nav(&mut self, enabled: bool) {
        self.keyboard_nav = enabled;
    }

    /// Enable or disable keyboard navigation
    #[must_use]
    #[inline]
    pub const fn keyboard_nav(&self) -> bool {
        self.keyboard_nav
    }

    /// Changes the scaling factor used by the application.
    #[cold]
    pub(crate) fn set_scale_factor(&mut self, factor: f32) {
        self.scale_factor = factor;
        self.is_condensed_update();
    }

    /// Set header bar title
    #[inline]
    pub fn set_header_title(&mut self, title: String) {
        self.window.header_title = title;
    }

    #[inline]
    /// Whether to show or hide the main window's content.
    pub(crate) fn show_content(&self) -> bool {
        !self.is_condensed || !self.nav_bar.toggled_condensed
    }

    #[allow(clippy::cast_precision_loss)]
    /// Call this whenever the scaling factor or window width has changed.
    fn is_condensed_update(&mut self) {
        let mut breakpoint = BORDER_PADDING + NAV_BAR_WIDTH + MIN_CONTENT_WIDTH;
        //TODO: the app may return an empty context drawer even if show_context is true
        if self.window.show_context && !self.window.context_is_overlay {
            breakpoint += MIN_CONTEXT_WIDTH + BORDER_PADDING;
        };
        let was_condensed = self.is_condensed;
        self.is_condensed = (breakpoint * self.scale_factor) > self.window.width;
        if self.is_condensed && !was_condensed {
            self.nav_bar.toggled_condensed = false;
        } else if was_condensed && !self.is_condensed {
            if self.nav_bar.toggled_condensed {
                self.nav_bar.toggled = true;
                let now = self.start_animation();
                self.nav_bar.expanded.go_mut(false, now);
            } else {
                self.nav_bar.expanded = panel_animation(false);
            }
        }
        self.nav_bar_update();
    }

    #[must_use]
    pub(crate) fn border_padding(&self) -> u16 {
        self.window
            .border_padding
            .unwrap_or(if self.window.is_maximized { 8 } else { 7 })
    }

    /// Recommended horizontal padding for main window content
    #[must_use]
    pub(crate) fn horizontal_padding(&self) -> u16 {
        let cosmic_theme::Spacing {
            space_xl,
            space_l,
            space_s,
            ..
        } = theme::spacing();
        let window_width = self.window.width / self.scale_factor;
        let padding = if self.is_condensed {
            if window_width > MIN_CONTENT_WIDTH {
                space_l
            } else {
                space_s
            }
        } else {
            let has_nav = self.nav_bar.active;
            let mut content_width = window_width;
            if has_nav {
                content_width -= NAV_BAR_WIDTH + BORDER_PADDING;
            }
            //TODO: the app may return an empty context drawer even if show_context is true
            if self.window.show_context && !self.window.context_is_overlay {
                content_width -= self.context_width(self.panel_progress().0) + BORDER_PADDING;
            }
            if content_width > 456.0 {
                space_xl
            } else {
                space_s
            }
        };
        // border padding is included in horizontal padding in the designs, so subtract it here
        padding.saturating_sub(BORDER_PADDING as u16)
    }

    #[inline]
    fn condensed_conflict(&self) -> bool {
        // There is a conflict if the view is condensed and both the nav bar and context drawer are open on the same layer
        self.is_condensed
            && self.nav_bar.toggled_condensed
            && self.window.show_context
            && !self.window.context_is_overlay
    }

    #[inline]
    pub(crate) fn context_width(&self, nav_progress: f32) -> f32 {
        let window_width = self.window.width / self.scale_factor;

        // Content width (360px) + padding (8px), plus the nav bar's width
        // while it is sliding in or out.
        let reserved_width = MIN_CONTENT_WIDTH
            + BORDER_PADDING
            + (NAV_BAR_WIDTH + BORDER_PADDING) * nav_progress.clamp(0.0, 1.0);

        #[allow(clippy::manual_clamp)]
        // This logic is to ensure the context drawer does not take up too much of the content's space
        // The minimum width is 344px and the maximum width is 480px
        // We want to keep the content at least 360px until going down to the minimum width
        (window_width - reserved_width)
            .min(480.0)
            .max(MIN_CONTEXT_WIDTH)
    }

    /// Maximum width of the nav bar, with interpolation for condensed transitions
    #[must_use]
    pub(crate) fn nav_bar_max_width(&self) -> f32 {
        let window_width = self.window.width / self.scale_factor;
        let expanded = self
            .nav_bar
            .expanded
            .interpolate(0.0, 1.0, self.animation_frame);
        NAV_BAR_WIDTH + (window_width - NAV_BAR_WIDTH).max(0.0) * expanded
    }

    /// Samples the nav bar and context drawer progress at the current frame.
    #[must_use]
    #[inline]
    pub(crate) fn panel_progress(&self) -> (f32, f32) {
        let now = self.animation_frame;
        (
            self.nav_animation.interpolate(0.0, 1.0, now),
            self.context_animation.interpolate(0.0, 1.0, now),
        )
    }

    /// Advances the panel animations to a new frame.
    #[inline]
    pub(crate) const fn set_animation_frame(&mut self, at: Instant) {
        self.animation_frame = at;
    }

    /// Returns the instant the animation begins at.
    #[inline]
    fn start_animation(&mut self) -> Instant {
        self.animation_frame = Instant::now();
        self.animation_frame
    }

    /// Whether either panel is currently animating.
    #[must_use]
    #[inline]
    pub(crate) fn animations_active(&self) -> bool {
        let now = self.animation_frame;
        self.nav_animation.is_animating(now)
            || self.nav_bar.expanded.is_animating(now)
            || self.context_animation.is_animating(now)
    }

    /// Starts animations for core fields that apps changed directly.
    ///
    /// `set_show_context` and the nav-bar setters update the animation targets
    /// themselves, but `window.show_context` is a public field that apps have
    /// historically toggled directly. Reconciling here keeps those apps working.
    #[inline]
    pub(crate) fn sync_animations(&mut self, now: Instant) {
        if self.nav_animation.value() != self.nav_bar.active {
            self.nav_animation.go_mut(self.nav_bar.active, now);
        }
        if self.context_animation.value() != self.window.show_context {
            self.context_animation.go_mut(self.window.show_context, now);
        }
    }

    /// Discards any animation started while applying initial settings.
    #[inline]
    pub(crate) fn reset_animations(&mut self) {
        self.nav_animation = panel_animation(self.nav_bar.active);
        self.context_animation = panel_animation(self.window.show_context);
    }

    #[inline]
    pub const fn show_context(&self) -> bool {
        self.window.show_context
    }

    #[cold]
    pub fn set_show_context(&mut self, show: bool) {
        self.window.show_context = show;
        let now = self.start_animation();
        self.context_animation.go_mut(show, now);
        self.is_condensed_update();
        // Ensure nav bar is closed if condensed view and context drawer is opened
        if self.condensed_conflict() {
            self.nav_bar.toggled_condensed = false;
            self.is_condensed_update();
        }
    }

    #[inline]
    pub fn toggle_show_context(&mut self) {
        self.set_show_context(!self.show_context());
    }

    #[inline]
    pub fn main_window_is(&self, id: iced::window::Id) -> bool {
        self.main_window_id().is_some_and(|main_id| main_id == id)
    }

    /// Whether the nav panel is visible or not
    #[must_use]
    #[inline]
    pub const fn nav_bar_active(&self) -> bool {
        self.nav_bar.active
    }

    #[inline]
    pub fn nav_bar_toggle(&mut self) {
        self.nav_bar_set_toggled(!self.nav_bar.active);
    }

    #[inline]
    pub(crate) const fn nav_bar_context(&self) -> nav_bar::Id {
        self.nav_bar.context_id
    }

    #[inline]
    pub(crate) fn nav_bar_set_context(&mut self, id: nav_bar::Id) {
        self.nav_bar.context_id = id;
    }

    #[inline]
    pub fn nav_bar_set_toggled(&mut self, toggled: bool) {
        if self.is_condensed {
            self.nav_bar_set_toggled_condensed(toggled);
        } else {
            self.nav_bar.toggled = toggled;
            self.nav_bar_update();
        }
    }

    #[cold]
    pub(crate) fn nav_bar_set_toggled_condensed(&mut self, toggled: bool) {
        if toggled {
            self.nav_bar.expanded = panel_animation(true);
        }
        self.nav_bar.toggled_condensed = toggled;
        self.nav_bar_update();
        // Ensure context drawer is closed if condensed view and nav bar is opened
        if self.condensed_conflict() {
            self.window.show_context = false;
            let now = self.start_animation();
            self.context_animation.go_mut(false, now);
            self.is_condensed_update();
        }
    }

    #[inline]
    pub(crate) fn nav_bar_update(&mut self) {
        self.nav_bar.active = if self.is_condensed {
            self.nav_bar.toggled_condensed
        } else {
            self.nav_bar.toggled
        };
        let now = self.start_animation();
        self.nav_animation.go_mut(self.nav_bar.active, now);
    }

    #[inline]
    /// Set the height of the main window.
    pub(crate) const fn set_window_height(&mut self, new_height: f32) {
        self.window.height = new_height;
    }

    #[inline]
    /// Set the width of the main window.
    pub(crate) fn set_window_width(&mut self, new_width: f32) {
        self.window.width = new_width;
        self.is_condensed_update();
    }

    #[inline]
    /// Get the current system theme
    pub const fn system_theme(&self) -> &Theme {
        &self.system_theme
    }

    #[inline]
    #[must_use]
    /// Get the current system theme mode
    pub const fn system_theme_mode(&self) -> ThemeMode {
        self.system_theme_mode
    }

    pub fn watch_config<
        T: CosmicConfigEntry + Send + Sync + Default + 'static + Clone + PartialEq,
    >(
        &self,
        config_id: &'static str,
    ) -> iced::Subscription<cosmic_config::Update<T>> {
        #[cfg(all(feature = "dbus-config", target_os = "linux"))]
        if let Some(settings_daemon) = self.settings_daemon.as_ref() {
            return cosmic_config::dbus::watcher_subscription(
                settings_daemon.clone(),
                config_id,
                false,
            );
        }
        cosmic_config::config_subscription(
            std::any::TypeId::of::<T>(),
            std::borrow::Cow::Borrowed(config_id),
            T::VERSION,
        )
    }

    pub fn watch_state<
        T: CosmicConfigEntry + Send + Sync + Default + 'static + Clone + PartialEq,
    >(
        &self,
        state_id: &'static str,
    ) -> iced::Subscription<cosmic_config::Update<T>> {
        #[cfg(all(feature = "dbus-config", target_os = "linux"))]
        if let Some(settings_daemon) = self.settings_daemon.as_ref() {
            return cosmic_config::dbus::watcher_subscription(
                settings_daemon.clone(),
                state_id,
                true,
            );
        }
        cosmic_config::config_subscription(
            std::any::TypeId::of::<T>(),
            std::borrow::Cow::Borrowed(state_id),
            T::VERSION,
        )
    }

    /// Get the current focused window if it exists
    #[must_use]
    #[inline]
    pub fn focused_window(&self) -> Option<window::Id> {
        self.focused_window.last().copied()
    }

    /// Get the current focus chain of windows
    #[must_use]
    #[inline]
    pub fn focus_chain(&self) -> &[window::Id] {
        &self.focused_window
    }

    /// Whether the application should use a dark theme, according to the system
    #[must_use]
    #[inline]
    pub fn system_is_dark(&self) -> bool {
        self.portal_is_dark
            .unwrap_or(self.system_theme_mode.is_dark)
    }

    /// The [`Id`] of the main window
    #[must_use]
    #[inline]
    pub fn main_window_id(&self) -> Option<window::Id> {
        self.main_window.filter(|id| iced::window::Id::NONE != *id)
    }

    /// Reset the tracked main window to a new value
    #[inline]
    pub fn set_main_window_id(&mut self, mut id: Option<window::Id>) -> Option<window::Id> {
        std::mem::swap(&mut self.main_window, &mut id);
        id
    }

    #[cfg(feature = "winit")]
    pub fn drag<M: Send + 'static>(&self, id: Option<window::Id>) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };
        crate::command::drag(id)
    }

    #[cfg(feature = "winit")]
    pub fn maximize<M: Send + 'static>(
        &self,
        id: Option<window::Id>,
        maximized: bool,
    ) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };
        crate::command::maximize(id, maximized)
    }

    #[cfg(feature = "winit")]
    pub fn minimize<M: Send + 'static>(&self, id: Option<window::Id>) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };
        crate::command::minimize(id)
    }

    #[cfg(feature = "winit")]
    pub fn set_title<M: Send + 'static>(
        &self,
        id: Option<window::Id>,
        title: String,
    ) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };
        crate::command::set_title(id, title)
    }

    #[cfg(feature = "winit")]
    pub fn set_windowed<M: Send + 'static>(&self, id: Option<window::Id>) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };
        crate::command::set_windowed(id)
    }

    #[cfg(feature = "winit")]
    pub fn toggle_maximize<M: Send + 'static>(
        &self,
        id: Option<window::Id>,
    ) -> crate::app::Task<M> {
        let Some(id) = id.or(self.main_window) else {
            return iced::Task::none();
        };

        crate::command::toggle_maximize(id)
    }

    #[cfg(wayland_platform)]
    pub fn sync_window_border_radii_to_theme(&self) -> bool {
        match self.app_type {
            AppType::Window => self.auto_corner_radius.contains(Auto::Window),
            AppType::System => self.auto_corner_radius.contains(Auto::System),
            AppType::Applet => false,
        }
    }

    pub fn set_auto_blur(&mut self, auto_blur: BitFlags<Auto>) {
        self.auto_blur = auto_blur;
    }

    pub fn auto_blur(&self) -> BitFlags<Auto> {
        self.auto_blur
    }

    /// Whether the active theme's frosted (blur) styling should apply to this
    /// app's surfaces.
    #[must_use]
    pub fn frosted(&self, theme: &cosmic_theme::Theme) -> bool {
        if self.auto_blur.is_empty() {
            return false;
        }
        match self.app_type {
            AppType::Window => theme.frosted_windows,
            AppType::System => theme.frosted_system_interface,
            AppType::Applet => theme.frosted_applets,
        }
    }

    pub fn set_auto_corner_radius(&mut self, auto_corner_radius: BitFlags<Auto>) {
        self.auto_corner_radius = auto_corner_radius;
    }

    pub fn auto_corner_radius(&self) -> BitFlags<Auto> {
        self.auto_corner_radius
    }

    pub fn set_app_type(&mut self, app_type: AppType) {
        self.app_type = app_type;
    }

    pub fn app_type(&self) -> AppType {
        self.app_type
    }

    #[must_use]
    #[cfg(feature = "winit")]
    pub fn blur(
        &self,
        theme: &Theme,
        surface_id_wrapper: Option<iced_winit::SurfaceIdWrapper>,
    ) -> bool {
        use iced_winit::SurfaceIdWrapper;
        let theme = theme.cosmic();
        match surface_id_wrapper {
            Some(SurfaceIdWrapper::LayerSurface(_)) => {
                theme.frosted_system_interface && self.auto_blur.contains(Auto::System)
            }
            Some(SurfaceIdWrapper::Window(_)) => {
                theme.frosted_windows && self.auto_blur.contains(Auto::Window)
            }
            Some(SurfaceIdWrapper::Popup(_)) => {
                self.auto_blur.contains(Auto::Popup)
                    && match self.app_type {
                        AppType::Window => theme.frosted_windows,
                        AppType::System => theme.frosted_system_interface,
                        AppType::Applet => theme.frosted_applets,
                    }
            }
            None => match self.app_type {
                AppType::Window => theme.frosted_windows && self.auto_blur.contains(Auto::Window),
                AppType::System => {
                    theme.frosted_system_interface && self.auto_blur.contains(Auto::System)
                }
                AppType::Applet => false,
            },
            _ => false,
        }
    }

    /// Calculate suggested corners for each app type main window
    #[must_use]
    #[cfg(wayland_platform)]
    pub fn corners(
        &self,
        theme: &Theme,
        rounded: bool,
    ) -> Option<iced_runtime::platform_specific::wayland::CornerRadius> {
        if !self.sync_window_border_radii_to_theme() {
            return None;
        }
        let theme = theme.cosmic();
        let ret = if let AppType::Applet = self.app_type {
            let radius_l = theme.radius_l();
            iced_runtime::platform_specific::wayland::CornerRadius {
                top_left: radius_l[0].round() as u32,
                top_right: radius_l[1].round() as u32,
                bottom_right: radius_l[2].round() as u32,
                bottom_left: radius_l[3].round() as u32,
            }
        } else if let AppType::Window = self.app_type
            && !rounded
        {
            let radius_0 = theme.radius_0();
            iced_runtime::platform_specific::wayland::CornerRadius {
                top_left: radius_0[0].round() as u32,
                top_right: radius_0[1].round() as u32,
                bottom_right: radius_0[2].round() as u32,
                bottom_left: radius_0[3].round() as u32,
            }
        } else {
            let radius_s = theme.radius_s().map(|x| if x < 4.0 { x } else { x + 4.0 });
            iced_runtime::platform_specific::wayland::CornerRadius {
                top_left: radius_s[0].round() as u32,
                top_right: radius_s[1].round() as u32,
                bottom_right: radius_s[2].round() as u32,
                bottom_left: radius_s[3].round() as u32,
            }
        };
        Some(ret)
    }
}
