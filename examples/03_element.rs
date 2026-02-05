use animr::{AnimateParameters, Animation, AnimationDirection, AnimationRepeat, Ease, Lerp};
use macroquad::{
    color::{BLACK, Color as MColor},
    shapes::draw_rectangle,
    window::{clear_background, next_frame},
};

#[derive(Lerp, Debug, PartialEq, Clone)]
pub struct Vector2 {
    x: f32,
    y: f32,
}

#[derive(Lerp, Debug, PartialEq, Clone)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

#[derive(Lerp, Debug, PartialEq, Clone)]
pub struct Element {
    position: Vector2,
    size: Vector2,
    color: Color,
}

#[macroquad::main("Animation")]
async fn main() {
    let mut element = Element {
        position: Vector2 { x: 60.0, y: 60.0 },
        size: Vector2 { x: 40.0, y: 40.0 },
        color: Color {
            r: 255,
            g: 80,
            b: 80,
            a: 255,
        },
    };

    let timeline = vec![
        // 1. Appear — small, opaque, calm
        (
            0.0,
            Element {
                position: Vector2 { x: 60.0, y: 60.0 },
                size: Vector2 { x: 40.0, y: 40.0 },
                color: Color {
                    r: 255,
                    g: 80,
                    b: 80,
                    a: 255,
                },
            },
        ),
        // 2. Fast expansion + diagonal travel
        (
            0.18,
            Element {
                position: Vector2 { x: 520.0, y: 90.0 },
                size: Vector2 { x: 260.0, y: 260.0 },
                color: Color {
                    r: 255,
                    g: 200,
                    b: 40,
                    a: 220,
                },
            },
        ),
        // 3. Overshoot (shows easing quality)
        (
            0.32,
            Element {
                position: Vector2 { x: 580.0, y: 120.0 },
                size: Vector2 { x: 300.0, y: 300.0 },
                color: Color {
                    r: 120,
                    g: 255,
                    b: 120,
                    a: 180,
                },
            },
        ),
        // 4. Settle downward, shrink slightly
        (
            0.5,
            Element {
                position: Vector2 { x: 420.0, y: 360.0 },
                size: Vector2 { x: 200.0, y: 200.0 },
                color: Color {
                    r: 80,
                    g: 160,
                    b: 255,
                    a: 200,
                },
            },
        ),
        // 5. Snap to corner, regain opacity
        (
            0.72,
            Element {
                position: Vector2 { x: 80.0, y: 420.0 },
                size: Vector2 { x: 120.0, y: 120.0 },
                color: Color {
                    r: 160,
                    g: 80,
                    b: 255,
                    a: 255,
                },
            },
        ),
        // 6. Return home (perfect loop)
        (
            1.0,
            Element {
                position: Vector2 { x: 60.0, y: 60.0 },
                size: Vector2 { x: 40.0, y: 40.0 },
                color: Color {
                    r: 255,
                    g: 80,
                    b: 80,
                    a: 255,
                },
            },
        ),
    ];

    let mut animation = Animation::new(
        timeline,
        AnimateParameters {
            duration: 10.0,
            repeat: AnimationRepeat::Infinite,
            ..Default::default()
        },
    );

    animation.start();
    loop {
        clear_background(BLACK);
        draw_rectangle(
            element.position.x,
            element.position.y,
            element.size.x,
            element.size.y,
            MColor::from_rgba(
                element.color.r,
                element.color.g,
                element.color.b,
                element.color.a,
            ),
        );

        animation.advance(&mut element);

        next_frame().await
    }
}
