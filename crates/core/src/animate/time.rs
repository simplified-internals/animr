/// Snaps the elapsed time to the nearest frame
pub(crate) fn quantize_fps(elapsed: f32, fps: f32) -> f32 {
    if fps.is_finite() && fps > 0.0 {
        (elapsed * fps).floor() / fps
    } else {
        elapsed
    }
}

/// Snaps the elapsed time to the nearest step
pub(crate) fn quantize_steps(elapsed: f32, steps: i32) -> f32 {
    if steps > 0 {
        (elapsed * steps as f32).floor() / steps as f32
    } else {
        elapsed
    }
}
