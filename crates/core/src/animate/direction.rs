#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationDirection {
    /// 0 -> 1
    #[default]
    Normal,
    /// 1 -> 0
    Reverse,
    /// alternates each iteration, starts from: 0 -> 1
    Alternate,
    /// alternates each iteration, starts from: 1 -> 0
    AlternateReverse,
}

impl AnimationDirection {
    /// Reverse the direction of the animation
    pub fn reversed(self) -> Self {
        match self {
            Self::Normal => Self::Reverse,
            Self::Reverse => Self::Normal,
            Self::Alternate => Self::AlternateReverse,
            Self::AlternateReverse => Self::Alternate,
        }
    }
}
