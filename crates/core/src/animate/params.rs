use crate::ease::Ease;

use super::{AnimationDirection, AnimationRepeat};

#[derive(Debug, Clone)]
pub struct AnimateParameters {
    /// The ease function to use for the animation
    pub ease: Ease,
    /// The duration of the animation in seconds
    pub duration: f32,
    /// The number of steps to take for the animation
    pub steps: i32,
    /// The number of times to repeat the animation
    pub repeat: AnimationRepeat,
    /// The direction to play the animation
    pub direction: AnimationDirection,
}

impl Default for AnimateParameters {
    fn default() -> Self {
        Self {
            ease: Ease::default(),
            duration: 1.0,
            steps: 0,
            repeat: AnimationRepeat::default(),
            direction: AnimationDirection::default(),
        }
    }
}
