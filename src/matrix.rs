/// Digital representation of a [flip-dot display](https://en.wikipedia.org/wiki/Flip-disc_display)
///
/// 2D array of a fixed width and height, where each element is a [`FlipdotState`] representing that
/// single dot's state (either [`FlipdotState::On`] or [`FlipdotState::Off`]).
pub struct FlipdotMatrix {
    dots: Vec<FlipdotState>,
    width: usize,  // no. cols
    height: usize, // no. rows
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

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Get the flat index of a specific 2D coordinate
    ///
    /// Returns [`None`] if the coordinates provided are out of bounds
    fn get_idx(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None; // out of bounds
        }
        Some(x + y * self.width)
    }

    /// Returns the state of a specific flipdot at the provided coordinates, with the top-left corner
    /// being `(0, 0)`.
    ///
    /// Returns [`None`] if the coordinates are out of bounds
    pub fn get(&self, x: usize, y: usize) -> Option<FlipdotState> {
        self.get_idx(x, y).map(|idx| self.dots[idx])
    }

    /// Set the state of a dot a specified coordinate. If the coordinates are out of range, nothing
    /// happens
    pub fn set(&mut self, x: usize, y: usize, state: FlipdotState) {
        if let Some(idx) = self.get_idx(x, y) {
            self.dots[idx] = state;
        }
    }

    /// Invert this [`FlipdotMatrix`] by toggling all the [`FlipdotState`]s contained within.
    pub fn invert(&mut self) {
        for dot in self.dots.iter_mut() {
            *dot = dot.to_flip()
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
}

/// Borrowed rectangular view (i.e. "block") of a larger [`FlipdotMatrix`]
pub struct FlipdotBlock<'a> {
    matrix: &'a FlipdotMatrix,
    /// x-coord of the top left corner of this block
    x: usize,
    /// y-coord of the top left corner of this block
    y: usize,
    /// Width of this block
    width: usize,
    /// Height of this block
    height: usize,
}

impl<'a> FlipdotBlock<'a> {
    /// `(x, y)` position of the block's top left dot in the original [`FlipdotMatrix`]
    pub fn origin(&self) -> (usize, usize) {
        (self.x, self.y)
    }

    /// Width of this block
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height of this block
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the state of a dot in the block with relative coordinates
    ///
    /// Returns [`None`] if the dot is out of the bounds of this block
    pub fn get(&self, x: usize, y: usize) -> Option<FlipdotState> {
        if x >= self.width || y >= self.height {
            return None;
        }

        self.matrix.get(self.x + x, self.y + y)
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
