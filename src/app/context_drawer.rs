// Copyright 2024 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use crate::Element;
#[deprecated(note = "use `cosmic::widget::ContextDrawer` instead")]
pub type ContextDrawer<'a, Message> = crate::widget::ContextDrawer<'a, Message>;

#[cfg(feature = "about")]
#[inline]
#[deprecated(note = "use `cosmic::widget::context_drawer` with `cosmic::widget::about()` instead.")]
pub fn about<'a, Message: Clone + 'static>(
    about: &'a crate::widget::about::About,
    on_url_press: impl Fn(&'a str) -> Message + 'a,
    on_close: Message,
) -> crate::widget::ContextDrawer<'a, Message> {
    crate::widget::context_drawer(crate::widget::about(about, on_url_press), on_close)
}

#[inline]
#[deprecated(note = "use `cosmic::widget::context_drawer` instead.")]
pub fn context_drawer<'a, Message: Clone + 'static>(
    content: impl Into<Element<'a, Message>>,
    on_close: Message,
) -> crate::widget::ContextDrawer<'a, Message> {
    crate::widget::context_drawer(content, on_close)
}
