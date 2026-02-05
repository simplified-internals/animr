use super::AnimationDirection;

#[derive(Debug)]
pub(crate) struct TickKey {
    pub(crate) frame_key: f32,
    pub(crate) step_key: f32,
    pub(crate) direction: AnimationDirection,
}

#[derive(Debug)]
pub(crate) struct CachedTick<T> {
    pub(crate) key: TickKey,
    pub(crate) value: T,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Playhead {
    /// The current iteration of the animation
    pub(crate) iteration: u64,
    /// The progress within the current iteration
    pub(crate) local: f32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RepeatAdjust {
    /// Whether to force the start pose
    pub(crate) force_start_pose: bool,
    /// Whether the animation has finished
    pub(crate) finished: bool,
    /// Whether to stop at the start
    pub(crate) stop_at_start: bool,
}
