/// A trait for linear interpolation between two values.
pub trait Lerp {
    /// Linearly interpolate between `start` and `end` by a percentage `t`.
    fn lerp(start: &Self, end: &Self, t: f32) -> Self;
}

macro_rules! lerp_impl {
    ($($type:ty),*) => {
        $(
            impl Lerp for $type {
                fn lerp(start: &Self, end: &Self, t: f32) -> Self {
                    (*start as f32 + (*end as f32 - *start as f32) * t) as Self
                }
            }
        )*
    };
}

lerp_impl! { f32, f64, u8, u16, u32, u64, u128, i8, i16, i32, i64, i128 }
