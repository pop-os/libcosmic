// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

//! Widgets for selecting colors with a color picker.

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::Element;
use crate::theme::iced::Slider;
use crate::theme::{Button, THEME, Theme};
use crate::widget::button::Catalog;
use crate::widget::segmented_button::Entity;
use crate::widget::{container, slider};
use derive_setters::Setters;
use iced::Task;
use iced_core::event::Event;
use iced_core::gradient::{ColorStop, Linear};
use iced_core::renderer::Quad;
use iced_core::widget::{Tree, tree};
use iced_core::{
    Background, Border, Clipboard, Color, Layout, Length, Radians, Rectangle, Renderer, Shadow,
    Shell, Size, Vector, Widget, layout, mouse, renderer,
};

use iced_widget::slider::HandleShape;
use iced_widget::space::{horizontal, vertical};
use iced_widget::{Row, canvas, column, row, scrollable};
use palette::{FromColor, RgbHue};

mod checkerboard;
pub use checkerboard::Checkerboard;

use super::divider::horizontal;
use super::icon::{self, from_name};
use super::segmented_button::{self, SingleSelect};
use super::{Icon, button, segmented_control, text, text_input, tooltip};

#[doc(inline)]
pub use ColorPickerModel as Model;

pub const MAX_RECENT: usize = 20;

mod private {
    pub trait Sealed {}
    impl Sealed for palette::Hsv {}
    impl Sealed for palette::Hsva {}
}

/// The color a picker works in, [`palette::Hsv`], the default, for opaque
/// colors, or [`palette::Hsva`] for colors that carry opacity. It is the color
/// [`ColorPickerUpdate::ActiveColor`] holds, so an app that turns alpha on
/// cannot read that color and drop its opacity without the compiler saying so.
pub trait PickerColor: private::Sealed + Copy + std::fmt::Debug + 'static {
    #[doc(hidden)]
    const HAS_ALPHA: bool;
    #[doc(hidden)]
    fn join(color: palette::Hsv, alpha: f32) -> Self;
    #[doc(hidden)]
    fn split(self) -> (palette::Hsv, f32);
}

impl PickerColor for palette::Hsv {
    const HAS_ALPHA: bool = false;
    fn join(color: palette::Hsv, _alpha: f32) -> Self {
        color
    }
    fn split(self) -> (palette::Hsv, f32) {
        (self, 1.0)
    }
}

impl PickerColor for palette::Hsva {
    const HAS_ALPHA: bool = true;
    fn join(color: palette::Hsv, alpha: f32) -> Self {
        palette::Hsva { color, alpha }
    }
    fn split(self) -> (palette::Hsv, f32) {
        (self.color, self.alpha)
    }
}

#[derive(Debug, Clone)]
pub enum ColorPickerUpdate<C: PickerColor = palette::Hsv> {
    ActiveColor(C),
    ActionFinished,
    Input(String),
    AppliedColor,
    Reset,
    ActivateSegmented(Entity),
    Copied(Instant),
    Cancel,
    ToggleColorPicker,
}

#[derive(Setters)]
pub struct ColorPickerModel<C: PickerColor = palette::Hsv> {
    #[setters(skip)]
    segmented_model: segmented_button::Model<SingleSelect>,
    #[setters(skip)]
    active_color: palette::Hsv,
    #[setters(skip)]
    input_color: String,
    #[setters(skip)]
    applied_color: Option<Color>,
    #[setters(skip)]
    fallback_color: Option<Color>,
    #[setters(skip)]
    recent_colors: Vec<Color>,
    #[setters(skip)]
    recent_id: crate::widget::Id,
    #[setters(skip)]
    active_alpha: f32,
    active: bool,
    #[setters(skip)]
    mode: std::marker::PhantomData<C>,
    width: Length,
    height: Length,
    #[setters(skip)]
    must_clear_cache: Rc<AtomicBool>,
    #[setters(skip)]
    copied_at: Option<Instant>,
}

impl ColorPickerModel {
    #[must_use]
    pub fn new(
        hex: impl Into<Cow<'static, str>> + Clone,
        rgb: impl Into<Cow<'static, str>> + Clone,
        fallback_color: Option<Color>,
        initial_color: Option<Color>,
    ) -> Self {
        let initial = initial_color.or(fallback_color);
        let initial_srgb = palette::Srgb::from(initial.unwrap_or(Color::BLACK));
        let hsv = palette::Hsv::from_color(initial_srgb);
        Self {
            segmented_model: segmented_button::Model::builder()
                .insert(move |b| b.text(hex.clone()).activate())
                .insert(move |b| b.text(rgb.clone()))
                .build(),
            active_color: hsv,
            input_color: color_to_string(hsv, true, None),
            applied_color: initial,
            fallback_color,
            recent_colors: Vec::new(),
            recent_id: crate::widget::Id::unique(),
            active_alpha: initial.map_or(1.0, |c| c.a),
            active: false,
            mode: std::marker::PhantomData,
            width: Length::Fixed(300.0),
            height: Length::Fixed(200.0),
            must_clear_cache: Rc::new(AtomicBool::new(false)),
            copied_at: None,
        }
    }

    /// Let the picker's colors carry opacity, it shows an opacity slider, the
    /// hex and rgba input reads and writes alpha, and the applied color keeps
    /// it. Its updates are `ColorPickerUpdate<palette::Hsva>`, whose
    /// [`ActiveColor`](ColorPickerUpdate::ActiveColor) holds the opacity with
    /// the color.
    #[must_use]
    pub fn with_alpha(self) -> ColorPickerModel<palette::Hsva> {
        let input_color =
            color_to_string(self.active_color, self.is_hex(), Some(self.active_alpha));
        ColorPickerModel {
            segmented_model: self.segmented_model,
            active_color: self.active_color,
            input_color,
            applied_color: self.applied_color,
            fallback_color: self.fallback_color,
            recent_colors: self.recent_colors,
            recent_id: self.recent_id,
            active_alpha: self.active_alpha,
            active: self.active,
            mode: std::marker::PhantomData,
            width: self.width,
            height: self.height,
            must_clear_cache: self.must_clear_cache,
            copied_at: self.copied_at,
        }
    }
}

impl<C: PickerColor> ColorPickerModel<C> {
    /// Get a color picker button that displays the applied color
    ///
    pub fn picker_button<
        'a,
        Message: 'static + std::clone::Clone,
        T: Fn(ColorPickerUpdate<C>) -> Message,
    >(
        &self,
        f: T,
        icon_portion: Option<u16>,
    ) -> crate::widget::Button<'a, Message> {
        color_button(
            Some(f(ColorPickerUpdate::ToggleColorPicker)),
            self.applied_color,
            Length::FillPortion(icon_portion.unwrap_or(12)),
        )
    }

    /// Adds `new_color` as the newest recent color and says whether it did. One
    /// already in the row keeps its place, so picking a recent color does not
    /// shuffle the row under the pointer. Compared as 8-bit, since a color
    /// comes back from the picker's HSV a hair off.
    fn update_recent_colors(&mut self, new_color: Color) -> bool {
        let known = self
            .recent_colors
            .iter()
            .any(|c| c.into_rgba8() == new_color.into_rgba8());
        if !known {
            self.recent_colors.insert(0, new_color);
            self.recent_colors.truncate(MAX_RECENT);
        }
        !known
    }

    pub fn update<Message>(&mut self, update: ColorPickerUpdate<C>) -> Task<Message> {
        match update {
            ColorPickerUpdate::ActiveColor(c) => {
                self.must_clear_cache.store(true, Ordering::SeqCst);
                let (color, alpha) = c.split();
                self.active_color = color;
                self.active_alpha = alpha.clamp(0.0, 1.0);
                self.input_color = color_to_string(self.active_color, self.is_hex(), self.alpha());
                self.copied_at = None;
            }
            ColorPickerUpdate::AppliedColor | ColorPickerUpdate::ActionFinished => {
                let color = self.get_active_color();
                let mut added = false;
                if let Some(previous) = self.applied_color.take() {
                    added |= self.update_recent_colors(previous);
                }
                added |= self.update_recent_colors(color);
                self.applied_color = Some(color);
                // A drag only applies the color and the picker stays
                // open for more picking. Only confirming closes it.
                if matches!(update, ColorPickerUpdate::AppliedColor) {
                    self.active = false;
                }
                // The newest recent color is first, so bring it into view.
                if added {
                    return iced_widget::scrollable::snap_to(
                        self.recent_id.clone(),
                        iced_widget::scrollable::RelativeOffset {
                            x: Some(0.0),
                            y: None,
                        },
                    );
                }
            }
            ColorPickerUpdate::ActivateSegmented(e) => {
                self.segmented_model.activate(e);
                self.input_color = color_to_string(self.active_color, self.is_hex(), self.alpha());
                self.copied_at = None;
            }
            ColorPickerUpdate::Copied(t) => {
                self.copied_at = Some(t);

                return iced::clipboard::write(self.input_color.clone());
            }
            ColorPickerUpdate::Reset => {
                self.must_clear_cache.store(true, Ordering::SeqCst);

                let initial_srgb = palette::Srgb::from(self.fallback_color.unwrap_or(Color::BLACK));
                let hsv = palette::Hsv::from_color(initial_srgb);
                self.active_color = hsv;
                self.active_alpha = self.fallback_color.map_or(1.0, |c| c.a);
                self.applied_color = self.fallback_color;
                self.copied_at = None;
            }
            ColorPickerUpdate::Cancel => {
                self.must_clear_cache.store(true, Ordering::SeqCst);

                self.active = false;
                self.copied_at = None;
            }
            ColorPickerUpdate::Input(c) => {
                self.must_clear_cache.store(true, Ordering::SeqCst);

                self.input_color = c;
                self.copied_at = None;
                // parse as rgba or hex and update active color
                if let Ok(c) = self.input_color.parse::<css_color::Srgb>() {
                    self.active_color =
                        palette::Hsv::from_color(palette::Srgb::new(c.red, c.green, c.blue));
                    if C::HAS_ALPHA {
                        self.active_alpha = c.alpha;
                    }
                }
            }
            ColorPickerUpdate::ToggleColorPicker => {
                self.must_clear_cache.store(true, Ordering::SeqCst);
                self.active = !self.active;
                self.copied_at = None;
            }
        }
        Task::none()
    }

    #[must_use]
    pub fn is_hex(&self) -> bool {
        self.segmented_model.position(self.segmented_model.active()) == Some(0)
    }

    /// Get whether or not the picker should be visible
    #[must_use]
    pub fn get_is_active(&self) -> bool {
        self.active
    }

    /// Get the applied color of the picker
    #[must_use]
    pub fn get_applied_color(&self) -> Option<Color> {
        self.applied_color
    }

    /// Get the recently applied colors, newest first.
    #[must_use]
    pub fn recent_colors(&self) -> &[Color] {
        &self.recent_colors
    }

    /// Replace the recent colors, newest first, for example with ones an app
    /// saved. Only the first [`MAX_RECENT`] are kept.
    pub fn set_recent_colors(&mut self, colors: impl IntoIterator<Item = Color>) {
        self.recent_colors = colors.into_iter().take(MAX_RECENT).collect();
    }

    /// Get the color under the picker's handles, applied or not. It changes
    /// on every move of a drag, so apps can preview it live.
    #[must_use]
    pub fn get_active_color(&self) -> Color {
        let color = Color::from(palette::Srgb::from_color(self.active_color));
        Color {
            a: self.alpha().unwrap_or(1.0),
            ..color
        }
    }

    /// The active opacity, if alpha is enabled.
    fn alpha(&self) -> Option<f32> {
        C::HAS_ALPHA.then_some(self.active_alpha)
    }

    #[must_use]
    pub fn builder<Message>(
        &self,
        on_update: fn(ColorPickerUpdate<C>) -> Message,
    ) -> ColorPickerBuilder<'_, Message, C> {
        ColorPickerBuilder {
            model: &self.segmented_model,
            active_color: self.active_color,
            alpha: self.alpha(),
            recent_colors: &self.recent_colors,
            recent_id: self.recent_id.clone(),
            on_update,
            width: self.width,
            height: self.height,
            must_clear_cache: self.must_clear_cache.clone(),
            input_color: &self.input_color,
            reset_label: None,
            save_label: None,
            cancel_label: None,
            presets: None,
            copied_at: self.copied_at,
        }
    }
}

#[derive(Setters, Clone)]
pub struct ColorPickerBuilder<'a, Message, C: PickerColor = palette::Hsv> {
    #[setters(skip)]
    model: &'a segmented_button::Model<SingleSelect>,
    #[setters(skip)]
    active_color: palette::Hsv,
    #[setters(skip)]
    alpha: Option<f32>,
    #[setters(skip)]
    input_color: &'a str,
    #[setters(skip)]
    on_update: fn(ColorPickerUpdate<C>) -> Message,
    #[setters(skip)]
    recent_colors: &'a Vec<Color>,
    #[setters(skip)]
    recent_id: crate::widget::Id,
    #[setters(skip)]
    must_clear_cache: Rc<AtomicBool>,
    #[setters(skip)]
    copied_at: Option<Instant>,
    // can be set
    width: Length,
    height: Length,
    #[setters(strip_option, into)]
    reset_label: Option<Cow<'a, str>>,
    #[setters(strip_option, into)]
    save_label: Option<Cow<'a, str>>,
    #[setters(strip_option, into)]
    cancel_label: Option<Cow<'a, str>>,
    /// A label and the colors offered under it
    #[setters(skip)]
    presets: Option<(Cow<'a, str>, &'a [Color])>,
}

impl<'a, Message, C: PickerColor> ColorPickerBuilder<'a, Message, C>
where
    Message: Clone + 'static,
{
    /// Offers `colors` to pick from under `label`, above the recent colors.
    /// The section is left out while the list is empty.
    #[must_use]
    pub fn presets(mut self, label: impl Into<Cow<'a, str>>, colors: &'a [Color]) -> Self {
        self.presets = Some((label.into(), colors));
        self
    }

    #[allow(clippy::too_many_lines)]
    pub fn build<T: Into<Cow<'a, str>> + 'a>(
        mut self,
        recent_colors_label: T,
        copy_to_clipboard_label: T,
        copied_to_clipboard_label: T,
    ) -> ColorPicker<'a, Message, C> {
        let on_update = self.on_update;
        let opacity = self.alpha.unwrap_or(1.0);
        let spacing = THEME.lock().unwrap().cosmic().spacing;

        let color_slider_style = Rc::new(move |t: &Theme| {
            let cosmic = t.cosmic();
            let mut a = slider::Catalog::style(t, &Slider::default(), slider::Status::Active);
            a.rail.backgrounds = (
                // active track
                Background::Gradient(iced::Gradient::Linear(
                    Linear::new(Radians(90.0)).add_stops((0..8_u8).map(|index| {
                        let offset;
                        let hue = self.active_color.hue.into_positive_degrees();
                        let new_hue: f32;
                        if hue <= f32::from(index) * 360.0 / 7.0 {
                            offset = 1.0;
                            new_hue = hue;
                        } else {
                            offset = (f32::from(index) / 7.0) * (360.0 / hue);
                            new_hue = f32::from(index) * 360.0 / 7.0;
                        }
                        ColorStop {
                            color: Color::from(palette::Srgba::from_color(
                                palette::Hsv::new_srgb_const(RgbHue::new(new_hue), 1.0, 1.0),
                            )),
                            offset,
                        }
                    })),
                )),
                // inactive track
                Background::Gradient(iced::Gradient::Linear(
                    Linear::new(Radians(90.0)).add_stops((0..8_u8).map(|index| {
                        let offset;
                        let hue = self.active_color.hue.into_positive_degrees();
                        let new_hue: f32;
                        if hue >= f32::from(index) * 360.0 / 7.0 {
                            offset = 0.0;
                            new_hue = hue;
                        } else {
                            offset =
                                ((f32::from(index) / 7.0) - (hue / 360.0)) / (1.0 - (hue / 360.0));
                            new_hue = f32::from(index) * 360.0 / 7.0;
                        }
                        ColorStop {
                            color: Color::from(palette::Srgba::from_color(
                                palette::Hsv::new_srgb_const(RgbHue::new(new_hue), 1.0, 1.0),
                            )),
                            offset,
                        }
                    })),
                )),
            );
            a.rail.width = 8.0;
            a.handle.background = Background::Color(Color::from(palette::Srgba::from_color(
                palette::Hsv::new_srgb_const(self.active_color.hue, 1.0, 1.0),
            )));
            a.handle.shape = HandleShape::Circle { radius: 8.0 };
            a.handle.border_color = cosmic.palette.neutral_10.into();
            a.handle.border_width = 4.0;
            a
        });

        // Opacity of the active color, from transparent to opaque.
        let alpha_slider = self.alpha.map(|alpha| {
            let opaque = Color::from(palette::Srgb::from_color(self.active_color));
            let style = Rc::new(move |t: &Theme| {
                let cosmic = t.cosmic();
                let mut a = slider::Catalog::style(t, &Slider::default(), slider::Status::Active);
                // The rail is drawn in two parts, each with its own gradient, up
                // to the handle, and after it. Each covers its share of the fade.
                let fade = |from: f32, to: f32| {
                    Background::Gradient(iced::Gradient::Linear(
                        Linear::new(Radians(90.0))
                            .add_stop(0.0, Color { a: from, ..opaque })
                            .add_stop(1.0, Color { a: to, ..opaque }),
                    ))
                };
                a.rail.backgrounds = (fade(0.0, alpha), fade(alpha, 1.0));
                a.rail.width = ALPHA_RAIL;
                a.rail.border.radius = (ALPHA_RAIL / 2.0).into();
                a.handle.background = Background::Color(opaque);
                a.handle.shape = HandleShape::Circle { radius: 8.0 };
                a.handle.border_color = cosmic.palette.neutral_10.into();
                a.handle.border_width = 4.0;
                a
            });
            let slider = slider(0.0..=1.0, alpha, move |v| {
                on_update(ColorPickerUpdate::ActiveColor(C::join(
                    self.active_color,
                    v,
                )))
            })
            .on_release(on_update(ColorPickerUpdate::ActionFinished))
            .class(Slider::Custom {
                active: style.clone(),
                hovered: style.clone(),
                dragging: style,
            })
            .step(0.01_f32)
            .width(self.width)
            .handle_height(16)
            .handle_width(16);
            let checker = container(
                canvas(Checkerboard {
                    cell: ALPHA_RAIL / 2.0,
                    radius: ALPHA_RAIL / 2.0,
                    inset: 0.0,
                    color: None,
                })
                .width(Length::Fill)
                .height(Length::Fixed(ALPHA_RAIL)),
            )
            .width(self.width)
            .padding([(16.0 - ALPHA_RAIL) / 2.0, 8.0]);
            iced_widget::stack![checker, slider]
        });

        let mut inner = column![
            // segmented buttons
            segmented_control::horizontal(self.model)
                .on_activate(Box::new(move |e| on_update(
                    ColorPickerUpdate::ActivateSegmented(e)
                )))
                .minimum_button_width(0)
                .width(self.width),
            // canvas with gradient for the current color
            // still needs the canvas and the handle to be drawn on it
            container(vertical().height(self.height))
                .width(self.width)
                .height(self.height),
            slider(
                0.0..=359.99,
                self.active_color.hue.into_positive_degrees(),
                move |v| {
                    let mut new = self.active_color;
                    new.hue = v.into();
                    on_update(ColorPickerUpdate::ActiveColor(C::join(new, opacity)))
                },
            )
            .on_release(on_update(ColorPickerUpdate::ActionFinished))
            .class(Slider::Custom {
                active: color_slider_style.clone(),
                hovered: color_slider_style.clone(),
                dragging: color_slider_style,
            })
            .step(4.0 / 17.0_f32)
            .shift_step(64.0 / 17.0_f32)
            .width(self.width)
            .handle_height(16)
            .handle_width(16),
        ]
        .push_maybe(alpha_slider)
        .push(
            text_input("", self.input_color)
                .on_input(move |s| on_update(ColorPickerUpdate::Input(s)))
                .on_paste(move |s| on_update(ColorPickerUpdate::Input(s)))
                .on_submit(move |_| on_update(ColorPickerUpdate::ActionFinished))
                // .on_unfocus(on_update(ColorPickerUpdate::ActionFinished)) Somehow this is called even when the field wasn't previously focused
                .leading_icon(
                    color_button(
                        None,
                        Some(Color {
                            a: self.alpha.unwrap_or(1.0),
                            ..Color::from(palette::Srgb::from_color(self.active_color))
                        }),
                        Length::FillPortion(12),
                    )
                    .into(),
                )
                // TODO copy paste input contents
                .trailing_icon({
                    let button = button::custom(crate::widget::icon(
                        from_name("edit-copy-symbolic").size(spacing.space_s).into(),
                    ))
                    .on_press(on_update(ColorPickerUpdate::Copied(Instant::now())))
                    .class(Button::Text);

                    match self.copied_at.take() {
                        Some(t) if Instant::now().duration_since(t) > Duration::from_secs(2) => {
                            button.into()
                        }
                        Some(_) => tooltip(
                            button,
                            text(copied_to_clipboard_label),
                            iced_widget::tooltip::Position::Bottom,
                        )
                        .into(),
                        None => tooltip(
                            button,
                            text(copy_to_clipboard_label),
                            iced_widget::tooltip::Position::Bottom,
                        )
                        .into(),
                    }
                })
                .width(self.width),
        )
        // Should we ensure the side padding is at least half the width of the handle?
        .padding([
            spacing.space_none,
            spacing.space_s,
            spacing.space_s,
            spacing.space_s,
        ])
        .spacing(spacing.space_s);

        // A row of colors to pick from. As on the color area, pressing sets the
        // color and releasing finishes.
        let width = self.width;
        let swatches = move |colors: &[Color]| {
            crate::widget::scrollable(
                Row::with_children(colors.iter().map(|c| {
                    color_button(
                        Some(on_update(ColorPickerUpdate::ActionFinished)),
                        Some(*c),
                        Length::FillPortion(12),
                    )
                    .on_press_down(on_update(ColorPickerUpdate::ActiveColor(C::join(
                        palette::Hsv::from_color(palette::Srgb::from(*c)),
                        c.a,
                    ))))
                    .into()
                }))
                .padding([0.0, 0.0, f32::from(spacing.space_m), 0.0])
                .spacing(spacing.space_xxs)
                .height(Length::Fixed(f32::from(spacing.space_s + spacing.space_m))),
            )
            .width(width)
            .direction(iced_widget::scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new(),
            ))
        };

        if let Some((label, colors)) = self.presets.take().filter(|(_, c)| !c.is_empty()) {
            inner = inner.push(horizontal::light().width(self.width));
            inner = inner.push(column![text(label), swatches(colors)].spacing(spacing.space_xxs));
        }

        // Shown even while empty, so the first applied color does not make the
        // picker grow.
        inner = inner.push(horizontal::light().width(self.width));
        inner = inner.push(
            column![text(recent_colors_label), {
                // TODO get global colors from some cache?
                // TODO how to handle overflow? should this use a grid widget for the list or a horizontal scroll and a limit for the max?
                swatches(self.recent_colors).id(self.recent_id.clone())
            }]
            .spacing(spacing.space_xxs),
        );

        if let Some(reset_to_default) = self.reset_label.take() {
            inner = inner.push(
                column![
                    horizontal::light().width(self.width),
                    button::custom(
                        text(reset_to_default)
                            .width(self.width)
                            .align_x(iced_core::Alignment::Center)
                    )
                    .width(self.width)
                    .on_press(on_update(ColorPickerUpdate::Reset))
                ]
                .spacing(spacing.space_xs)
                .width(self.width),
            );
        }
        if let (Some(save), Some(cancel)) = (self.save_label.take(), self.cancel_label.take()) {
            inner = inner.push(
                column![
                    horizontal::light().width(self.width),
                    button::custom(
                        text(cancel)
                            .width(self.width)
                            .align_x(iced_core::Alignment::Center)
                    )
                    .width(self.width)
                    .on_press(on_update(ColorPickerUpdate::Cancel)),
                    button::custom(
                        text(save)
                            .width(self.width)
                            .align_x(iced_core::Alignment::Center)
                    )
                    .width(self.width)
                    .on_press(on_update(ColorPickerUpdate::AppliedColor))
                    .class(Button::Suggested)
                ]
                .spacing(spacing.space_xs)
                .width(self.width),
            );
        }

        ColorPicker {
            on_update,
            inner: inner.into(),
            width: self.width,
            active_color: self.active_color,
            opacity,
            must_clear_cache: self.must_clear_cache,
        }
    }
}

#[must_use]
pub struct ColorPicker<'a, Message, C: PickerColor = palette::Hsv> {
    pub(crate) on_update: fn(ColorPickerUpdate<C>) -> Message,
    width: Length,
    active_color: palette::Hsv,
    opacity: f32,
    inner: Element<'a, Message>,
    must_clear_cache: Rc<AtomicBool>,
}

impl<Message, C: PickerColor> Widget<Message, crate::Theme, crate::Renderer>
    for ColorPicker<'_, Message, C>
where
    Message: Clone + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.inner));
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &crate::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut crate::Renderer,
        theme: &crate::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let column_layout = layout;
        // First draw children
        self.inner.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        // Draw saturation value canvas
        let state: &State = tree.state.downcast_ref();

        let active_color = self.active_color;
        let canvas_layout = column_layout.children().nth(1).unwrap();

        if self
            .must_clear_cache
            .compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst)
            .unwrap_or_default()
        {
            state.canvas_cache.clear();
        }
        let geo = state
            .canvas_cache
            .draw(renderer, canvas_layout.bounds().size(), move |frame| {
                let column_count = frame.width() as u16;
                let row_count = frame.height() as u16;

                for column in 0..column_count {
                    for row in 0..row_count {
                        let saturation = f32::from(column) / frame.width();
                        let value = 1.0 - f32::from(row) / frame.height();

                        let mut c = active_color;
                        c.saturation = saturation;
                        c.value = value;
                        frame.fill_rectangle(
                            iced::Point::new(f32::from(column), f32::from(row)),
                            iced::Size::new(1.0, 1.0),
                            Color::from(palette::Srgb::from_color(c)),
                        );
                    }
                }
            });

        let translation = Vector::new(canvas_layout.bounds().x, canvas_layout.bounds().y);
        iced_core::Renderer::with_translation(renderer, translation, |renderer| {
            iced_renderer::geometry::Renderer::draw_geometry(renderer, geo);
        });

        let bounds = canvas_layout.bounds();
        // Draw the handle on the saturation value canvas

        let t = THEME.lock().unwrap().clone();
        let t = t.cosmic();
        let handle_radius = f32::from(t.space_xs()) / 2.0;
        let (x, y) = (
            self.active_color
                .saturation
                .mul_add(bounds.width, bounds.position().x)
                - handle_radius,
            (1.0 - self.active_color.value).mul_add(bounds.height, bounds.position().y)
                - handle_radius,
        );
        renderer.with_layer(
            Rectangle {
                x,
                y,
                width: handle_radius.mul_add(2.0, 1.0),
                height: handle_radius.mul_add(2.0, 1.0),
            },
            |renderer| {
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle {
                            x,
                            y,
                            width: handle_radius.mul_add(2.0, 1.0),
                            height: handle_radius.mul_add(2.0, 1.0),
                        },
                        border: Border {
                            width: 1.0,
                            color: t.palette.neutral_5.into(),
                            radius: (1.0 + handle_radius).into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Color::TRANSPARENT,
                );
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle {
                            x,
                            y,
                            width: handle_radius * 2.0,
                            height: handle_radius * 2.0,
                        },
                        border: Border {
                            width: 1.0,
                            color: t.palette.neutral_10.into(),
                            radius: handle_radius.into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Color::TRANSPARENT,
                );
            },
        );
    }

    fn overlay<'b>(
        &'b mut self,
        state: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &crate::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced_core::overlay::Element<'b, Message, crate::Theme, crate::Renderer>> {
        self.inner.as_widget_mut().overlay(
            &mut state.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &crate::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // if the pointer is performing a drag, intercept pointer motion and button events
        // else check if event is handled by child elements
        // if the event is not handled by a child element, check if it is over the canvas when pressing a button
        let state: &mut State = tree.state.downcast_mut();
        let column_layout = layout;
        if state.dragging {
            let bounds = column_layout.children().nth(1).unwrap().bounds();
            match event {
                Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorEntered) => {
                    if let Some(mut clamped) = cursor.position() {
                        clamped.x = clamped.x.clamp(bounds.x, bounds.x + bounds.width);
                        clamped.y = clamped.y.clamp(bounds.y, bounds.y + bounds.height);
                        let relative_pos = clamped - bounds.position();
                        let (s, v) = (
                            relative_pos.x / bounds.width,
                            1.0 - relative_pos.y / bounds.height,
                        );

                        let hsv: palette::Hsv = palette::Hsv::new(self.active_color.hue, s, v);
                        shell.publish((self.on_update)(ColorPickerUpdate::ActiveColor(C::join(
                            hsv,
                            self.opacity,
                        ))));
                    }
                }
                Event::Mouse(
                    mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
                ) => {
                    shell.publish((self.on_update)(ColorPickerUpdate::ActionFinished));
                    state.dragging = false;
                }
                _ => return,
            };
            shell.capture_event();
            return;
        }

        let column_tree = &mut tree.children[0];
        self.inner.as_widget_mut().update(
            column_tree,
            event,
            column_layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            shell.capture_event();
            return;
        }

        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            let bounds = column_layout.children().nth(1).unwrap().bounds();
            if let Some(point) = cursor.position_over(bounds) {
                let relative_pos = point - bounds.position();
                let (s, v) = (
                    relative_pos.x / bounds.width,
                    1.0 - relative_pos.y / bounds.height,
                );
                state.dragging = true;
                let hsv: palette::Hsv = palette::Hsv::new(self.active_color.hue, s, v);
                shell.publish((self.on_update)(ColorPickerUpdate::ActiveColor(C::join(
                    hsv,
                    self.opacity,
                ))));
                shell.capture_event();
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &crate::Renderer,
        operation: &mut dyn iced_core::widget::Operation,
    ) {
        self.inner
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &crate::Renderer,
    ) -> mouse::Interaction {
        self.inner.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
}

#[derive(Debug, Default)]
pub struct State {
    canvas_cache: canvas::Cache,
    dragging: bool,
}

impl State {
    fn new() -> Self {
        Self::default()
    }
}

impl<Message, C: PickerColor> ColorPicker<'_, Message, C> where Message: Clone + 'static {}
// TODO convert active color to hex or rgba
/// Thickness of the opacity slider's rail.
const ALPHA_RAIL: f32 = 8.0;

fn color_to_string(c: palette::Hsv, is_hex: bool, alpha: Option<f32>) -> String {
    let srgb = palette::Srgb::from_color(c);
    let hex = srgb.into_format::<u8>();
    match (is_hex, alpha) {
        (true, None) => format!("#{:02X}{:02X}{:02X}", hex.red, hex.green, hex.blue),
        (true, Some(a)) => format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            hex.red,
            hex.green,
            hex.blue,
            (a * 255.0).round() as u8
        ),
        (false, None) => format!("rgb({}, {}, {})", hex.red, hex.green, hex.blue),
        (false, Some(a)) => format!("rgba({}, {}, {}, {a:.2})", hex.red, hex.green, hex.blue),
    }
}

#[allow(clippy::too_many_lines)]
/// A button for selecting a color from a color picker.
pub fn color_button<'a, Message: Clone + 'static>(
    on_press: Option<Message>,
    color: Option<Color>,
    icon_portion: Length,
) -> crate::widget::Button<'a, Message> {
    let spacing = THEME.lock().unwrap().cosmic().spacing;

    let radius = THEME.lock().unwrap().cosmic().radius_xs()[0];
    // A translucent color is drawn by the content over a checkerboard, inside
    // the border, and the button's own background stays clear.
    let translucent = color.filter(|c| c.a < 1.0);
    let background = color.map(|c| {
        if c.a < 1.0 {
            Background::Color(Color::TRANSPARENT)
        } else {
            Background::from(c)
        }
    });
    button::custom(if let Some(c) = translucent {
        Element::from(
            canvas(Checkerboard {
                cell: 4.0,
                radius,
                inset: 1.0,
                color: Some(c),
            })
            .width(Length::Fill)
            .height(Length::Fixed(f32::from(spacing.space_s))),
        )
    } else if color.is_some() {
        Element::from(vertical().height(Length::Fixed(f32::from(spacing.space_s))))
    } else {
        Element::from(column![
            vertical().height(Length::FillPortion(6)),
            row![
                horizontal().width(Length::FillPortion(6)),
                Icon::from(
                    icon::from_name("list-add-symbolic")
                        .prefer_svg(true)
                        .symbolic(true)
                        .size(64)
                )
                .width(icon_portion)
                .height(Length::Fill)
                .content_fit(iced_core::ContentFit::Contain),
                horizontal().width(Length::FillPortion(6)),
            ]
            .height(icon_portion)
            .width(Length::Fill),
            vertical().height(Length::FillPortion(6)),
        ])
    })
    .width(Length::Fixed(f32::from(spacing.space_s)))
    .height(Length::Fixed(f32::from(spacing.space_s)))
    .padding(if translucent.is_some() { 0 } else { 5 })
    .on_press_maybe(on_press)
    .class(crate::theme::Button::Custom {
        active: Box::new(move |focused, theme| {
            let cosmic = theme.cosmic();

            let (outline_width, outline_color) = if focused {
                (1.0, cosmic.accent_color().into())
            } else {
                (0.0, Color::TRANSPARENT)
            };
            let standard = theme.active(focused, false, &Button::Standard);
            button::Style {
                shadow_offset: Vector::default(),
                background: background.or(standard.background),
                border_radius: cosmic.radius_xs().into(),
                border_width: 1.0,
                border_color: cosmic.palette.neutral_8.into(),
                outline_width,
                outline_color,
                icon_color: None,
                text_color: None,
                overlay: None,
            }
        }),
        disabled: Box::new(move |theme| {
            let cosmic = theme.cosmic();

            let standard = theme.disabled(&Button::Standard);
            button::Style {
                shadow_offset: Vector::default(),
                background: background.or(standard.background),
                border_radius: cosmic.radius_xs().into(),
                border_width: 1.0,
                border_color: cosmic.palette.neutral_8.into(),
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                icon_color: None,
                text_color: None,
                overlay: None,
            }
        }),
        hovered: Box::new(move |focused, theme| {
            let cosmic = theme.cosmic();

            let (outline_width, outline_color) = if focused {
                (1.0, cosmic.accent_color().into())
            } else {
                (0.0, Color::TRANSPARENT)
            };

            let standard = theme.hovered(focused, false, &Button::Standard);
            button::Style {
                shadow_offset: Vector::default(),
                background: background.or(standard.background),
                border_radius: cosmic.radius_xs().into(),
                border_width: 1.0,
                border_color: cosmic.palette.neutral_8.into(),
                outline_width,
                outline_color,
                icon_color: None,
                text_color: None,
                overlay: None,
            }
        }),
        pressed: Box::new(move |focused, theme| {
            let cosmic = theme.cosmic();

            let (outline_width, outline_color) = if focused {
                (1.0, cosmic.accent_color().into())
            } else {
                (0.0, Color::TRANSPARENT)
            };

            let standard = theme.pressed(focused, false, &Button::Standard);
            button::Style {
                shadow_offset: Vector::default(),
                background: background.or(standard.background),
                border_radius: cosmic.radius_xs().into(),
                border_width: 1.0,
                border_color: cosmic.palette.neutral_8.into(),
                outline_width,
                outline_color,
                icon_color: None,
                text_color: None,
                overlay: None,
            }
        }),
    })
}

impl<'a, Message, C: PickerColor> From<ColorPicker<'a, Message, C>>
    for iced::Element<'a, Message, crate::Theme, crate::Renderer>
where
    Message: 'static + Clone,
{
    fn from(
        picker: ColorPicker<'a, Message, C>,
    ) -> iced::Element<'a, Message, crate::Theme, crate::Renderer> {
        Element::new(picker)
    }
}
