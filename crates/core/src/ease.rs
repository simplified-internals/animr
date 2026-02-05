use paste::paste;
use std::f32::consts::PI;

macro_rules! ease_functions {
    ($($name:ident => $math:expr ),* $(,)?) => {
        paste! {
            $(
                pub fn [< $name:snake >] (x: f32) -> f32 {
                    $math
                }
            )*

            pub enum Ease {
                $(
                    [< $name:camel >],
                )*
            }


            impl Ease {
                pub fn get_function(&self) -> fn(f32) -> f32 {
                        match self {
                            $(
                                Ease::[< $name:camel >] => [< $name:snake >],
                            )*
                        }

                }
                pub fn apply(&self, x: f32) -> f32 {
                    match self {
                        $(
                            Ease::[< $name:camel >] => $math,
                        )*
                    }
                }
            }
        }
    };
}

// Checkout https://easings.net for all the functions here.

// ease_functions! {
//     ease_in_sine => 1.0 - f32::cos(x * PI / 2.0),
//     ease_out_sine => f32::sin(x * PI / 2.0),
//     ease_in_out_sine => -(f32::cos(PI * x) - 1.0) / 2.0,
//     ease_in_quad => f32::powf(x, 2.0),
//     ease_out_quad => 1.0 - f32::powf(1.0 - x, 2.0),
//     ease_in_out_quad => if x < 0.5 {
//         2.0 * f32::powf(x, 2.0)
//     } else {
//         1.0 - f32::powf(-2.0 * x + 2.0, 2.0) / 2.0
//     },
//     ease_in_cubic => f32::powf(x, 3.0),
//     ease_out_cubic => 1.0 - f32::powf(1.0 - x, 3.0),
//     ease_in_out_cubic => if x < 0.5 {
//         4.0 * f32::powf(x, 3.0)
//     } else {
//         1.0 - f32::powf(-2.0 * x + 2.0, 3.0) / 2.0
//     },
//     ease_in_quart => f32::powf(x, 4.0),
//     ease_out_quart => 1.0 - f32::powf(1.0 - x, 4.0),
//     ease_in_out_quart => if x < 0.5 {
//         8.0 * f32::powf(x, 4.0)
//     } else {
//         1.0 - f32::powf(-2.0 * x + 2.0, 4.0) / 2.0
//     },
//     ease_in_quint => f32::powf(x, 5.0),
//     ease_out_quint => 1.0 - f32::powf(1.0 - x, 5.0),
//     ease_in_out_quint => if x < 0.5 {
//         16.0 * f32::powf(x, 5.0)
//     } else {
//         1.0 - f32::powf(-2.0 * x + 2.0, 5.0) / 2.0
//     },
//     ease_in_expo => if x == 0.0 {
//         0.0
//     } else {
//         f32::powf(2.0, 10.0 * x - 10.0)
//     },
//     ease_out_expo => if x == 1.0 {
//         1.0
//     } else {
//         1.0 - f32::powf(2.0, -10.0 * x)
//     },
//     ease_in_out_expo => if x == 0.0 {
//         0.0
//     } else if x == 1.0 {
//         1.0
//     } else {
//         if x < 0.5 {
//             f32::powf(2.0, 20.0 * x - 10.0) / 2.0
//         } else {
//             (2.0 - f32::powf(2.0, -20.0 * x + 10.0)) / 2.0
//         }
//     },
//     ease_in_circ => 1.0 - f32::sqrt(1.0 - f32::powf(x, 2.0)),
//     ease_out_circ => f32::sqrt(1.0 - f32::powf(x - 1.0, 2.0)),
//     ease_in_out_circ => if x < 0.5 {
//         (1.0 - f32::sqrt(1.0 - f32::powf(2.0 * x, 2.0))) / 2.0
//     } else {
//         (f32::sqrt(1.0 - f32::powf(-2.0 * x + 2.0, 2.0)) + 1.0) / 2.0
//     },
//     ease_in_back => 2.70158 * f32::powf(x, 3.0) - 1.70158 * f32::powf(x, 2.0),
//     ease_out_back => 1.0 + 2.70158 * f32::powf(x - 1.0, 3.0) + 1.70158 * f32::powf(x - 1.0, 2.0),
//     ease_in_out_back => if x < 0.5 {
//         (f32::powf(2.0 * x, 2.0) * ((1.70158 * 1.525 + 1.0) * 2.0 * x - 1.70158 * 1.525)) / 2.0
//     } else {
//         (f32::powf(2.0 * x - 2.0, 2.0)
//             * ((1.70158 * 1.525 + 1.0) * (x * 2.0 - 2.0) + 1.70158 * 1.525)
//             + 2.0)
//             / 2.0
//     },
//     ease_in_elastic => if x == 0.0 {
//         0.0
//     } else if x == 1.0 {
//         1.0
//     } else {
//         -f32::powf(2.0, 10.0 * x - 10.0) * f32::sin((x * 10.0 - 10.75) * (2.0 * PI) / 3.0)
//     },
//     ease_out_elastic => if x == 0.0 {
//         0.0
//     } else if x == 1.0 {
//         1.0
//     } else {
//         f32::powf(2.0, -10.0 * x) * f32::sin((x * 10.0 - 0.75) * (2.0 * PI) / 3.0) + 1.0
//     },
//     ease_in_out_elastic => if x == 0.0 {
//         0.0
//     } else if x == 1.0 {
//         1.0
//     } else if x < 0.5 {
//         -(f32::powf(2.0, 20.0 * x - 10.0) * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5)) / 2.0
//     } else {
//         (f32::powf(2.0, -20.0 * x + 10.0) * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5)) / 2.0
//             + 1.0
//     },
//     ease_in_bounce => 1.0 - ease_out_bounce(1.0 - x),
//     ease_out_bounce => if x < 1.0 / 2.75 {
//         7.5625 * x * x
//     } else if x < 2.0 / 2.75 {
//         7.5625 * (x - 1.5 / 2.75) * (x - 1.5 / 2.75) + 0.75
//     } else if x < 2.5 / 2.75 {
//         7.5625 * (x - 2.25 / 2.75) * (x - 2.25 / 2.75) + 0.9375
//     } else {
//         7.5625 * (x - 2.625 / 2.75) * (x - 2.625 / 2.75) + 0.984375
//     },
//     ease_in_out_bounce => if x < 0.5 {
//         (1.0 - ease_out_bounce(1.0 - 2.0 * x)) / 2.0
//     } else {
//         (1.0 + ease_out_bounce(2.0 * x - 1.0)) / 2.0
//     },
// }

// Uncommenting the macro will throw an error which I can't find out how to ignore.
// Below is the expansion of the above macro.

pub fn ease_in_sine(x: f32) -> f32 {
    1.0 - f32::cos(x * PI / 2.0)
}
pub fn ease_out_sine(x: f32) -> f32 {
    f32::sin(x * PI / 2.0)
}
pub fn ease_in_out_sine(x: f32) -> f32 {
    -(f32::cos(PI * x) - 1.0) / 2.0
}
pub fn ease_in_quad(x: f32) -> f32 {
    f32::powf(x, 2.0)
}
pub fn ease_out_quad(x: f32) -> f32 {
    1.0 - f32::powf(1.0 - x, 2.0)
}
pub fn ease_in_out_quad(x: f32) -> f32 {
    if x < 0.5 {
        2.0 * f32::powf(x, 2.0)
    } else {
        1.0 - f32::powf(-2.0 * x + 2.0, 2.0) / 2.0
    }
}
pub fn ease_in_cubic(x: f32) -> f32 {
    f32::powf(x, 3.0)
}
pub fn ease_out_cubic(x: f32) -> f32 {
    1.0 - f32::powf(1.0 - x, 3.0)
}
pub fn ease_in_out_cubic(x: f32) -> f32 {
    if x < 0.5 {
        4.0 * f32::powf(x, 3.0)
    } else {
        1.0 - f32::powf(-2.0 * x + 2.0, 3.0) / 2.0
    }
}
pub fn ease_in_quart(x: f32) -> f32 {
    f32::powf(x, 4.0)
}
pub fn ease_out_quart(x: f32) -> f32 {
    1.0 - f32::powf(1.0 - x, 4.0)
}
pub fn ease_in_out_quart(x: f32) -> f32 {
    if x < 0.5 {
        8.0 * f32::powf(x, 4.0)
    } else {
        1.0 - f32::powf(-2.0 * x + 2.0, 4.0) / 2.0
    }
}
pub fn ease_in_quint(x: f32) -> f32 {
    f32::powf(x, 5.0)
}
pub fn ease_out_quint(x: f32) -> f32 {
    1.0 - f32::powf(1.0 - x, 5.0)
}
pub fn ease_in_out_quint(x: f32) -> f32 {
    if x < 0.5 {
        16.0 * f32::powf(x, 5.0)
    } else {
        1.0 - f32::powf(-2.0 * x + 2.0, 5.0) / 2.0
    }
}
pub fn ease_in_expo(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else {
        f32::powf(2.0, 10.0 * x - 10.0)
    }
}
pub fn ease_out_expo(x: f32) -> f32 {
    if x == 1.0 {
        1.0
    } else {
        1.0 - f32::powf(2.0, -10.0 * x)
    }
}
pub fn ease_in_out_expo(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else if x == 1.0 {
        1.0
    } else {
        if x < 0.5 {
            f32::powf(2.0, 20.0 * x - 10.0) / 2.0
        } else {
            (2.0 - f32::powf(2.0, -20.0 * x + 10.0)) / 2.0
        }
    }
}
pub fn ease_in_circ(x: f32) -> f32 {
    1.0 - f32::sqrt(1.0 - f32::powf(x, 2.0))
}
pub fn ease_out_circ(x: f32) -> f32 {
    f32::sqrt(1.0 - f32::powf(x - 1.0, 2.0))
}
pub fn ease_in_out_circ(x: f32) -> f32 {
    if x < 0.5 {
        (1.0 - f32::sqrt(1.0 - f32::powf(2.0 * x, 2.0))) / 2.0
    } else {
        (f32::sqrt(1.0 - f32::powf(-2.0 * x + 2.0, 2.0)) + 1.0) / 2.0
    }
}
pub fn ease_in_back(x: f32) -> f32 {
    2.70158 * f32::powf(x, 3.0) - 1.70158 * f32::powf(x, 2.0)
}
pub fn ease_out_back(x: f32) -> f32 {
    1.0 + 2.70158 * f32::powf(x - 1.0, 3.0) + 1.70158 * f32::powf(x - 1.0, 2.0)
}
pub fn ease_in_out_back(x: f32) -> f32 {
    if x < 0.5 {
        (f32::powf(2.0 * x, 2.0) * ((1.70158 * 1.525 + 1.0) * 2.0 * x - 1.70158 * 1.525)) / 2.0
    } else {
        (f32::powf(2.0 * x - 2.0, 2.0)
            * ((1.70158 * 1.525 + 1.0) * (x * 2.0 - 2.0) + 1.70158 * 1.525)
            + 2.0)
            / 2.0
    }
}
pub fn ease_in_elastic(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else if x == 1.0 {
        1.0
    } else {
        -f32::powf(2.0, 10.0 * x - 10.0) * f32::sin((x * 10.0 - 10.75) * (2.0 * PI) / 3.0)
    }
}
pub fn ease_out_elastic(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else if x == 1.0 {
        1.0
    } else {
        f32::powf(2.0, -10.0 * x) * f32::sin((x * 10.0 - 0.75) * (2.0 * PI) / 3.0) + 1.0
    }
}
pub fn ease_in_out_elastic(x: f32) -> f32 {
    if x == 0.0 {
        0.0
    } else if x == 1.0 {
        1.0
    } else if x < 0.5 {
        -(f32::powf(2.0, 20.0 * x - 10.0) * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5)) / 2.0
    } else {
        (f32::powf(2.0, -20.0 * x + 10.0) * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5)) / 2.0
            + 1.0
    }
}
pub fn ease_in_bounce(x: f32) -> f32 {
    1.0 - ease_out_bounce(1.0 - x)
}
pub fn ease_out_bounce(x: f32) -> f32 {
    if x < 1.0 / 2.75 {
        7.5625 * x * x
    } else if x < 2.0 / 2.75 {
        7.5625 * (x - 1.5 / 2.75) * (x - 1.5 / 2.75) + 0.75
    } else if x < 2.5 / 2.75 {
        7.5625 * (x - 2.25 / 2.75) * (x - 2.25 / 2.75) + 0.9375
    } else {
        7.5625 * (x - 2.625 / 2.75) * (x - 2.625 / 2.75) + 0.984375
    }
}
pub fn ease_in_out_bounce(x: f32) -> f32 {
    if x < 0.5 {
        (1.0 - ease_out_bounce(1.0 - 2.0 * x)) / 2.0
    } else {
        (1.0 + ease_out_bounce(2.0 * x - 1.0)) / 2.0
    }
}

#[derive(Default, Debug, Clone)]
pub enum Ease {
    #[default]
    EaseInSine,
    EaseOutSine,
    EaseInOutSine,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInQuart,
    EaseOutQuart,
    EaseInOutQuart,
    EaseInQuint,
    EaseOutQuint,
    EaseInOutQuint,
    EaseInExpo,
    EaseOutExpo,
    EaseInOutExpo,
    EaseInCirc,
    EaseOutCirc,
    EaseInOutCirc,
    EaseInBack,
    EaseOutBack,
    EaseInOutBack,
    EaseInElastic,
    EaseOutElastic,
    EaseInOutElastic,
    EaseInBounce,
    EaseOutBounce,
    EaseInOutBounce,
}
impl Ease {
    pub fn get_function(&self) -> fn(f32) -> f32 {
        match self {
            Ease::EaseInSine => ease_in_sine,
            Ease::EaseOutSine => ease_out_sine,
            Ease::EaseInOutSine => ease_in_out_sine,
            Ease::EaseInQuad => ease_in_quad,
            Ease::EaseOutQuad => ease_out_quad,
            Ease::EaseInOutQuad => ease_in_out_quad,
            Ease::EaseInCubic => ease_in_cubic,
            Ease::EaseOutCubic => ease_out_cubic,
            Ease::EaseInOutCubic => ease_in_out_cubic,
            Ease::EaseInQuart => ease_in_quart,
            Ease::EaseOutQuart => ease_out_quart,
            Ease::EaseInOutQuart => ease_in_out_quart,
            Ease::EaseInQuint => ease_in_quint,
            Ease::EaseOutQuint => ease_out_quint,
            Ease::EaseInOutQuint => ease_in_out_quint,
            Ease::EaseInExpo => ease_in_expo,
            Ease::EaseOutExpo => ease_out_expo,
            Ease::EaseInOutExpo => ease_in_out_expo,
            Ease::EaseInCirc => ease_in_circ,
            Ease::EaseOutCirc => ease_out_circ,
            Ease::EaseInOutCirc => ease_in_out_circ,
            Ease::EaseInBack => ease_in_back,
            Ease::EaseOutBack => ease_out_back,
            Ease::EaseInOutBack => ease_in_out_back,
            Ease::EaseInElastic => ease_in_elastic,
            Ease::EaseOutElastic => ease_out_elastic,
            Ease::EaseInOutElastic => ease_in_out_elastic,
            Ease::EaseInBounce => ease_in_bounce,
            Ease::EaseOutBounce => ease_out_bounce,
            Ease::EaseInOutBounce => ease_in_out_bounce,
        }
    }
    pub fn apply(&self, x: f32) -> f32 {
        match self {
            Ease::EaseInSine => 1.0 - f32::cos(x * PI / 2.0),
            Ease::EaseOutSine => f32::sin(x * PI / 2.0),
            Ease::EaseInOutSine => -(f32::cos(PI * x) - 1.0) / 2.0,
            Ease::EaseInQuad => f32::powf(x, 2.0),
            Ease::EaseOutQuad => 1.0 - f32::powf(1.0 - x, 2.0),
            Ease::EaseInOutQuad => {
                if x < 0.5 {
                    2.0 * f32::powf(x, 2.0)
                } else {
                    1.0 - f32::powf(-2.0 * x + 2.0, 2.0) / 2.0
                }
            }
            Ease::EaseInCubic => f32::powf(x, 3.0),
            Ease::EaseOutCubic => 1.0 - f32::powf(1.0 - x, 3.0),
            Ease::EaseInOutCubic => {
                if x < 0.5 {
                    4.0 * f32::powf(x, 3.0)
                } else {
                    1.0 - f32::powf(-2.0 * x + 2.0, 3.0) / 2.0
                }
            }
            Ease::EaseInQuart => f32::powf(x, 4.0),
            Ease::EaseOutQuart => 1.0 - f32::powf(1.0 - x, 4.0),
            Ease::EaseInOutQuart => {
                if x < 0.5 {
                    8.0 * f32::powf(x, 4.0)
                } else {
                    1.0 - f32::powf(-2.0 * x + 2.0, 4.0) / 2.0
                }
            }
            Ease::EaseInQuint => f32::powf(x, 5.0),
            Ease::EaseOutQuint => 1.0 - f32::powf(1.0 - x, 5.0),
            Ease::EaseInOutQuint => {
                if x < 0.5 {
                    16.0 * f32::powf(x, 5.0)
                } else {
                    1.0 - f32::powf(-2.0 * x + 2.0, 5.0) / 2.0
                }
            }
            Ease::EaseInExpo => {
                if x == 0.0 {
                    0.0
                } else {
                    f32::powf(2.0, 10.0 * x - 10.0)
                }
            }
            Ease::EaseOutExpo => {
                if x == 1.0 {
                    1.0
                } else {
                    1.0 - f32::powf(2.0, -10.0 * x)
                }
            }
            Ease::EaseInOutExpo => {
                if x == 0.0 {
                    0.0
                } else if x == 1.0 {
                    1.0
                } else {
                    if x < 0.5 {
                        f32::powf(2.0, 20.0 * x - 10.0) / 2.0
                    } else {
                        (2.0 - f32::powf(2.0, -20.0 * x + 10.0)) / 2.0
                    }
                }
            }
            Ease::EaseInCirc => 1.0 - f32::sqrt(1.0 - f32::powf(x, 2.0)),
            Ease::EaseOutCirc => f32::sqrt(1.0 - f32::powf(x - 1.0, 2.0)),
            Ease::EaseInOutCirc => {
                if x < 0.5 {
                    (1.0 - f32::sqrt(1.0 - f32::powf(2.0 * x, 2.0))) / 2.0
                } else {
                    (f32::sqrt(1.0 - f32::powf(-2.0 * x + 2.0, 2.0)) + 1.0) / 2.0
                }
            }
            Ease::EaseInBack => 2.70158 * f32::powf(x, 3.0) - 1.70158 * f32::powf(x, 2.0),
            Ease::EaseOutBack => {
                1.0 + 2.70158 * f32::powf(x - 1.0, 3.0) + 1.70158 * f32::powf(x - 1.0, 2.0)
            }
            Ease::EaseInOutBack => {
                if x < 0.5 {
                    (f32::powf(2.0 * x, 2.0)
                        * ((1.70158 * 1.525 + 1.0) * 2.0 * x - 1.70158 * 1.525))
                        / 2.0
                } else {
                    (f32::powf(2.0 * x - 2.0, 2.0)
                        * ((1.70158 * 1.525 + 1.0) * (x * 2.0 - 2.0) + 1.70158 * 1.525)
                        + 2.0)
                        / 2.0
                }
            }
            Ease::EaseInElastic => {
                if x == 0.0 {
                    0.0
                } else if x == 1.0 {
                    1.0
                } else {
                    -f32::powf(2.0, 10.0 * x - 10.0)
                        * f32::sin((x * 10.0 - 10.75) * (2.0 * PI) / 3.0)
                }
            }
            Ease::EaseOutElastic => {
                if x == 0.0 {
                    0.0
                } else if x == 1.0 {
                    1.0
                } else {
                    f32::powf(2.0, -10.0 * x) * f32::sin((x * 10.0 - 0.75) * (2.0 * PI) / 3.0) + 1.0
                }
            }
            Ease::EaseInOutElastic => {
                if x == 0.0 {
                    0.0
                } else if x == 1.0 {
                    1.0
                } else if x < 0.5 {
                    -(f32::powf(2.0, 20.0 * x - 10.0)
                        * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5))
                        / 2.0
                } else {
                    (f32::powf(2.0, -20.0 * x + 10.0)
                        * f32::sin((20.0 * x - 11.125) * (2.0 * PI) / 4.5))
                        / 2.0
                        + 1.0
                }
            }
            Ease::EaseInBounce => 1.0 - ease_out_bounce(1.0 - x),
            Ease::EaseOutBounce => {
                if x < 1.0 / 2.75 {
                    7.5625 * x * x
                } else if x < 2.0 / 2.75 {
                    7.5625 * (x - 1.5 / 2.75) * (x - 1.5 / 2.75) + 0.75
                } else if x < 2.5 / 2.75 {
                    7.5625 * (x - 2.25 / 2.75) * (x - 2.25 / 2.75) + 0.9375
                } else {
                    7.5625 * (x - 2.625 / 2.75) * (x - 2.625 / 2.75) + 0.984375
                }
            }
            Ease::EaseInOutBounce => {
                if x < 0.5 {
                    (1.0 - ease_out_bounce(1.0 - 2.0 * x)) / 2.0
                } else {
                    (1.0 + ease_out_bounce(2.0 * x - 1.0)) / 2.0
                }
            }
        }
    }
}
