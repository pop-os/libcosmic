// Copyright 2025 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0 AND MIT
//! Operate on dropdown widgets.

use iced_core::Rectangle;
use iced_core::widget::{Id, operation};

use super::State;

pub trait Dropdown {
    fn close(&mut self);
    fn open(&mut self);

    /// Closes the dropdown if `popup` is the popup surface it opened.
    fn close_popup(&mut self, popup: iced_core::window::Id);
}

/// Closes the dropdown whose popup surface is `popup`.
pub fn close_popup<T>(popup: iced_core::window::Id) -> impl operation::Operation<T> {
    struct ClosePopup(iced_core::window::Id);

    impl<T> operation::Operation<T> for ClosePopup {
        fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
            let Some(state) = state.downcast_mut::<State>() else {
                return;
            };

            state.close_popup(self.0);
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn operation::Operation<T>)) {
            operate(self);
        }
    }

    ClosePopup(popup)
}

/// Produces an operation that closes the [`Dropdown`] with the given id.
pub fn close<T>(id: Id) -> impl operation::Operation<T> {
    struct Close(Id);

    impl<T> operation::Operation<T> for Close {
        fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
            if id != Some(&self.0) {
                return;
            }

            let Some(state) = state.downcast_mut::<State>() else {
                return;
            };

            state.close();
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn operation::Operation<T>)) {
            operate(self);
        }
    }

    Close(id)
}

/// Produces an operation that opens the [`Dropdown`] with the given id.
pub fn open<T>(id: Id) -> impl operation::Operation<T> {
    struct Open(Id);

    impl<T> operation::Operation<T> for Open {
        fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn std::any::Any) {
            if id != Some(&self.0) {
                return;
            }

            let Some(state) = state.downcast_mut::<State>() else {
                return;
            };

            state.open();
        }

        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn operation::Operation<T>)) {
            operate(self);
        }
    }

    Open(id)
}
