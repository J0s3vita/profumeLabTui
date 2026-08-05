//! Piramide olfattiva ASCII, con animazione di costruzione dal basso verso l'alto.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::model::{Formula, Material, Tier};
use crate::theme::Theme;

/// Righe minime per disegnare la piramide: due per fascia.
const MIN_ROWS: u16 = 6;

/// Densita' del riempimento per fascia: la piramide si "addensa" scendendo.
fn fill_char(tier: Tier) -> char {
    match tier {
        Tier::Top => '░',
        Tier::Heart => '▒',
        Tier::Base => '▓',
    }
}

/// Come sono distribuite le righe tra le tre fasce, dall'apice verso il basso.
fn band_rows(rows: usize) -> [usize; 3] {
    let each = rows / 3;
    [each, each, rows - 2 * each]
}

/// Fascia a cui appartiene una riga e posizione della riga dentro la fascia.
fn row_band(row: usize, bands: [usize; 3]) -> (Tier, usize) {
    let top = bands[0];
    let heart = top + bands[1];
    if row < top {
        (Tier::Top, row)
    } else if row < heart {
        (Tier::Heart, row - top)
    } else {
        (Tier::Base, row - heart)
    }
}

/// Righe totali della piramide per l'area disponibile: la base poggia sul bordo.
fn rows_for(area: Rect) -> usize {
    (area.height.max(MIN_ROWS) as usize).min(24)
}

/// Meta' larghezza della piramide su una riga: cresce dall'apice alla base.
///
/// L'arrotondamento per eccesso evita che due righe in cima risultino larghe
/// uguali, cosa che sulle piramidi strette raddoppiava il glifo dell'apice.
fn half_width(row: usize, rows: usize, half: usize) -> usize {
    ((((row + 1) as f32 / rows as f32) * half as f32).ceil() as usize).clamp(1, half.max(1))
}

/// Spazio scrivibile dentro la piramide su una riga.
fn inner_width(row: usize, rows: usize, half: usize) -> usize {
    (half_width(row, rows, half) * 2).saturating_sub(2)
}

/// Dove scrivere l'etichetta di una fascia e come abbreviarla.
///
/// La riga centrale della fascia e' la piu' elegante, ma sulle fasce alte e'
/// troppo stretta: in quel caso si scende alla riga piu' larga e, se serve, si
/// accorcia l'etichetta.
fn band_label(
    tier: Tier,
    formula: &Formula,
    band_start: usize,
    band_height: usize,
    rows: usize,
    half: usize,
) -> Option<(usize, String)> {
    let full = format!("{} {:.1}%", tier.label(), formula.tier_percent(tier));
    let candidates = [full, tier.label().to_string()];

    let middle = band_height / 2;
    let widest = band_height.saturating_sub(1);
    for row_in_band in [middle, widest] {
        let width = inner_width(band_start + row_in_band, rows, half);
        if let Some(label) = candidates
            .iter()
            .find(|c| c.chars().count() <= width)
        {
            return Some((row_in_band, label.clone()));
        }
    }
    None
}

/// Righe della piramide con la lista note affiancata.
///
/// `progress` va da 0 (nulla disegnato) a 1 (piramide completa): le fasce
/// compaiono dal basso verso l'alto con un breve lampo luminoso.
/// `selected` e' l'indice della nota da evidenziare nella colonna a destra.
#[allow(clippy::too_many_arguments)]
pub fn lines<'a>(
    formula: &'a Formula,
    library: &'a [Material],
    theme: &Theme,
    area: Rect,
    progress: f32,
    pulse: f32,
    selected: Option<usize>,
) -> Vec<Line<'a>> {
    let rows = rows_for(area);
    let bands = band_rows(rows);

    // Meta' larghezza per la piramide, il resto alle note.
    let pyramid_width = ((area.width as usize * 45 / 100).clamp(14, 46) / 2) * 2;
    let notes_width = (area.width as usize).saturating_sub(pyramid_width + 3);

    let unbalanced = formula.total_percent() > 100.0;
    let alerts = formula.ifra_alerts(library);
    let max_percent = formula
        .notes
        .iter()
        .map(|n| n.percent)
        .fold(1.0_f32, f32::max);

    // Note pre-impaginate per fascia, cosi ogni riga sa cosa mostrare a destra.
    let note_rows: Vec<Vec<Line>> = Tier::ALL
        .iter()
        .enumerate()
        .map(|(i, tier)| {
            note_lines(
                formula,
                *tier,
                bands[i],
                notes_width,
                max_percent,
                theme,
                &alerts,
                unbalanced,
                pulse,
                selected,
            )
        })
        .collect();

    // Etichetta di ogni fascia: riga scelta e testo, eventualmente abbreviato.
    let half = pyramid_width / 2;
    let labels: Vec<Option<(usize, String)>> = Tier::ALL
        .iter()
        .enumerate()
        .map(|(i, tier)| {
            let band_start: usize = bands[..i].iter().sum();
            band_label(*tier, formula, band_start, bands[i], rows, half)
        })
        .collect();

    let mut out = Vec::with_capacity(rows);
    for row in 0..rows {
        let (tier, row_in_band) = row_band(row, bands);
        let tier_idx = Tier::ALL.iter().position(|t| *t == tier).unwrap_or(0);
        let reveal = reveal_state(row, rows, progress);

        let label = labels[tier_idx]
            .as_ref()
            .filter(|(label_row, _)| *label_row == row_in_band)
            .map(|(_, text)| text.as_str());

        let mut spans = pyramid_spans(row, rows, pyramid_width, tier, label, theme, reveal);

        if reveal.visible
            && let Some(note_line) = note_rows[tier_idx].get(row_in_band) {
                spans.push(Span::raw("  "));
                spans.extend(note_line.spans.iter().cloned());
            }
        out.push(Line::from(spans));
    }
    out
}

#[derive(Debug, Clone, Copy)]
struct Reveal {
    visible: bool,
    /// 1 appena comparsa, 0 a lampo esaurito.
    glow: f32,
}

/// Quando una riga compare: le righe in basso per prime.
fn reveal_state(row: usize, rows: usize, progress: f32) -> Reveal {
    let from_bottom = rows - 1 - row;
    let threshold = from_bottom as f32 / rows as f32;
    if progress < threshold {
        return Reveal {
            visible: false,
            glow: 0.0,
        };
    }
    // Il lampo si spegne nell'arco di due righe.
    let decay = 2.0 / rows as f32;
    let glow = (1.0 - (progress - threshold) / decay).clamp(0.0, 1.0);
    Reveal {
        visible: true,
        glow,
    }
}

#[allow(clippy::too_many_arguments)]
fn pyramid_spans<'a>(
    row: usize,
    rows: usize,
    width: usize,
    tier: Tier,
    label: Option<&str>,
    theme: &Theme,
    reveal: Reveal,
) -> Vec<Span<'a>> {
    let half = width / 2;
    let hw = half_width(row, rows, half);
    let pad = half.saturating_sub(hw);

    if !reveal.visible {
        return vec![Span::raw(" ".repeat(width))];
    }

    let base_color = theme.tier_color(tier);
    let color = if reveal.glow > 0.0 {
        theme.glow(base_color, reveal.glow * 0.8)
    } else {
        base_color
    };
    let edge_style = Style::default().fg(color).add_modifier(Modifier::BOLD);
    let fill_style = Style::default().fg(theme.fade(base_color, 0.55));

    let inner = inner_width(row, rows, half);
    let mut spans = vec![Span::raw(" ".repeat(pad))];

    if inner == 0 {
        spans.push(Span::styled("▲", edge_style));
        spans.push(Span::raw(" ".repeat(width.saturating_sub(pad + 1))));
        return spans;
    }

    spans.push(Span::styled("╱", edge_style));

    let fill = fill_char(tier).to_string();
    match label.filter(|l| l.chars().count() <= inner) {
        Some(label) => {
            let free = inner - label.chars().count();
            let left = free / 2;
            spans.push(Span::styled(fill.repeat(left), fill_style));
            spans.push(Span::styled(
                label.to_string(),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(fill.repeat(free - left), fill_style));
        }
        None => spans.push(Span::styled(fill.repeat(inner), fill_style)),
    }

    spans.push(Span::styled("╲", edge_style));
    let used = pad + inner + 2;
    spans.push(Span::raw(" ".repeat(width.saturating_sub(used))));
    spans
}

/// Righe della colonna note per una fascia, con barra percentuale.
#[allow(clippy::too_many_arguments)]
fn note_lines<'a>(
    formula: &'a Formula,
    tier: Tier,
    slots: usize,
    width: usize,
    max_percent: f32,
    theme: &Theme,
    alerts: &[crate::model::IfraAlert],
    unbalanced: bool,
    pulse: f32,
    selected: Option<usize>,
) -> Vec<Line<'a>> {
    if slots == 0 || width < 12 {
        return Vec::new();
    }

    let notes = formula.tier_notes(tier);
    let bar_width = (width / 3).clamp(4, 14);
    let name_width = width.saturating_sub(bar_width + 9).clamp(6, 24);
    let tier_color = theme.tier_color(tier);

    let mut lines: Vec<Line> = Vec::new();
    if notes.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("{}: nessuna nota", tier.label().to_lowercase()),
            theme.dimmed(),
        )));
        return lines;
    }

    // L'ultimo slot serve al contatore "+N" se le note non ci stanno tutte.
    let shown = if notes.len() > slots {
        slots.saturating_sub(1)
    } else {
        notes.len()
    };

    for (idx, note) in notes.iter().take(shown) {
        let over_ifra = alerts.iter().any(|a| a.material == note.material);
        let is_selected = selected == Some(*idx);
        let filled = ((note.percent / max_percent) * bar_width as f32).round() as usize;
        let filled = filled.clamp(if note.percent > 0.0 { 1 } else { 0 }, bar_width);

        // Le barre pulsano quando la formula e' sopra il 100%.
        let bar_color = if unbalanced {
            theme.fade(theme.danger, 0.45 + 0.55 * pulse)
        } else if over_ifra {
            theme.warn
        } else {
            tier_color
        };

        let percent_style = if over_ifra {
            Style::default().fg(theme.danger).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.fg)
        };

        // La nota selezionata si distingue solo sul nome, per non alterare l'allineamento.
        let name_style = if is_selected {
            Style::default()
                .fg(theme.bg)
                .bg(theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.fg)
        };

        lines.push(Line::from(vec![
            Span::styled(
                format!("{:<width$}", truncate(&note.material, name_width), width = name_width),
                name_style,
            ),
            Span::styled("▐".repeat(filled), Style::default().fg(bar_color)),
            Span::styled(
                "·".repeat(bar_width - filled),
                Style::default().fg(theme.dim),
            ),
            Span::styled(format!(" {:>6.2}%", note.percent), percent_style),
            Span::styled(if over_ifra { " !" } else { "" }, percent_style),
        ]));
    }

    if notes.len() > shown {
        lines.push(Line::from(Span::styled(
            format!("+{} altre note", notes.len() - shown),
            theme.dimmed(),
        )));
    }
    lines
}

pub fn truncate(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    if width <= 1 {
        return text.chars().take(width).collect();
    }
    let mut out: String = text.chars().take(width - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Note;

    #[test]
    fn bands_cover_every_row() {
        for rows in 6..30usize {
            let bands = band_rows(rows);
            assert_eq!(bands.iter().sum::<usize>(), rows);
            assert!(bands.iter().all(|b| *b >= 2));
        }
    }

    #[test]
    fn rows_reveal_from_the_bottom_up() {
        let rows = 9;
        // A meta' animazione la base c'e', l'apice no.
        let bottom = reveal_state(rows - 1, rows, 0.5);
        let apex = reveal_state(0, rows, 0.5);
        assert!(bottom.visible);
        assert!(!apex.visible);
        // A fine animazione tutto e' visibile e il lampo e' spento in basso.
        assert!(reveal_state(0, rows, 1.0).visible);
        assert_eq!(reveal_state(rows - 1, rows, 1.0).glow, 0.0);
    }

    #[test]
    fn row_band_maps_rows_to_tiers() {
        let bands = band_rows(9);
        assert_eq!(row_band(0, bands).0, Tier::Top);
        assert_eq!(row_band(4, bands).0, Tier::Heart);
        assert_eq!(row_band(8, bands).0, Tier::Base);
    }

    #[test]
    fn lines_fill_the_available_height() {
        let mut formula = Formula::new("Test".into(), String::new());
        formula.notes = vec![
            Note { material: "Bergamotto".into(), percent: 12.0, tier: Tier::Top },
            Note { material: "Vetiver".into(), percent: 20.0, tier: Tier::Base },
        ];
        let area = Rect::new(0, 0, 80, 20);
        let out = lines(&formula, &[], &crate::theme::ALCHEMIST, area, 1.0, 0.0, None);
        assert_eq!(out.len(), 20);
        assert!(out.iter().all(|l| !l.spans.is_empty()));

        // A meta' animazione le righe ci sono comunque tutte, ma quelle in alto sono vuote.
        let half = lines(&formula, &[], &crate::theme::ALCHEMIST, area, 0.5, 0.0, None);
        assert_eq!(half.len(), out.len());
        let blank = |line: &Line| line.spans.iter().all(|s| s.content.trim().is_empty());
        assert!(blank(&half[0]), "l'apice non e' ancora comparso");
        assert!(!blank(&half[half.len() - 1]), "la base e' gia' disegnata");
    }

    /// Colori usati nelle righe, per confrontare due render.
    fn colors(lines: &[Line]) -> Vec<Option<ratatui::style::Color>> {
        lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| s.style.fg))
            .collect()
    }

    #[test]
    fn bars_pulse_only_when_the_formula_is_over_100_percent() {
        let area = Rect::new(0, 0, 80, 20);
        let theme = crate::theme::ALCHEMIST;
        let render = |formula: &Formula, pulse: f32| {
            colors(&lines(formula, &[], &theme, area, 1.0, pulse, None))
        };

        let mut balanced = Formula::new("Ok".into(), String::new());
        balanced.notes = vec![Note { material: "Iris".into(), percent: 30.0, tier: Tier::Heart }];
        assert_eq!(
            render(&balanced, 0.0),
            render(&balanced, 1.0),
            "una formula in equilibrio non deve pulsare"
        );

        let mut over = balanced.clone();
        over.notes.push(Note { material: "Vetiver".into(), percent: 80.0, tier: Tier::Base });
        assert_ne!(
            render(&over, 0.0),
            render(&over, 1.0),
            "sopra il 100% le barre devono cambiare colore con il battito"
        );
    }

    #[test]
    fn truncate_keeps_width_budget() {
        assert_eq!(truncate("Bergamotto", 20), "Bergamotto");
        assert_eq!(truncate("Bergamotto", 5).chars().count(), 5);
    }
}
