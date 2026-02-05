// We can use the Ease enum, or just simply call the ease function directly.
use animr::{Lerp, ease::Ease};
// use animr::ease::ease_out_bounce;

#[derive(Lerp, Debug, PartialEq)]
pub struct Color(u8, u8, u8);

fn main() {
    let start = Color(0, 0, 0);
    let end = Color(255, 255, 255);

    // ease_out_bounce(..)
    let easing = Ease::EaseOutBounce;

    let steps = 144;

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let eased = easing.apply(t);
        let lerped = Color::lerp(&start, &end, eased);
        println!("Color: {lerped:?} {eased}");
    }
}
