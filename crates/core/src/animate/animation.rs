use std::time::{Duration, Instant};

use crate::Lerp;

use super::{
    AnimateParameters, AnimationDirection, AnimationRepeat, CachedTick, FRAME_RATE, Playhead,
    RepeatAdjust, TickKey,
    time::{quantize_fps, quantize_steps},
};

#[derive(Debug)]
pub struct Animation<T>
where
    T: Lerp + Clone,
{
    /// The keyframes to animate between.
    /// The percantage is between 0.0 and 1.0, and keyframes should be added in ascending order and have a value at 0.0 and 1.0.
    keyframes: Vec<(f32, T)>,
    /// The parameters for the animation.
    parameters: AnimateParameters,

    // Logic related.
    direction: AnimationDirection,
    start_time: Option<Instant>,
    finished: bool,
    last_tick: Option<CachedTick<T>>,
}

impl<T> Animation<T>
where
    T: Lerp + Clone,
{
    /// Create a new animation with the given keyframes and parameters.
    pub fn new(keyframes: Vec<(f32, T)>, parameters: AnimateParameters) -> Self {
        Self {
            keyframes,
            direction: parameters.direction,
            parameters,
            start_time: None,
            finished: false,
            last_tick: None,
        }
    }

    /// Start the animation
    /// (just resets internal state).
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
        self.finished = false;
        self.last_tick = None;
    }

    /// Reverse the animation smoothly.
    pub fn reverse(&mut self) {
        let Some(start_time) = self.start_time else {
            self.direction = self.direction.reversed();
            self.last_tick = None;
            return;
        };

        let duration = self.parameters.duration.max(f32::EPSILON);
        let elapsed = self.elapsed_quantized(start_time);
        let total_iterations = elapsed / duration;

        let mut playhead = Self::playhead_from_total_iterations(total_iterations);
        let adjust = self.repeat_adjust(total_iterations, &mut playhead);

        if adjust.stop_at_start {
            self.direction = self.direction.reversed();
            self.finished = true;
            self.last_tick = None;
            return;
        }

        // Adjust the animation's current iteration time so that the
        // current pose stays continuous while the playback direction flips.
        let mut new_local = 1.0 - playhead.local;

        // Avoid landing exactly on an iteration boundary for iteration>0, because `tick()`
        // treats local~0 as "end of previous iteration" (which would reintroduce a jump).
        if playhead.iteration > 0 && new_local <= f32::EPSILON {
            new_local = f32::EPSILON;
        }

        let new_elapsed = duration * (playhead.iteration as f32 + new_local);
        self.start_time = Some(Instant::now() - Duration::from_secs_f32(new_elapsed.max(0.0)));

        self.direction = self.direction.reversed();
        self.finished = false;
        self.last_tick = None;
    }

    /// Set the direction of the animation.
    pub fn set_direction(&mut self, direction: AnimationDirection) {
        self.direction = direction;
        self.last_tick = None;
    }

    /// Assign the current tick to the target.
    pub fn advance(&mut self, target: &mut T) {
        *target = self.tick();
    }

    /// Tick the animation (should be called every frame).
    pub fn tick(&mut self) -> T {
        if self.finished {
            return self.last_tick.as_ref().unwrap().value.clone();
        }

        let duration = self.parameters.duration.max(f32::EPSILON);
        let start_time = self
            .start_time
            .expect("Animation::start() must be called first");
        let elapsed = self.elapsed_quantized(start_time);

        // Determine progress within an iteration.
        let total_iterations = elapsed / duration;
        let mut playhead = Self::playhead_from_total_iterations(total_iterations);

        // Apply repeat (iteration count).
        let adjust = self.repeat_adjust(total_iterations, &mut playhead);
        if adjust.finished {
            self.finished = true;
        }

        // Map local progress based on direction + iteration parity.
        let mut t = self.map_direction(playhead, adjust.force_start_pose);

        // Quantize the progress to steps.
        t = quantize_steps(t, self.parameters.steps);

        let tick_key = TickKey {
            frame_key: elapsed,
            step_key: t,
            direction: self.direction,
        };

        if let Some(last_tick) = &self.last_tick {
            if last_tick.key.frame_key == tick_key.frame_key
                && last_tick.key.step_key == tick_key.step_key
                && last_tick.key.direction == tick_key.direction
            {
                return last_tick.value.clone();
            }
        }

        let lerped = self.sample(t);

        self.last_tick = Some(CachedTick {
            key: tick_key,
            value: lerped.clone(),
        });

        lerped
    }

    /// Check if the animation has finished.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Calculate the elapsed time quantized to the nearest frame.
    fn elapsed_quantized(&self, start_time: Instant) -> f32 {
        quantize_fps(start_time.elapsed().as_secs_f32().max(0.0), *FRAME_RATE)
    }

    /// Return info about current iteration.
    fn playhead_from_total_iterations(total_iterations: f32) -> Playhead {
        let mut iteration = total_iterations.floor().max(0.0) as u64;
        let mut local = total_iterations.fract().clamp(0.0, 1.0);

        // Edge-case: if we land exactly on an iteration boundary, treat it as
        // local=1.0 of the previous iteration (CSS-like expectation).
        if total_iterations > 0.0 && local <= f32::EPSILON {
            iteration = iteration.saturating_sub(1);
            local = 1.0;
        }

        Playhead { iteration, local }
    }

    /// Adjust the animation based on the repeat parameter.
    fn repeat_adjust(&self, total_iterations: f32, playhead: &mut Playhead) -> RepeatAdjust {
        match self.parameters.repeat {
            AnimationRepeat::Infinite => RepeatAdjust {
                force_start_pose: false,
                finished: false,
                stop_at_start: false,
            },
            AnimationRepeat::Count(count) => {
                // 0 iterations: don't play.
                if count == 0 {
                    playhead.iteration = 0;
                    playhead.local = 0.0;
                    return RepeatAdjust {
                        force_start_pose: true,
                        finished: true,
                        stop_at_start: true,
                    };
                }

                // Past the end: clamp to final pose and finish.
                if total_iterations >= count as f32 {
                    playhead.iteration = (count as u64).saturating_sub(1);
                    playhead.local = 1.0;
                    return RepeatAdjust {
                        force_start_pose: false,
                        finished: true,
                        stop_at_start: false,
                    };
                }

                RepeatAdjust {
                    force_start_pose: false,
                    finished: false,
                    stop_at_start: false,
                }
            }
        }
    }

    /// Map the local progress based on direction + iteration parity.
    fn map_direction(&self, playhead: Playhead, force_start_pose: bool) -> f32 {
        if force_start_pose {
            return 0.0;
        }

        match self.direction {
            AnimationDirection::Normal => playhead.local,
            AnimationDirection::Reverse => 1.0 - playhead.local,
            AnimationDirection::Alternate => {
                if playhead.iteration % 2 == 0 {
                    playhead.local
                } else {
                    1.0 - playhead.local
                }
            }
            AnimationDirection::AlternateReverse => {
                if playhead.iteration % 2 == 0 {
                    1.0 - playhead.local
                } else {
                    playhead.local
                }
            }
        }
    }

    /// Generate a sample using `t` as the progress
    fn sample(&self, t: f32) -> T {
        // Find the current segment `t` is in
        let kfs = &self.keyframes;
        let mut idx = 0usize;
        while idx + 1 < kfs.len() && t > kfs[idx + 1].0 {
            idx += 1;
        }

        let (p0, v0) = &kfs[idx];
        let (p1, v1) = &kfs[(idx + 1).min(kfs.len() - 1)];

        // Interpolate locally between the two keyframes
        let local_t = ((t - p0) / (p1 - p0)).clamp(0.0, 1.0);
        let eased = self.parameters.ease.apply(local_t);

        T::lerp(v0, v1, eased)
    }
}
