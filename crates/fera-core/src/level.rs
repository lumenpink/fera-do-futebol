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
    pub trophies: Vec<Vec2>,
    pub goal: Option<Vec2>,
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
            trophies: Vec::new(),
            goal: None,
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
    /// Parseia o formato de texto das fases (`SPEC-002`).
    ///
    /// # Errors
    /// Linha desconhecida, número inválido, spawn ou segmentos ausentes.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut level = Self {
            segments: Vec::new(),
            spawn: Vec2::ZERO,
            ball_spawner: None,
            checkpoint: None,
            cones: Vec::new(),
            defender: None,
            kick_switch: None,
            gate: None,
            trophies: Vec::new(),
            goal: None,
        };
        let mut has_spawn = false;
        for (index, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            let num = |i: usize| -> Result<f32, String> {
                parts
                    .get(i)
                    .and_then(|s| s.parse::<f32>().ok())
                    .ok_or_else(|| format!("linha {}: numero invalido", index + 1))
            };
            let point = |i: usize| -> Result<Vec2, String> { Ok(Vec2::new(num(i)?, num(i + 1)?)) };
            match parts[0] {
                "spawn" => {
                    level.spawn = point(1)?;
                    has_spawn = true;
                }
                "segment" => {
                    let surface = match parts.get(5).copied() {
                        Some("ground") | None => Surface::Ground,
                        Some("oneway") => Surface::OneWay,
                        Some("net") => Surface::NetBounce,
                        Some(other) => {
                            return Err(format!(
                                "linha {}: superficie desconhecida {other}",
                                index + 1
                            ))
                        }
                    };
                    level.segments.push(Segment {
                        a: point(1)?,
                        b: point(3)?,
                        surface,
                    });
                }
                "checkpoint" => level.checkpoint = Some(point(1)?),
                "spawner" => level.ball_spawner = Some(point(1)?),
                "cone" => level.cones.push(point(1)?),
                "defender" => level.defender = Some((point(1)?, num(3)?)),
                "switch" => level.kick_switch = Some(point(1)?),
                "gate" => {
                    level.gate = Some(Segment {
                        a: point(1)?,
                        b: point(3)?,
                        surface: Surface::Ground,
                    });
                }
                "trophy" => level.trophies.push(point(1)?),
                "goal" => level.goal = Some(point(1)?),
                other => {
                    return Err(format!(
                        "linha {}: entidade desconhecida {other}",
                        index + 1
                    ))
                }
            }
        }
        if !has_spawn {
            return Err("fase sem spawn".to_string());
        }
        if level.segments.is_empty() {
            return Err("fase sem segmentos".to_string());
        }
        Ok(level)
    }

    /// Exporta a fase no formato de texto (editor, `SPEC-002`).
    #[must_use]
    pub fn to_text(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        let _ = writeln!(out, "spawn {} {}", self.spawn.x, self.spawn.y);
        for seg in &self.segments {
            let surface = match seg.surface {
                Surface::Ground => "ground",
                Surface::OneWay => "oneway",
                Surface::NetBounce => "net",
            };
            let _ = writeln!(
                out,
                "segment {} {} {} {} {surface}",
                seg.a.x, seg.a.y, seg.b.x, seg.b.y
            );
        }
        if let Some(p) = self.checkpoint {
            let _ = writeln!(out, "checkpoint {} {}", p.x, p.y);
        }
        if let Some(p) = self.ball_spawner {
            let _ = writeln!(out, "spawner {} {}", p.x, p.y);
        }
        for p in &self.cones {
            let _ = writeln!(out, "cone {} {}", p.x, p.y);
        }
        if let Some((p, patrol)) = self.defender {
            let _ = writeln!(out, "defender {} {} {patrol}", p.x, p.y);
        }
        if let Some(p) = self.kick_switch {
            let _ = writeln!(out, "switch {} {}", p.x, p.y);
        }
        if let Some(gate) = self.gate {
            let _ = writeln!(
                out,
                "gate {} {} {} {}",
                gate.a.x, gate.a.y, gate.b.x, gate.b.y
            );
        }
        for p in &self.trophies {
            let _ = writeln!(out, "trophy {} {}", p.x, p.y);
        }
        if let Some(p) = self.goal {
            let _ = writeln!(out, "goal {} {}", p.x, p.y);
        }
        out
    }
}
