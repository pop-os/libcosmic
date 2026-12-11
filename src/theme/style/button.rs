// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

//! Contains stylesheet implementation for [`crate::widget::button`].

use cosmic_theme::Component;
use iced_core::{Background, Color};

use crate::theme::TRANSPARENT_COMPONENT;
use crate::widget::button::{Catalog, Style};

#[derive(Default)]
pub enum Button {
    AppletIcon,
    AppletMenu,
    Custom {
        active: Box<dyn Fn(bool, &crate::Theme) -> Style>,
        disabled: Box<dyn Fn(&crate::Theme) -> Style>,
        hovered: Box<dyn Fn(bool, &crate::Theme) -> Style>,
        pressed: Box<dyn Fn(bool, &crate::Theme) -> Style>,
    },
    Destructive,
    HeaderBar,
    Icon,
    IconVertical,
    Image,
    Link,
    LinkActive,
    ListItem([f32; 4]),
    MenuFolder,
    MenuItem,
    MenuRoot,
    NavToggle,
    #[default]
    Standard,
    Suggested,
    Text,
    Transparent,
}

fn menu_item_background(component: &Component, background: Color) -> Option<Background> {
    (background != Color::from(component.base)).then_some(Background::Color(background))
}

pub fn appearance(
    theme: &crate::Theme,
    focused: bool,
    selected: bool,
    disabled: bool,
    style: &Button,
    color: impl Fn(&Component) -> (Color, Option<Color>, Option<Color>),
) -> Style {
    let cosmic = theme.cosmic();
    let mut corner_radii = &cosmic.corner_radii.radius_xl;
    let mut appearance = Style::new();
    let hc = theme.theme_type.is_high_contrast();
    match style {
        Button::Standard
        | Button::Text
        | Button::Suggested
        | Button::Destructive
        | Button::Transparent => {
            let style_component = match style {
                Button::Standard => &cosmic.button,
                Button::Text => &cosmic.text_button,
                Button::Suggested => &cosmic.accent_button,
                Button::Destructive => &cosmic.destructive_button,
                Button::Transparent => &TRANSPARENT_COMPONENT,
                _ => return appearance,
            };

            let (background, text, icon) = color(style_component);
            appearance.background = Some(Background::Color(background));
            if !matches!(style, Button::Standard) {
                appearance.text_color = text;
                appearance.icon_color = icon;
            } else if hc {
                appearance.border_color = style_component.border.into();
                appearance.border_width = 1.;
            }
        }

        Button::Icon | Button::IconVertical | Button::HeaderBar | Button::NavToggle => {
            if matches!(style, Button::IconVertical) {
                corner_radii = &cosmic.corner_radii.radius_m;
                if selected {
                    appearance.overlay = Some(Background::Color(Color::from(
                        cosmic.icon_button.selected_state_color(),
                    )));
                }
            }
            if matches!(style, Button::NavToggle) {
                corner_radii = &cosmic.corner_radii.radius_s;
            }

            let (background, _, _) = color(&cosmic.icon_button);
            appearance.background = Some(Background::Color(background));
            // Enabled icon buttons inherit their container's text color. Disabled ones fade
            // that same color, as checkboxes and togglers do, instead of using the icon
            // button's `on_disabled`, which comes from the control tint and so can be an
            // unrelated hue.
            if disabled {
                let faded = Color::from(theme.current_container().on).scale_alpha(0.5);
                appearance.icon_color = Some(faded);
                appearance.text_color = Some(faded);
            }
        }

        Button::Image => {
            appearance.background = None;
            appearance.text_color = Some(cosmic.accent_text_color().into());
            appearance.icon_color = Some(cosmic.accent.base.into());

            corner_radii = &cosmic.corner_radii.radius_s;
            appearance.border_radius = (*corner_radii).into();

            if focused || selected {
                appearance.border_width = 2.0;
                appearance.border_color = cosmic.accent.base.into();
            } else if hc {
                appearance.border_color = theme.current_container().component.divider.into();
                appearance.border_width = 1.;
            }

            return appearance;
        }

        Button::Link => {
            appearance.background = None;
            appearance.icon_color = Some(cosmic.accent_text_color().into());
            appearance.text_color = Some(cosmic.accent_text_color().into());
            corner_radii = &cosmic.corner_radii.radius_0;
        }

        Button::LinkActive => {
            appearance.background = Some(Background::Color(cosmic.text_button.hover.into()));
            appearance.icon_color = Some(cosmic.accent_text_color().into());
            appearance.text_color = Some(cosmic.accent_text_color().into());
            corner_radii = &cosmic.corner_radii.radius_xs;
        }

        Button::Custom { .. } => (),
        Button::AppletMenu => {
            let (background, _, _) = color(&cosmic.text_button);
            appearance.background = Some(Background::Color(background));

            appearance.icon_color = Some(cosmic.background(theme.transparent).on.into());
            appearance.text_color = Some(cosmic.background(theme.transparent).on.into());
            corner_radii = &cosmic.corner_radii.radius_0;
            if focused {
                appearance.outline_width = 0.0;
                appearance.border_width = 1.0;
                appearance.border_color = cosmic.accent.base.into();
            }
        }
        Button::AppletIcon => {
            let (background, _, _) = color(&cosmic.text_button);
            appearance.background = Some(Background::Color(background));

            appearance.icon_color = Some(cosmic.background(theme.transparent).on.into());
            appearance.text_color = Some(cosmic.background(theme.transparent).on.into());
            if focused {
                appearance.outline_width = 0.0;
                appearance.border_width = 1.0;
                appearance.border_color = cosmic.accent.base.into();
            }
        }
        Button::MenuFolder => {
            // Menu folders cannot be disabled, ignore customized icon and text color
            let component = &cosmic.background(theme.transparent).component;
            let (background, _, _) = color(component);
            appearance.background = menu_item_background(component, background);
            appearance.icon_color = Some(component.on.into());
            appearance.text_color = Some(component.on.into());
            corner_radii = &cosmic.corner_radii.radius_s;
        }
        Button::ListItem(radii) => {
            corner_radii = radii;
            let (background, _, _) = color(&cosmic.list_button);
            let component = &cosmic.background(theme.transparent).component;

            if selected {
                appearance.background = Some(Background::Color(
                    cosmic.primary(theme.transparent).component.hover.into(),
                ));
                appearance.icon_color = Some(cosmic.accent.base.into());
                appearance.text_color = Some(cosmic.accent_text_color().into());
            } else {
                appearance.background = Some(Background::Color(background));
                appearance.icon_color = Some(component.on.into());
                appearance.text_color = Some(component.on.into());
            }
        }
        Button::MenuItem => {
            let component = &cosmic.background(theme.transparent).component;
            let (background, text, icon) = color(component);
            appearance.background = menu_item_background(component, background);
            appearance.icon_color = icon;
            appearance.text_color = text;
            corner_radii = &cosmic.corner_radii.radius_s;
            if focused {
                appearance.outline_width = 0.0;
                appearance.border_width = 1.0;
                appearance.border_color = cosmic.accent.base.into();
            }
        }
        Button::MenuRoot => {
            appearance.background = None;
            appearance.icon_color = None;
            appearance.text_color = None;
        }
    }

    appearance.border_radius = (*corner_radii).into();

    if focused
        && !matches!(
            style,
            Button::MenuItem | Button::AppletIcon | Button::AppletMenu
        )
    {
        appearance.outline_width = 1.0;
        appearance.outline_color = cosmic.accent.base.into();
        appearance.border_width = 2.0;
        appearance.border_color = Color::TRANSPARENT;
    }

    appearance
}

impl Catalog for crate::Theme {
    type Class = Button;

    fn active(&self, focused: bool, selected: bool, style: &Self::Class) -> Style {
        if let Button::Custom { active, .. } = style {
            return active(focused, self);
        }

        appearance(self, focused, selected, false, style, move |component| {
            let text_color = if matches!(
                style,
                Button::Icon | Button::IconVertical | Button::HeaderBar
            ) && selected
            {
                Some(self.cosmic().accent_text_color().into())
            } else {
                Some(component.on.into())
            };

            (component.base.into(), text_color, text_color)
        })
    }

    fn disabled(&self, style: &Self::Class) -> Style {
        if let Button::Custom { disabled, .. } = style {
            return disabled(self);
        }

        appearance(self, false, false, true, style, |component| {
            let mut background = Color::from(component.base);
            if !matches!(
                style,
                Button::MenuFolder | Button::MenuItem | Button::MenuRoot
            ) {
                background.a *= 0.5;
            }
            (
                background,
                Some(component.on_disabled.into()),
                Some(component.on_disabled.into()),
            )
        })
    }

    fn drop_target(&self, style: &Self::Class) -> Style {
        self.active(false, false, style)
    }

    fn hovered(&self, focused: bool, selected: bool, style: &Self::Class) -> Style {
        if let Button::Custom { hovered, .. } = style {
            return hovered(focused, self);
        }

        appearance(
            self,
            focused || matches!(style, Button::Image),
            selected,
            false,
            style,
            |component| {
                let text_color = if matches!(
                    style,
                    Button::Icon | Button::IconVertical | Button::HeaderBar
                ) && selected
                {
                    Some(self.cosmic().accent_text_color().into())
                } else {
                    Some(component.on.into())
                };

                (component.hover.into(), text_color, text_color)
            },
        )
    }

    fn pressed(&self, focused: bool, selected: bool, style: &Self::Class) -> Style {
        if let Button::Custom { pressed, .. } = style {
            return pressed(focused, self);
        }

        appearance(self, focused, selected, false, style, |component| {
            let text_color = if matches!(
                style,
                Button::Icon | Button::IconVertical | Button::HeaderBar
            ) && selected
            {
                Some(self.cosmic().accent_text_color().into())
            } else {
                Some(component.on.into())
            };

            (component.pressed.into(), text_color, text_color)
        })
    }

    fn selection_background(&self) -> Background {
        Background::Color(self.cosmic().primary(self.transparent).base.into())
    }
}
