// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;

use crate::widget::{
    Slide, button, column, container, icon, mouse_area, row, scrollable, space, text,
};
use crate::{Apply, Element, fl};

use iced::widget::{opaque, stack};
use iced_core::{Alignment, Length, Padding};

/// A [`ContextDrawer`] widget for displaying a context drawer in an app.
pub fn context_drawer<'a, Message: Clone + 'static>(
    content: impl Into<Element<'a, Message>>,
    on_close: Message,
) -> ContextDrawer<'a, Message> {
    ContextDrawer {
        title: None,
        actions: None,
        header: None,
        footer: None,
        enabled: Some(Enabled {
            content: content.into(),
            on_close,
        }),
    }
}

/// A disabled [`ContextDrawer`] for apps that do not use them.
#[inline]
pub const fn context_drawer_disabled<'a, Message: Clone + 'static>() -> ContextDrawer<'a, Message> {
    ContextDrawer {
        title: None,
        actions: None,
        header: None,
        footer: None,
        enabled: None,
    }
}

struct Enabled<'a, Message> {
    pub(self) content: Element<'a, Message>,
    pub(self) on_close: Message,
}

pub struct ContextDrawer<'a, Message> {
    pub(self) title: Option<Cow<'a, str>>,
    pub(self) actions: Option<Element<'a, Message>>,
    pub(self) header: Option<Element<'a, Message>>,
    pub(self) footer: Option<Element<'a, Message>>,
    pub(self) enabled: Option<Enabled<'a, Message>>,
}

impl<'a, Message: Clone + 'static> ContextDrawer<'a, Message> {
    /// Set a context drawer title
    #[inline]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// App-specific actions at the top-left corner of the context drawer
    #[inline]
    pub fn actions(mut self, actions: impl Into<Element<'a, Message>>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Elements placed above the context drawer scrollable
    #[inline]
    pub fn header(mut self, header: impl Into<Element<'a, Message>>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Elements placed below the context drawer scrollable
    #[inline]
    pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    #[inline]
    pub fn map<Out: Clone + 'static>(
        self,
        on_message: fn(Message) -> Out,
    ) -> ContextDrawer<'a, Out> {
        ContextDrawer {
            title: self.title,
            actions: self.actions.map(|el| el.map(on_message)),
            header: self.header.map(|el| el.map(on_message)),
            footer: self.footer.map(|el| el.map(on_message)),
            enabled: self.enabled.map(|enabled| Enabled {
                content: enabled.content.map(on_message),
                on_close: on_message(enabled.on_close),
            }),
        }
    }

    /// A context drawer pane placed beside the view
    #[inline]
    pub fn pane(self, width: f32, border_padding: u16, progress: f32) -> Element<'a, Message> {
        Slide::from_right(self.build(width, border_padding, false), progress).into()
    }

    /// An overlayed widget that attaches a toggleable context drawer to the view.
    pub fn overlay(
        self,
        main_content: impl Into<Element<'a, Message>>,
        main_content_padding: impl Into<Padding>,
        width: f32,
        border_padding: u16,
        progress: f32,
    ) -> Element<'a, Message> {
        let Some(Enabled { on_close, .. }) = self.enabled.as_ref() else {
            return crate::widget::space::horizontal().into();
        };

        let content = container(main_content)
            .padding(main_content_padding)
            .width(Length::Fill)
            .height(Length::Fill);

        // prevents input to the content area while the drawer is open
        let scrim = mouse_area(space().width(Length::Fill).height(Length::Fill));

        // only close on press if the drawer is fully open, otherwise
        // a press can re-toggle the drawer during the animation
        let scrim = if progress >= 1.0 {
            scrim.on_press(on_close.clone())
        } else {
            scrim
        };

        let pane = Slide::from_right(opaque(self.build(width, border_padding, true)), progress)
            .apply(container)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End);

        stack!(content, opaque(scrim), pane).into()
    }

    #[inline]
    pub fn is_enabled(&self) -> bool {
        self.enabled.is_some()
    }

    fn build(self, width: f32, border_padding: u16, overlay: bool) -> Element<'a, Message> {
        let Some(Enabled { content, on_close }) = self.enabled else {
            return crate::widget::space::horizontal().into();
        };

        let cosmic_theme::Spacing {
            space_xxs,
            space_s,
            space_m,
            space_l,
            ..
        } = crate::theme::spacing();

        let horizontal_padding = if width < 392.0 { space_s } else { space_l };

        let (actions_slot, column_title) = if let Some(actions) = self.actions {
            let actions = actions
                .apply(container)
                .width(Length::Fill)
                .apply(Element::from);
            let title = self
                .title
                .map(|title| text::title4(title).width(Length::Fill));
            (actions, title)
        } else {
            let title = self
                .title
                .map(|title| text::title4(title).width(Length::Fill).apply(Element::from))
                .unwrap_or_else(|| space::horizontal().apply(Element::from));
            (title, None)
        };

        let header_row = row::with_capacity(2).push(actions_slot).push(
            button::text(fl!("close"))
                .trailing_icon(icon::from_name("go-next-symbolic"))
                .on_press(on_close.clone()),
        );
        let header = column::with_capacity(3)
            .align_x(Alignment::Center)
            .padding([space_m, horizontal_padding])
            .spacing(space_m)
            .push(header_row)
            .push_maybe(column_title)
            .push_maybe(self.header);
        let footer = self.footer.map(|element| {
            container(element)
                .align_y(Alignment::Center)
                .padding([space_xxs, horizontal_padding])
        });

        column::with_capacity(3)
            .push(header)
            .push(
                container(content)
                    .padding([
                        0,
                        horizontal_padding,
                        if footer.is_some() { 0 } else { space_l },
                        horizontal_padding,
                    ])
                    .apply(scrollable)
                    .height(Length::Fill),
            )
            .push_maybe(footer)
            .apply(container)
            .width(Length::Fixed(width))
            .height(Length::Fill)
            .class(crate::style::Container::ContextDrawer {
                transparent: !overlay,
            })
            .apply(container)
            .padding([0, border_padding, border_padding, border_padding])
            .into()
    }
}
