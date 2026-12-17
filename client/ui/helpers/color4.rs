use strum::FromRepr;

use super::animate::interpolate_f32;

#[derive(Clone, Copy, Debug, PartialEq, FromRepr)]
pub enum Color4 {
    //rgba, (0-1)
    // colors, positions, actual stop count
    Static([[f32; 4]; 16], [f32; 16], u32), //only uses the first stop
    //top left, top right, bottom right, bottom left. only uses the first 4 stops
    Box([[f32; 4]; 16], [f32; 16], u32),
    //left to right
    Linear([[f32; 4]; 16], [f32; 16], u32),
    Radial([[f32; 4]; 16], [f32; 16], u32),
}

impl Into<u32> for Color4 {
    fn into(self) -> u32 {
        match self {
            Self::Static(_, _, _) => 0,
            Self::Box(_, _, _) => 1,
            Self::Linear(_, _, _) => 2,
            Self::Radial(_, _, _) => 3,
        }
    }
}

impl Color4 {
    pub fn linear_gradient(mut stops: Vec<([f32; 4], f32)>) -> Self {
        assert!(!stops.is_empty(), "gradient needs at least one stop");
        assert!(stops.len() <= 16, "linear gradients support at most 16 stops");

        stops.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

        let count = stops.len() as u32;
        let mut colors = [[0.0; 4]; 16];
        let mut positions = [0.0; 16];
        for (i, (color, pos)) in stops.into_iter().enumerate() {
            colors[i] = color;
            positions[i] = pos;
        }

        Self::Linear(colors, positions, count)
    }
    pub fn radial_gradient(mut stops: Vec<([f32; 4], f32)>) -> Self {
        assert!(!stops.is_empty(), "gradient needs at least one stop");
        assert!(stops.len() <= 16, "radial gradients support at most 16 stops");

        stops.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

        let count = stops.len() as u32;
        let mut colors = [[0.0; 4]; 16];
        let mut positions = [0.0; 16];
        for (i, (color, pos)) in stops.into_iter().enumerate() {
            colors[i] = color;
            positions[i] = pos;
        }

        Self::Radial(colors, positions, count)
    }
    pub fn box_gradient(stops: [[f32; 4]; 4]) -> Self {
        let mut colors = [[0.0; 4]; 16];
        let positions = [0.0; 16];
        
        for i in 0..4 {
            colors[i] = stops[i];
        }

        Self::Box(colors, positions, 4)
    }
    pub fn static_color(color: [f32; 4]) -> Self {
        let mut colors = [[0.0; 4]; 16];
        let positions = [0.0; 16];
        colors[0] = color;
        Self::Static(colors, positions, 1)
    }

    pub fn lerp(self, other: Self, alpha: f32) -> Self {
        match (self, other) {
            (Self::Static(a, _, _), Self::Static(b, _, _)) => {
                Self::static_color(lerp_color(a[0], b[0], alpha))
            }

            (Self::Box(a, _, _), Self::Box(b, _, _)) => {
                let mut colors = [[0.0; 4]; 16];

                for i in 0..4 {
                    colors[i] = lerp_color(a[i], b[i], alpha);
                }

                Self::Box(colors, [0.0; 16], 4)
            }

            (Self::Linear(a_colors, a_positions, a_count),
             Self::Linear(b_colors, b_positions, b_count)) => {
                if a_count != b_count || a_count == 0 || a_count > 16 {
                    panic!("Can not interpolate between 2 different stop counts, and can not create a stop count > 16");
                }

                let count = a_count as usize;
                let mut colors = [[0.0; 4]; 16];
                let mut positions = [0.0; 16];

                for i in 0..count {
                    colors[i] = lerp_color(a_colors[i], b_colors[i], alpha);
                    positions[i] = interpolate_f32(
                        a_positions[i],
                        alpha,
                        b_positions[i],
                    );
                }

                Self::Linear(colors, positions, a_count)
            }

            (Self::Radial(a_colors, a_positions, a_count),
             Self::Radial(b_colors, b_positions, b_count)) => {
                if a_count != b_count || a_count == 0 || a_count > 16 {
                    panic!("Can not interpolate between 2 different stop counts, and can not create a stop count > 16");
                }

                let count = a_count as usize;
                let mut colors = [[0.0; 4]; 16];
                let mut positions = [0.0; 16];

                for i in 0..count {
                    colors[i] = lerp_color(a_colors[i], b_colors[i], alpha);
                    positions[i] = interpolate_f32(
                        a_positions[i],
                        alpha,
                        b_positions[i],
                    );
                }

                Self::Radial(colors, positions, a_count)
            }

            _ => panic!("{}", format!("Can not interpolate between objects {:?} and {:?}", self, other)),
        }
    }
}

fn lerp_color(start: [f32; 4], end: [f32; 4], alpha: f32) -> [f32; 4] {
    std::array::from_fn(|i| {
        interpolate_f32(start[i], alpha, end[i])
    })
}

impl Default for Color4 {
    fn default() -> Self {
        Self::static_color([0., 0., 0., 1.])
    }
}