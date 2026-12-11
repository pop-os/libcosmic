// Copyright 2019 H�ctor Ram�n, Iced contributors
// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MIT

use unicode_segmentation::UnicodeSegmentation;

/// The value of a [`TextInput`].
///
/// [`TextInput`]: crate::widget::TextInput
// TODO: Reduce allocations, cache results (?)
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Value {
    text: String,
    graphemes: Vec<usize>,
}

impl Value {
    /// Creates a new [`Value`] from a string slice.
    pub fn new(string: &str) -> Self {
        Self {
            text: string.to_owned(),
            graphemes: grapheme_starts(string),
        }
    }

    /// Returns whether the [`Value`] is empty or not.
    ///
    /// A [`Value`] is empty when it contains no graphemes.
    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the total amount of graphemes in the [`Value`].
    #[must_use]
    #[inline]
    pub fn len(&self) -> usize {
        self.graphemes.len()
    }

    /// Returns the position of the previous start of a word from the given
    /// grapheme `index`.
    #[must_use]
    pub fn previous_start_of_word(&self, index: usize) -> usize {
        let previous_string = &self.text[..self.byte_index_at_grapheme(index)];

        UnicodeSegmentation::split_word_bound_indices(previous_string)
            .rfind(|(_, word)| !word.trim_start().is_empty())
            .map_or(0, |(i, previous_word)| {
                index
                    - UnicodeSegmentation::graphemes(previous_word, true).count()
                    - UnicodeSegmentation::graphemes(
                        &previous_string[i + previous_word.len()..],
                        true,
                    )
                    .count()
            })
    }

    /// Returns the position of the next end of a word from the given grapheme
    /// `index`.
    #[must_use]
    pub fn next_end_of_word(&self, index: usize) -> usize {
        let next_string = &self.text[self.byte_index_at_grapheme(index)..];

        UnicodeSegmentation::split_word_bound_indices(next_string)
            .find(|(_, word)| !word.trim_start().is_empty())
            .map_or(self.len(), |(i, next_word)| {
                index
                    + UnicodeSegmentation::graphemes(next_word, true).count()
                    + UnicodeSegmentation::graphemes(&next_string[..i], true).count()
            })
    }

    /// Returns a new [`Value`] containing the graphemes from `start` until the
    /// given `end`.
    #[must_use]
    #[inline]
    pub fn select(&self, start: usize, end: usize) -> Self {
        self.slice(start.min(self.len()), end.min(self.len()))
    }

    /// Returns a new [`Value`] containing the graphemes until the given
    /// `index`.
    #[must_use]
    #[inline]
    pub fn until(&self, index: usize) -> Self {
        self.slice(0, index.min(self.len()))
    }

    /// Inserts a new `char` at the given grapheme `index`.
    #[inline]
    pub fn insert(&mut self, index: usize, c: char) {
        self.text.insert(self.byte_index_at_grapheme(index), c);
        self.graphemes = grapheme_starts(&self.text);
    }

    /// Inserts a bunch of graphemes at the given grapheme `index`.
    #[inline]
    pub fn insert_many(&mut self, index: usize, value: Value) {
        let byte_index = self.byte_index_at_grapheme(index);
        self.text.insert_str(byte_index, &value.text);
        let _ = self.graphemes.splice(
            index..index,
            value.graphemes.iter().map(|start| start + byte_index),
        );
        for start in &mut self.graphemes[index + value.len()..] {
            *start += value.text.len();
        }
    }

    /// Removes the grapheme at the given `index`.
    #[inline]
    pub fn remove(&mut self, index: usize) {
        self.remove_many(index, index + 1);
    }

    /// Removes the graphemes from `start` to `end`.
    #[inline]
    pub fn remove_many(&mut self, start: usize, end: usize) {
        let start_byte = self.byte_index_at_grapheme(start);
        let end_byte = self.byte_index_at_grapheme(end);
        let _ = self.graphemes.splice(start..end, std::iter::empty());
        self.text.replace_range(start_byte..end_byte, "");
        for grapheme_start in &mut self.graphemes[start..] {
            *grapheme_start -= end_byte - start_byte;
        }
    }

    /// Returns a new [`Value`] with all its graphemes replaced with the
    /// dot ('•') character.
    #[must_use]
    pub fn secure(&self) -> Self {
        let bullet = '•'.len_utf8();
        Self {
            text: "•".repeat(self.len()),
            graphemes: (0..self.len()).map(|i| i * bullet).collect(),
        }
    }

    /// Converts a grapheme index to a byte index in the underlying string.
    #[must_use]
    pub fn byte_index_at_grapheme(&self, grapheme_index: usize) -> usize {
        self.graphemes
            .get(grapheme_index)
            .copied()
            .unwrap_or(self.text.len())
    }

    /// Returns the grapheme index of the last occurrence of the given character,
    /// searching from the end.
    #[must_use]
    pub fn rfind_char(&self, ch: char) -> Option<usize> {
        let mut buffer = [0; 4];
        let needle = ch.encode_utf8(&mut buffer);
        (0..self.len()).rfind(|&index| self.grapheme(index) == needle)
    }

    /// Converts a byte index to a grapheme index.
    #[must_use]
    pub fn grapheme_index_at_byte(&self, byte_index: usize) -> usize {
        self.graphemes.partition_point(|&start| start < byte_index)
    }

    fn grapheme(&self, index: usize) -> &str {
        &self.text[self.graphemes[index]..self.byte_index_at_grapheme(index + 1)]
    }

    fn slice(&self, start: usize, end: usize) -> Self {
        let start_byte = self.byte_index_at_grapheme(start);
        Self {
            text: self.text[start_byte..self.byte_index_at_grapheme(end)].to_owned(),
            graphemes: self.graphemes[start..end]
                .iter()
                .map(|grapheme_start| grapheme_start - start_byte)
                .collect(),
        }
    }
}

fn grapheme_starts(string: &str) -> Vec<usize> {
    string
        .grapheme_indices(true)
        .map(|(start, _)| start)
        .collect()
}

impl std::fmt::Display for Value {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}
