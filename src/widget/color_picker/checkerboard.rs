// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

use iced_core::border::Radius;
use iced_core::{Color, Point, Rectangle, Size, mouse};
use iced_widget::canvas;

/// A light and dark checkerboard in a rounded rectangle, the usual backdrop for
/// translucent colors, with `color` painted over it if given.
pub struct Checkerboard {
    pub cell: f32,
    pub radius: f32,
    pub inset: f32,
    pub color: Option<Color>,
}

impl<Message> canvas::Program<Message, crate::Theme, crate::Renderer> for Checkerboard {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &crate::Renderer,
        _theme: &crate::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<crate::Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let origin = Point::new(self.inset, self.inset);
        let size = Size::new(
            (bounds.width - 2.0 * self.inset).max(0.0),
            (bounds.height - 2.0 * self.inset).max(0.0),
        );
        let radius = (self.radius - self.inset).max(0.0);
        let whole = canvas::Path::rounded_rectangle(origin, size, radius.into());
        frame.fill(&whole, Color::from_rgb(0.85, 0.85, 0.85));

        let corner = radius.min(self.cell);
        let cols = (size.width / self.cell).ceil() as usize;
        let rows = (size.height / self.cell).ceil() as usize;
        for row in 0..rows {
            for col in (0..cols).filter(|col| (row + col) % 2 == 1) {
                let x = col as f32 * self.cell;
                let y = row as f32 * self.cell;
                let cell = Size::new(
                    self.cell.min(size.width - x),
                    self.cell.min(size.height - y),
                );
                let (left, top) = (col == 0, row == 0);
                let (right, bottom) =
                    (x + cell.width >= size.width, y + cell.height >= size.height);
                let round = |on: bool| if on { corner } else { 0.0 };
                frame.fill(
                    &canvas::Path::rounded_rectangle(
                        Point::new(origin.x + x, origin.y + y),
                        cell,
                        Radius {
                            top_left: round(top && left),
                            top_right: round(top && right),
                            bottom_right: round(bottom && right),
                            bottom_left: round(bottom && left),
                        },
                    ),
                    Color::from_rgb(0.6, 0.6, 0.6),
                );
            }
        }

        if let Some(color) = self.color {
            frame.fill(&whole, color);
        }
        vec![frame.into_geometry()]
    }
}
