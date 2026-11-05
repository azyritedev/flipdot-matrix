use crate::font::BitmapFont;

/// A finite-sized 2D container for flip dots, providing methods to access the state of the dots
/// contained within
pub trait FlipdotContainer {
    /// Get the width of the flip dots
    fn width(&self) -> usize;

    /// Get the height of the flip dots
    fn height(&self) -> usize;

    /// Get the 2D size of the flip dots (width × height)
    fn size(&self) -> usize {
        self.width() * self.height()
    }

    /// Get a slice of the flip dots in this container
    ///
    /// **Do not** use this method along with [`flat_idx`] to access the state of a specific dot.
    /// While it's not technically invalid in practice, prefer to use the [`get`] method with 2D
    /// coordinates instead.
    ///
    /// Returns a bare slice. You may be looking for [`FlipdotBlock`].
    ///
    /// [`flat_idx`]: FlipdotContainer::flat_idx
    /// [`get`]: FlipdotContainer::get
    fn dots_ref(&self) -> &[FlipdotState];

    /// Get the flat index of a specific 2D coordinate
    ///
    /// Returns [`None`] if the coordinates provided are out of bounds
    fn flat_idx(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width() || y >= self.height() {
            return None; // out of bounds
        }
        Some(x + y * self.width())
    }

    /// Returns the [`FlipdotState`] of a specific flip dot at the provided coordinates,
    /// with the top-left corner being `(0, 0)`.
    ///
    /// Returns [`None`] if the coordinates are out of bounds
    fn get(&self, x: usize, y: usize) -> Option<FlipdotState> {
        self.flat_idx(x, y).map(|idx| self.dots_ref()[idx])
    }

    /// Returns an iterator over the dots proceeding from left to right and top to bottom, starting
    /// from (0, 0).
    fn iter(&self) -> impl DoubleEndedIterator<Item = FlipdotState> {
        self.dots_ref().iter().map(|s| *s)
    }

    /// Return an iterator over the rows of dots from top to bottom
    fn iter_by_rows(&self) -> impl DoubleEndedIterator<Item = &[FlipdotState]> {
        (0..self.height())
            // Should never panic, iterator from 0 to self.height() guarantees within bounds
            .map(move |dy| {
                &self.dots_ref()
                    [self.flat_idx(0, dy).unwrap()..=self.flat_idx(self.width() - 1, dy).unwrap()]
            })
    }

    fn iter_by_cols(&self) -> impl DoubleEndedIterator<Item = impl DoubleEndedIterator<Item = FlipdotState>> {
        (0..self.width())
            .map(move |col| {
                    (0..self.height()).map(move |row| {
                    self.dots_ref()[row * self.width() + col]
                })
            })
    }
}

pub trait FlipdotContainerMut: FlipdotContainer {
    /// Set the state of a dot a specified coordinate. If the coordinates are out of range, nothing
    /// happens
    fn set(&mut self, x: usize, y: usize, state: FlipdotState);

    /// Invert all the dots by toggling all the [`FlipdotState`]s
    fn invert(&mut self);
}

/// Digital representation of a [flip-dot display](https://en.wikipedia.org/wiki/Flip-disc_display)
///
/// 2D array of a fixed width and height, where each element is a [`FlipdotState`] representing that
/// single dot's state (either [`FlipdotState::On`] or [`FlipdotState::Off`]).
pub struct FlipdotMatrix {
    dots: Vec<FlipdotState>,
    width: usize,  // no. cols
    height: usize, // no. rows
}

impl FlipdotContainer for FlipdotMatrix {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn dots_ref(&self) -> &[FlipdotState] {
        self.dots.as_ref()
    }
}

impl FlipdotContainerMut for FlipdotMatrix {
    fn set(&mut self, x: usize, y: usize, state: FlipdotState) {
        if let Some(idx) = self.flat_idx(x, y) {
            self.dots[idx] = state;
        }
    }

    fn invert(&mut self) {
        for dot in self.dots.iter_mut() {
            *dot = dot.to_flip()
        }
    }
}

impl FlipdotMatrix {
    /// Create a new, empty [`FlipdotMatrix`] of the specified size. All dots default to off.
    pub fn new(width: usize, height: usize) -> FlipdotMatrix {
        let size = width * height;
        let dots = vec![FlipdotState::default(); size];
        Self {
            dots,
            width,
            height,
        }
    }

    /// Convert into an iterator over the dots, starting from (0, 0) and proceeding across a row
    /// first, i.e. left to right, top to bottom.
    ///
    /// I.e. for a square 3x3 display
    /// `(0, 0)` -> `(1, 0)` -> `(2, 0)` -> `(0, 1)` -> ...
    pub fn into_iter(self) -> impl DoubleEndedIterator<Item = FlipdotState> + Clone {
        self.dots.into_iter()
    }

    /// Iterates over non-overlapping blocks of a specified size, left to right and top to bottom.
    /// Blocks will be at most `width` × `height` large, but may be smaller at the edges.
    ///
    /// # Panics
    /// - If the width or height is zero
    pub fn iter_by_block(
        &self,
        width: usize,
        height: usize,
    ) -> impl DoubleEndedIterator<Item = FlipdotBlock<'_>> + '_ {
        assert!(
            width > 0 && height > 0,
            "Block width and height must be nonzero!"
        );

        (0..self.height).step_by(height).flat_map(move |y| {
            (0..self.width).step_by(width).map(move |x| FlipdotBlock {
                matrix: self,
                x,
                y,
                width: width.min(self.width - x),
                height: height.min(self.height - y),
            })
        })
    }

    /// Write some text to the flip dot display in a provided font, at the provided position
    pub fn write_text<T: AsRef<str>>(
        &mut self,
        pos_x: usize,
        pos_y: usize,
        font: &BitmapFont,
        text: T,
    ) {
        let mut cursor_x = pos_x;
        let mut cursor_y = pos_y;
        for char in text.as_ref().chars() {
            let glyph = font.get_char(char);
            // if the last col has dots in it, shift right by one extra
            let mut last_col = false;
            // draw glyph
            for (dx, col_dots) in glyph.iter_by_cols().enumerate() {
                let mut this_col = false;
                for (dy, dot) in col_dots.enumerate() {
                    let x = cursor_x + dx;
                    let y = cursor_y + dy;

                    if dot == FlipdotState::On {
                        this_col = true
                    }
                    self.set(x, y, dot);
                }
                last_col = this_col;
            }
            cursor_x += glyph.width();
            if last_col {
                cursor_x += 1
            }
        }
    }
}

/// Borrowed rectangular view (i.e. "block") of a larger [`FlipdotMatrix`]
pub struct FlipdotBlock<'a> {
    matrix: &'a FlipdotMatrix,
    /// x-coord of the top left corner of this block in the original matrix
    x: usize,
    /// y-coord of the top left corner of this block in the original matrix
    y: usize,
    /// Width of this block
    width: usize,
    /// Height of this block
    height: usize,
}

impl<'a> FlipdotContainer for FlipdotBlock<'a> {
    fn width(&self) -> usize {
        self.width
    }
    fn height(&self) -> usize {
        self.height
    }

    fn dots_ref(&self) -> &[FlipdotState] {
        // indexes correctly to return a slice of the original matrix relevant to this block
        let matrix_starting_idx = self.x + self.y * self.matrix.width();
        let matrix_ending_idx =
            self.x + self.width() + (self.y + self.height()) * self.matrix.width();
        self.matrix.dots[matrix_starting_idx..=matrix_ending_idx].as_ref()
    }
}

impl<'a> FlipdotBlock<'a> {
    /// `(x, y)` position of the block's top left dot in the original [`FlipdotMatrix`]
    pub fn origin(&self) -> (usize, usize) {
        (self.x, self.y)
    }

    fn rows(&self) -> impl DoubleEndedIterator<Item = &[FlipdotState]> + '_ {
        (0..self.height).map(move |dy| {
            let start = (self.y + dy) * self.matrix.width + self.x;
            &self.matrix.dots[start..start + self.width]
        })
    }

    /// Iterate over the dots in this block, left to right and top to bottom
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = FlipdotState> + '_ {
        self.rows().flat_map(|row| row.iter().map(|state| *state))
    }
}

impl Default for FlipdotMatrix {
    fn default() -> Self {
        // Sydney Buses Mobitec flipdot destination boards are typically 112 dots across and 16 dots high
        Self::new(112, 16)
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, Default)]
pub enum FlipdotState {
    #[default]
    Off = 0,
    On = 1,
}

impl FlipdotState {
    /// Return the flipped version of this state
    /// Off -> On and On -> Off
    fn to_flip(&self) -> FlipdotState {
        match self {
            FlipdotState::Off => FlipdotState::On,
            FlipdotState::On => FlipdotState::Off,
        }
    }
}
