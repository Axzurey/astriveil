use std::f32::consts::PI;
use super::color4::Color4;

pub trait AnimatableProperty {
    type Value: Lerp;
}

pub trait Lerp: Copy {
    fn lerp(self, other: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, other: Self, t: f32) -> Self {
        interpolate_f32(self, t, other)
    }
}

impl<const N: usize> Lerp for [f32; N] {
    fn lerp(self, other: Self, t: f32) -> Self {
        std::array::from_fn(|i| {
            interpolate_f32(self[i], t, other[i])
        })
    }
}

impl Lerp for Color4 {
    fn lerp(self, other: Self, t: f32) -> Self {
        Color4::lerp(self, other, t)
    }
}

macro_rules! define_animatable_properties {
    ($($name:ident : $value:ty),* $(,)?) => {
        $(
            pub struct $name;

            impl AnimatableProperty for $name {
                type Value = $value;
            }
        )*
    };
}

define_animatable_properties! {
    Rotation: f32,
    Color: Color4,
    BackgroundColor: Color4,
    BorderColor: Color4,
    TextSize: f32,
    BorderThickness: f32,
    Corners: [f32; 4],
    Position: [f32; 2],
    Size: [f32; 2],
}

pub fn interpolate_f32(start: f32, alpha: f32, end: f32) -> f32 {
    start * (1.0 - alpha) + end * alpha
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationRepeatBehavior {
    None,
    FromStart,
    Reverse
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationEasingFunction {
    Linear,
    Sine,
    Quad,
    Cubic,
    Quart,
    Quint,
    Expo,
    Circ,
    Back,
    Elastic,
    Bounce
}

impl AnimationEasingFunction {
    pub fn sample(
        self,
        t: f32,
        direction: &AnimationEasingDirection,
    ) -> f32 {
        let t = t.clamp(0.0, 1.0);

        match direction {
            AnimationEasingDirection::In => self.ease_in(t),
            AnimationEasingDirection::Out => self.ease_out(t),
            AnimationEasingDirection::InOut => self.ease_in_out(t),
        }
    }

    fn ease_in(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::Sine => 1.0 - (t * PI / 2.0).cos(),
            Self::Quad => t.powi(2),
            Self::Cubic => t.powi(3),
            Self::Quart => t.powi(4),
            Self::Quint => t.powi(5),
            Self::Expo => {
                if t == 0.0 { 0.0 } else { 2.0_f32.powf(10.0 * t - 10.0) }
            }
            Self::Circ => 1.0 - (1.0 - t * t).sqrt(),
            Self::Back => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                C3 * t.powi(3) - C1 * t.powi(2)
            }
            Self::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c4 = 2.0 * PI / 3.0;
                    -2.0_f32.powf(10.0 * t - 10.0)
                        * ((t * 10.0 - 10.75) * c4).sin()
                }
            }
            Self::Bounce => 1.0 - bounce_out(1.0 - t),
        }
    }

    fn ease_out(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::Sine => (t * PI / 2.0).sin(),
            Self::Quad => 1.0 - (1.0 - t).powi(2),
            Self::Cubic => 1.0 - (1.0 - t).powi(3),
            Self::Quart => 1.0 - (1.0 - t).powi(4),
            Self::Quint => 1.0 - (1.0 - t).powi(5),
            Self::Expo => {
                if t == 1.0 { 1.0 } else { 1.0 - 2.0_f32.powf(-10.0 * t) }
            }
            Self::Circ => (1.0 - (t - 1.0).powi(2)).sqrt(),
            Self::Back => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                1.0 + C3 * (t - 1.0).powi(3)
                    + C1 * (t - 1.0).powi(2)
            }
            Self::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c4 = 2.0 * PI / 3.0;
                    2.0_f32.powf(-10.0 * t)
                        * ((t * 10.0 - 0.75) * c4).sin()
                        + 1.0
                }
            }
            Self::Bounce => bounce_out(t),
        }
    }

    fn ease_in_out(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::Sine => -( (PI * t).cos() - 1.0 ) / 2.0,
            Self::Quad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Self::Cubic => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::Quart => {
                if t < 0.5 {
                    8.0 * t.powi(4)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
                }
            }
            Self::Quint => {
                if t < 0.5 {
                    16.0 * t.powi(5)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
                }
            }
            Self::Expo => {
                if t == 0.0 || t == 1.0 {
                    t
                } else if t < 0.5 {
                    2.0_f32.powf(20.0 * t - 10.0) / 2.0
                } else {
                    (2.0 - 2.0_f32.powf(-20.0 * t + 10.0)) / 2.0
                }
            }
            Self::Circ => {
                if t < 0.5 {
                    (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
                } else {
                    ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
                }
            }
            Self::Back => {
                const C1: f32 = 1.70158;
                const C2: f32 = C1 * 1.525;

                if t < 0.5 {
                    let x = 2.0 * t;
                    x * x * ((C2 + 1.0) * x - C2) / 2.0
                } else {
                    let x = 2.0 * t - 2.0;
                    (x * x * ((C2 + 1.0) * x + C2) + 2.0) / 2.0
                }
            }
            Self::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c5 = 2.0 * PI / 4.5;

                    if t < 0.5 {
                        -(2.0_f32.powf(20.0 * t - 10.0)
                            * ((20.0 * t - 11.125) * c5).sin()) / 2.0
                    } else {
                        (2.0_f32.powf(-20.0 * t + 10.0)
                            * ((20.0 * t - 11.125) * c5).sin()) / 2.0
                            + 1.0
                    }
                }
            }
            Self::Bounce => {
                if t < 0.5 {
                    (1.0 - bounce_out(1.0 - 2.0 * t)) / 2.0
                } else {
                    (1.0 + bounce_out(2.0 * t - 1.0)) / 2.0
                }
            }
        }
    }
}

fn bounce_out(t: f32) -> f32 {
    const N1: f32 = 7.5625;
    const D1: f32 = 2.75;

    if t < 1.0 / D1 {
        N1 * t * t
    } else if t < 2.0 / D1 {
        let t = t - 1.5 / D1;
        N1 * t * t + 0.75
    } else if t < 2.5 / D1 {
        let t = t - 2.25 / D1;
        N1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / D1;
        N1 * t * t + 0.984375
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AnimationEasingDirection {
    In,
    Out,
    InOut
}

#[derive(Clone, Copy, Debug)]
pub struct AnimationBuilder<P: AnimatableProperty> {
    property: P,

    from: Option<P::Value>,
    to: Option<P::Value>,

    duration: f32,
    repeat: AnimationRepeatBehavior,

    easing_function: AnimationEasingFunction,
    easing_direction: AnimationEasingDirection
}

impl<P: AnimatableProperty> AnimationBuilder<P> {
    pub fn new(property: P) -> Self {
        Self {
            property,
            from: None,
            to: None,
            duration: 1.,
            easing_direction: AnimationEasingDirection::In,
            repeat: AnimationRepeatBehavior::None,
            easing_function: AnimationEasingFunction::Linear
        }
    }

    pub fn from(mut self, value: P::Value) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: P::Value) -> Self {
        self.to = Some(value);
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Animation<P: AnimatableProperty> {
    property: P,

    from: P::Value,
    to: P::Value,

    elapsed: f32,
    duration: f32,

    repeat: AnimationRepeatBehavior,
    //going towards "to"
    direction: bool,
    finished: bool,

    easing_function: AnimationEasingFunction,
    easing_direction: AnimationEasingDirection

}

impl<P: AnimatableProperty> Animation<P> {
    fn update(&mut self, dt: f32) -> P::Value {
        let difference = self.duration - self.elapsed - dt;

        if difference < 0. {
            match self.repeat {
                AnimationRepeatBehavior::None => {
                    self.elapsed = self.duration;
                    self.finished = true;
                },
                AnimationRepeatBehavior::FromStart => {
                    self.elapsed = difference;
                },
                AnimationRepeatBehavior::Reverse => {
                    self.direction = !self.direction;
                    self.elapsed = difference;
                }
            }
        }

        let t = self.easing_function.sample(self.elapsed / self.duration, &self.easing_direction);

        if self.direction {
            self.from.lerp(self.to, t)
        }
        else {
            self.to.lerp(self.from, t)
        }
    }
}