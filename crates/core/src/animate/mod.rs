use std::sync::LazyLock;

use display_info::DisplayInfo;

pub static FRAME_RATE: LazyLock<f32> =
    LazyLock::new(|| DisplayInfo::all().unwrap().first().unwrap().frequency);

mod animation;
mod direction;
mod params;
mod repeat;
mod time;
mod types;

pub use animation::Animation;
pub use direction::AnimationDirection;
pub use params::AnimateParameters;
pub use repeat::AnimationRepeat;
pub(crate) use types::{CachedTick, Playhead, RepeatAdjust, TickKey};
