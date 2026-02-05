use animr::Lerp;

// We can derive Lerp for named structs
#[derive(Lerp, Debug, PartialEq)]
pub struct Vector2 {
    x: f32,
    y: f32,
}

// and also unamed structs.
#[derive(Lerp, Debug, PartialEq)]
pub struct Vector3(f32, f32, f32);

fn main() {
    let start = Vector2 { x: 0.0, y: 5.0 };
    let end = Vector2 { x: 10.0, y: 7.0 };
    let t = 0.5;
    // lerp baisically gives us the point between two numbers based on the percentage (linear interpolation).
    let lerped = Vector2::lerp(&start, &end, t);
    assert_eq!(lerped, Vector2 { x: 5.0, y: 6.0 });

    let start = Vector3(0.0, 5.0, 10.0);
    let end = Vector3(10.0, 7.0, 12.0);
    let t = 0.5;
    // works for unamed as well.
    let lerped = Vector3::lerp(&start, &end, t);
    assert_eq!(lerped, Vector3(5.0, 6.0, 11.0));
}
