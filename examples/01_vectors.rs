use animr::Lerp;

#[derive(Lerp, Debug, PartialEq)]
pub struct Vector2 {
    x: f32,
    y: f32,
}

#[derive(Lerp, Debug, PartialEq)]
pub struct Vector3(f32, f32, f32);

fn main() {
    // Named fields
    let start = Vector2 { x: 0.0, y: 5.0 };
    let end = Vector2 { x: 10.0, y: 7.0 };
    let t = 0.5;
    let lerped = Vector2::lerp(&start, &end, t);
    assert_eq!(lerped, Vector2 { x: 5.0, y: 6.0 });

    // Unnamed fields
    let start = Vector3(0.0, 5.0, 10.0);
    let end = Vector3(10.0, 7.0, 12.0);
    let t = 0.5;
    let lerped = Vector3::lerp(&start, &end, t);
    assert_eq!(lerped, Vector3(5.0, 6.0, 11.0));
}
