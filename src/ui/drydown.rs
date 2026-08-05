//! Vista dry-down: log con timestamp e grafico di evoluzione animato.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::theme::Theme;
use crate::ui::{block, empty_hint};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let Some(formula) = app.formula() else {
        empty_hint(
            frame,
            area,
            &theme,
            "Nessuna formula: creane una dalla vista Formule con 'n'.",
        );
        return;
    };

    let chunks = Layout::vertical([Constraint::Percentage(55), Constraint::Percentage(45)]).split(area);

    // ------------------------------------------------------------------ grafico
    let title = format!(
        " Evoluzione - {} ({} rilevazioni) ",
        formula.title(),
        formula.drydown.len()
    );
    let graph_block = block(&theme, &title, true);
    let inner = graph_block.inner(chunks[0]);
    frame.render_widget(graph_block, chunks[0]);

    let curve = formula.drydown_curve();
    if curve.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  Nessuna rilevazione. Premi 'a' per registrare come si apre la fragranza.",
                    theme.dimmed(),
                )),
                Line::from(Span::styled(
                    "  Intervalli tipici: 0 h, 1 h, 4 h, 8 h.",
                    theme.dimmed(),
                )),
            ]),
            inner,
        );
    } else {
        frame.render_widget(
            Paragraph::new(chart_lines(&curve, inner, &theme, app.drydown_progress())),
            inner,
        );
    }

    // ---------------------------------------------------------------------- log
    let log_block = block(&theme, " Note di test ", true);
    let log_inner = log_block.inner(chunks[1]);
    frame.render_widget(log_block, chunks[1]);

    if formula.drydown.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " 'a' aggiunge una rilevazione - '[' e ']' cambiano formula",
                theme.dimmed(),
            )),
            log_inner,
        );
        return;
    }

    let items: Vec<ListItem> = formula
        .drydown
        .iter()
        .map(|entry| {
            let intensity_color = theme.fade(theme.accent, 0.35 + 0.065 * entry.intensity as f32);
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:>6.1} h  ", entry.hours),
                    Style::default().fg(theme.accent2).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<10}", "▮".repeat(entry.intensity as usize)),
                    Style::default().fg(intensity_color),
                ),
                Span::styled(
                    format!(" {:>2}/10  ", entry.intensity),
                    Style::default().fg(theme.dim),
                ),
                Span::styled(
                    entry.at.format("%d/%m %H:%M").to_string(),
                    theme.dimmed(),
                ),
                Span::styled("  ", theme.dimmed()),
                Span::styled(entry.text.clone(), Style::default().fg(theme.fg)),
            ]))
        })
        .collect();

    let mut state = ListState::default().with_selected(Some(app.drydown_idx));
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::default())
            .highlight_style(theme.selection())
            .highlight_symbol("▶ "),
        log_inner,
        &mut state,
    );
}

/// Grafico ad area dell'intensita' nel tempo.
///
/// `progress` da 0 a 1 traccia la curva progressivamente da sinistra a destra.
pub fn chart_lines<'a>(
    curve: &[(f32, u8)],
    area: Rect,
    theme: &Theme,
    progress: f32,
) -> Vec<Line<'a>> {
    // Due righe vanno all'asse dei tempi e alle etichette delle ore.
    let height = area.height.saturating_sub(2).max(1) as usize;
    // Lo spazio a sinistra ospita la scala di intensita'.
    let label_width = 5usize;
    let width = (area.width as usize).saturating_sub(label_width).max(1);

    let max_hours = curve.last().map(|(h, _)| *h).unwrap_or(1.0).max(1.0);
    let drawn = ((progress * width as f32).round() as usize).min(width);

    let mut lines = Vec::with_capacity(height + 1);
    for row in 0..height {
        // Riga 0 in alto: intensita' massima.
        let row_top = 10.0 * (height - row) as f32 / height as f32;
        let row_bottom = 10.0 * (height - row - 1) as f32 / height as f32;

        let scale_label = if row == 0 {
            format!("{:>3} ", 10)
        } else if row == height - 1 {
            format!("{:>3} ", 0)
        } else if row == height / 2 {
            format!("{:>3} ", 5)
        } else {
            "    ".to_string()
        };
        let mut spans = vec![
            Span::styled(scale_label, theme.dimmed()),
            Span::styled("│", Style::default().fg(theme.border)),
        ];

        for col in 0..drawn {
            let hours = max_hours * col as f32 / (width.max(2) - 1) as f32;
            let value = interpolate(curve, hours);
            let leading = col + 1 == drawn && progress < 1.0;

            let (ch, style) = if value >= row_top {
                // Sotto il livello della curva: area piena.
                ('█', Style::default().fg(theme.fade(theme.accent2, 0.5)))
            } else if value > row_bottom {
                // La riga dove passa la curva: tratto luminoso.
                (
                    '▄',
                    Style::default()
                        .fg(if leading {
                            theme.glow(theme.accent, 0.6)
                        } else {
                            theme.accent
                        })
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                (' ', Style::default())
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        lines.push(Line::from(spans));
    }

    // Asse dei tempi con le ore delle rilevazioni.
    let mut axis = format!("{:>4}└", "");
    axis.push_str(&"─".repeat(drawn));
    lines.push(Line::from(Span::styled(
        axis,
        Style::default().fg(theme.border),
    )));

    let mut ticks: Vec<char> = vec![' '; label_width + drawn];
    for (hours, _) in curve {
        let label = format!("{hours:.0}h");
        let tick = label_width + ((hours / max_hours) * (width.max(2) - 1) as f32).round() as usize;
        // L'ultima ora cade sul bordo destro: rientra invece di sparire.
        let col = tick.min(ticks.len().saturating_sub(label.len()));
        // L'etichetta entra solo se lo spazio e' libero: due ore vicine non si sovrappongono.
        let fits = col + label.len() <= ticks.len()
            && ticks[col..col + label.len()].iter().all(|c| *c == ' ');
        if fits {
            for (offset, ch) in label.chars().enumerate() {
                ticks[col + offset] = ch;
            }
        }
    }
    lines.push(Line::from(Span::styled(
        ticks.into_iter().collect::<String>(),
        theme.dimmed(),
    )));
    lines
}

/// Intensita' interpolata linearmente tra le rilevazioni registrate.
fn interpolate(curve: &[(f32, u8)], hours: f32) -> f32 {
    if curve.is_empty() {
        return 0.0;
    }
    if hours <= curve[0].0 {
        return curve[0].1 as f32;
    }
    if let Some(last) = curve.last()
        && hours >= last.0 {
            return last.1 as f32;
        }
    for pair in curve.windows(2) {
        let (h0, v0) = pair[0];
        let (h1, v1) = pair[1];
        if hours >= h0 && hours <= h1 {
            let span = h1 - h0;
            if span <= f32::EPSILON {
                return v1 as f32;
            }
            let t = (hours - h0) / span;
            return v0 as f32 + (v1 as f32 - v0 as f32) * t;
        }
    }
    curve.last().map(|(_, v)| *v as f32).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolate_between_and_beyond_samples() {
        let curve = vec![(0.0, 10), (4.0, 6)];
        assert_eq!(interpolate(&curve, 0.0), 10.0);
        assert_eq!(interpolate(&curve, 2.0), 8.0);
        assert_eq!(interpolate(&curve, 4.0), 6.0);
        // Oltre l'ultima rilevazione la curva resta piatta.
        assert_eq!(interpolate(&curve, 12.0), 6.0);
        assert_eq!(interpolate(&[], 3.0), 0.0);
    }

    #[test]
    fn chart_grows_left_to_right_with_progress() {
        let curve = vec![(0.0, 10), (8.0, 4)];
        let area = Rect::new(0, 0, 40, 8);
        let theme = crate::theme::ALCHEMIST;

        let painted = |progress: f32| -> usize {
            chart_lines(&curve, area, &theme, progress)
                .iter()
                .map(|l| {
                    l.spans
                        .iter()
                        .filter(|s| matches!(s.content.chars().next(), Some('█') | Some('▄')))
                        .count()
                })
                .sum()
        };

        let half = painted(0.5);
        let full = painted(1.0);
        assert!(half > 0, "a meta' animazione qualcosa e' disegnato");
        assert!(full > half, "la curva completa copre piu' colonne di quella a meta'");
        assert_eq!(painted(0.0), 0);
    }

    #[test]
    fn chart_height_matches_area() {
        let curve = vec![(0.0, 8)];
        let area = Rect::new(0, 0, 30, 10);
        let lines = chart_lines(&curve, area, &crate::theme::ALCHEMIST, 1.0);
        // righe grafico + asse + etichette ore
        assert_eq!(lines.len(), 8 + 2);
    }
}
