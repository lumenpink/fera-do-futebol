//! Terreno em polilinhas de segmentos (`SPEC-002`).

use crate::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Surface {
    #[default]
    Ground,
    OneWay,
    NetBounce,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub a: Vec2,
    pub b: Vec2,
    pub surface: Surface,
}

impl Segment {
    #[must_use]
    pub fn tangent(self) -> Vec2 {
        (self.b - self.a).normalized()
    }

    #[must_use]
    pub fn normal(self) -> Vec2 {
        self.tangent().normal_up()
    }

    /// Ponto mais próximo do segmento e distância até `p`.
    #[must_use]
    pub fn closest_point(self, p: Vec2) -> Vec2 {
        let ab = self.b - self.a;
        let len_sq = ab.dot(ab);
        if len_sq <= f32::EPSILON {
            return self.a;
        }
        let t = ((p - self.a).dot(ab) / len_sq).clamp(0.0, 1.0);
        self.a + ab * t
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    pub pos: Vec2,
    pub knocked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Defender {
    pub pos: Vec2,
    pub origin_x: f32,
    pub patrol_width: f32,
    pub dir: f32,
    pub alive: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub segments: Vec<Segment>,
    pub spawn: Vec2,
    pub ball_spawner: Option<Vec2>,
    pub checkpoint: Option<Vec2>,
    pub cones: Vec<Vec2>,
    pub defender: Option<(Vec2, f32)>,
    pub kick_switch: Option<Vec2>,
    pub gate: Option<Segment>,
}

impl Level {
    /// Pista greybox do spike M1: plano, descida, half-pipe, parede para
    /// wall-jump, teto baixo para carrinho e subida final.
    #[must_use]
    pub fn greybox() -> Self {
        let g = |ax: f32, ay: f32, bx: f32, by: f32| Segment {
            a: Vec2::new(ax, ay),
            b: Vec2::new(bx, by),
            surface: Surface::Ground,
        };
        Self {
            spawn: Vec2::new(120.0, 560.0),
            ball_spawner: Some(Vec2::new(2850.0, 460.0)),
            checkpoint: Some(Vec2::new(2850.0, 460.0)),
            cones: vec![Vec2::new(500.0, 560.0), Vec2::new(2920.0, 460.0)],
            defender: Some((Vec2::new(3550.0, 760.0), 160.0)),
            kick_switch: Some(Vec2::new(5820.0, 618.0)),
            gate: Some(g(6000.0, 640.0, 6000.0, 440.0)),
            segments: vec![
                // Plano inicial e descida longa.
                g(-200.0, 560.0, 700.0, 560.0),
                g(700.0, 560.0, 1400.0, 900.0),
                // Fundo e half-pipe (subida curva em segmentos).
                g(1400.0, 900.0, 1900.0, 900.0),
                g(1900.0, 900.0, 2300.0, 800.0),
                g(2300.0, 800.0, 2550.0, 620.0),
                g(2550.0, 620.0, 2700.0, 460.0),
                // Platô e queda para a área de parede.
                g(2700.0, 460.0, 3000.0, 460.0),
                g(3000.0, 460.0, 3300.0, 760.0),
                g(3300.0, 760.0, 3900.0, 760.0),
                // Parede alta (wall-jump) com platô no topo.
                g(3900.0, 760.0, 3900.0, 380.0),
                g(3900.0, 380.0, 4400.0, 380.0),
                // Descida, teto baixo (carrinho) e plano final.
                g(4400.0, 380.0, 4800.0, 640.0),
                g(4800.0, 640.0, 6200.0, 640.0),
                g(5100.0, 600.0, 5700.0, 600.0),
                // Parede final.
                g(6200.0, 640.0, 6200.0, 200.0),
            ],
        }
    }
}
