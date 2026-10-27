/// Digital representation of a [flip-dot display](https://en.wikipedia.org/wiki/Flip-disc_display)
///
/// 2D array of a fixed width and height, where each element is a [`FlipdotState`] representing that
/// single dot's state (either [`FlipdotState::On`] or [`FlipdotState::Off`]).
pub struct FlipdotMatrix {
    dots: Vec<FlipdotState>,
    width: usize, // no. cols
    height: usize // no. rows
}

impl FlipdotMatrix {
    /// Create a new, empty [`FlipdotMatrix`] of the specified size. All dots default to off.
    pub fn new(width: usize, height: usize) -> FlipdotMatrix {
        let size = width * height;
        let mut dots = Vec::with_capacity(size);
        dots.fill(FlipdotState::default());
        Self {
            dots,
            width,
            height
        }
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    /// Get the flat index of a specific 2D coordinate
    ///
    /// Returns [`None`] if the coordinates provided are out of bounds
    fn get_idx(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None // out of bounds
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

    /// Invert this [`FlipdotMatrix`] by toggling all the [`FlipdotState`]s contained within.
    pub fn invert(&mut self) {
        for dot in self.dots.iter_mut() {
            *dot = dot.to_flip()
        }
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
    On = 1
}

impl FlipdotState {
    /// Return the flipped version of this state
    /// Off -> On and On -> Off
    fn to_flip(&self) -> FlipdotState {
        match self {
            FlipdotState::Off => FlipdotState::On,
            FlipdotState::On => FlipdotState::Off
        }
    }
}