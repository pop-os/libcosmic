// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;

use crate::widget::{
    Slide, button, column, container, icon, mouse_area, row, scrollable, space, text,
};
use crate::{Apply, Element, fl};

use iced::widget::{opaque, stack};
use iced_core::{Alignment, Length, Padding};

pub struct ContextDrawer<'a, Message: Clone + 'static> {
    pub title: Option<Cow<'a, str>>,
    pub actions: Option<Element<'a, Message>>,
    pub header: Option<Element<'a, Message>>,
    pub content: Element<'a, Message>,
    pub footer: Option<Element<'a, Message>>,
    pub on_close: Message,
}

impl<'a, Message: Clone + 'static> ContextDrawer<'a, Message> {
    /// Set a context drawer title
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// App-specific actions at the top-left corner of the context drawer
    pub fn actions(mut self, actions: impl Into<Element<'a, Message>>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Elements placed above the context drawer scrollable
    pub fn header(mut self, header: impl Into<Element<'a, Message>>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Elements placed below the context drawer scrollable
    pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn map<Out: Clone + 'static>(
        self,
        on_message: fn(Message) -> Out,
    ) -> ContextDrawer<'a, Out> {
        ContextDrawer {
            title: self.title,
            actions: self.actions.map(|el| el.map(on_message)),
            header: self.header.map(|el| el.map(on_message)),
            content: self.content.map(on_message),
            footer: self.footer.map(|el| el.map(on_message)),
            on_close: on_message(self.on_close),
        }
    }

    /// A context drawer pane placed beside the view
    pub fn pane(self, width: f32, border_padding: u16, progress: f32) -> Element<'a, Message> {
        Slide::from_right(
            container(self.build(width, false)).padding([
                0,
                border_padding,
                border_padding,
                border_padding,
            ]),
            progress,
        )
        .into()
    }

    /// An overlayed widget that attaches a toggleable context drawer to the view.
    pub fn overlay(
        self,
        main_content: impl Into<Element<'a, Message>>,
        width: f32,
        border_padding: u16,
        main_content_padding: impl Into<Padding>,
        progress: f32,
    ) -> Element<'a, Message> {
        let content = container(main_content)
            .padding(main_content_padding)
            .width(Length::Fill)
            .height(Length::Fill);

        // prevents input to the content area while the drawer is open
        let scrim = mouse_area(space().width(Length::Fill).height(Length::Fill));

        // only close on press if the drawer is fully open, otherwise
        // a press can re-toggle the drawer during the animation
        let scrim = if progress >= 1.0 {
            scrim.on_press(self.on_close.clone())
        } else {
            scrim
        };

        let pane = Slide::from_right(
            container(self.build(width, true))
                .padding([0, border_padding, border_padding, 0])
                .apply(opaque),
            progress,
        )
        .apply(container)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End);

        stack!(content, opaque(scrim), pane).into()
    }

    fn build(self, width: f32, overlay: bool) -> Element<'a, Message> {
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
                .on_press(self.on_close.clone()),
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
                container(self.content)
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
            .class(crate::style::Container::ContextDrawer {
                transparent: !overlay,
            })
            .width(Length::Fixed(width))
            .height(Length::Fill)
            .into()
    }
}
