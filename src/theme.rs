//! Palette tematiche: "Alchemist" da laboratorio piu' due varianti cyberpunk.

use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub fg: Color,
    pub dim: Color,
    /// Colore portante: bordi attivi, titoli, fascia selezionata.
    pub accent: Color,
    /// Secondario, per contrasto dentro la piramide e la curva.
    pub accent2: Color,
    pub ok: Color,
    pub warn: Color,
    pub danger: Color,
    pub border: Color,
    /// Fasce della piramide, dall'alto (testa) al basso (fondo).
    pub tiers: [Color; 3],
}

pub const ALCHEMIST: Theme = Theme {
    name: "Alchemist",
    bg: Color::Rgb(10, 8, 4),
    fg: Color::Rgb(240, 214, 160),
    dim: Color::Rgb(120, 98, 60),
    accent: Color::Rgb(255, 176, 46),
    accent2: Color::Rgb(198, 122, 24),
    ok: Color::Rgb(150, 190, 90),
    warn: Color::Rgb(240, 170, 40),
    danger: Color::Rgb(226, 88, 54),
    border: Color::Rgb(122, 88, 34),
    tiers: [
        Color::Rgb(255, 214, 130),
        Color::Rgb(240, 160, 60),
        Color::Rgb(176, 100, 30),
    ],
};

pub const NEON: Theme = Theme {
    name: "Neon",
    bg: Color::Rgb(8, 6, 16),
    fg: Color::Rgb(226, 222, 255),
    dim: Color::Rgb(104, 96, 150),
    accent: Color::Rgb(255, 74, 200),
    accent2: Color::Rgb(94, 226, 255),
    ok: Color::Rgb(96, 240, 176),
    warn: Color::Rgb(255, 200, 90),
    danger: Color::Rgb(255, 76, 110),
    border: Color::Rgb(96, 62, 150),
    tiers: [
        Color::Rgb(94, 226, 255),
        Color::Rgb(178, 130, 255),
        Color::Rgb(255, 74, 200),
    ],
};

pub const MATRIX: Theme = Theme {
    name: "Matrix",
    bg: Color::Rgb(2, 10, 4),
    fg: Color::Rgb(190, 255, 200),
    dim: Color::Rgb(64, 120, 76),
    accent: Color::Rgb(80, 250, 123),
    accent2: Color::Rgb(160, 255, 190),
    ok: Color::Rgb(80, 250, 123),
    warn: Color::Rgb(230, 230, 120),
    danger: Color::Rgb(255, 100, 100),
    border: Color::Rgb(48, 110, 62),
    tiers: [
        Color::Rgb(180, 255, 200),
        Color::Rgb(110, 240, 140),
        Color::Rgb(56, 170, 90),
    ],
};

pub const THEMES: [Theme; 3] = [ALCHEMIST, NEON, MATRIX];

impl Theme {
    pub fn base(&self) -> Style {
        Style::default().fg(self.fg).bg(self.bg)
    }

    pub fn dimmed(&self) -> Style {
        Style::default().fg(self.dim)
    }

    pub fn title(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn border_style(&self, focused: bool) -> Style {
        if focused {
            Style::default().fg(self.accent)
        } else {
            Style::default().fg(self.border)
        }
    }

    pub fn selection(&self) -> Style {
        Style::default()
            .fg(self.bg)
            .bg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tier_color(&self, tier: crate::model::Tier) -> Color {
        match tier {
            crate::model::Tier::Top => self.tiers[0],
            crate::model::Tier::Heart => self.tiers[1],
            crate::model::Tier::Base => self.tiers[2],
        }
    }

    /// Interpola verso il colore di sfondo: `t = 0` sfondo, `t = 1` colore pieno.
    /// Serve per il glow della piramide e per la curva del dry-down.
    pub fn fade(&self, color: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let (br, bg, bb) = rgb_parts(self.bg).unwrap_or((0, 0, 0));
        match rgb_parts(color) {
            Some((r, g, b)) => Color::Rgb(
                lerp(br, r, t),
                lerp(bg, g, t),
                lerp(bb, b, t),
            ),
            None => color,
        }
    }

    /// Schiarisce un colore verso il bianco, per il lampo di costruzione.
    pub fn glow(&self, color: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        match rgb_parts(color) {
            Some((r, g, b)) => Color::Rgb(lerp(r, 255, t), lerp(g, 255, t), lerp(b, 255, t)),
            None => color,
        }
    }
}

fn rgb_parts(color: Color) -> Option<(u8, u8, u8)> {
    match color {
        Color::Rgb(r, g, b) => Some((r, g, b)),
        _ => None,
    }
}

fn lerp(from: u8, to: u8, t: f32) -> u8 {
    (from as f32 + (to as f32 - from as f32) * t).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_endpoints_are_background_and_color() {
        let t = ALCHEMIST;
        let full = t.fade(t.accent, 1.0);
        assert_eq!(full, t.accent);
        assert_eq!(t.fade(t.accent, 0.0), t.bg);
    }

    #[test]
    fn glow_saturates_to_white() {
        assert_eq!(ALCHEMIST.glow(ALCHEMIST.accent, 1.0), Color::Rgb(255, 255, 255));
    }

    #[test]
    fn fade_clamps_out_of_range() {
        let t = NEON;
        assert_eq!(t.fade(t.accent, 5.0), t.accent);
        assert_eq!(t.fade(t.accent, -1.0), t.bg);
    }
}
