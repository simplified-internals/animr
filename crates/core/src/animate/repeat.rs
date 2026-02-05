#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationRepeat {
    /// Repeat the animation a specific number of times
    Count(u32),
    /// Repeat the animation infinitely
    Infinite,
}

impl Default for AnimationRepeat {
    fn default() -> Self {
        Self::Count(1)
    }
}
