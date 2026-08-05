//! Confronto affiancato di due formule: struttura, fasce e percentuali.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::app::App;
use crate::model::{Formula, Tier};
use crate::theme::Theme;
use crate::ui::{block, empty_hint, pyramid, total_bar};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    if app.formulas.is_empty() {
        empty_hint(
            frame,
            area,
            &theme,
            "Servono almeno due formule per il confronto: creale dalla vista Formule.",
        );
        return;
    }

    let columns = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(area);
    let left = app.formulas.get(app.formula_idx);
    let right = app.formulas.get(app.compare_right);

    render_side(frame, columns[0], app, left, !app.compare_focus_right, "A");
    render_side(frame, columns[1], app, right, app.compare_focus_right, "B");
}

fn render_side(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    formula: Option<&Formula>,
    focused: bool,
    tag: &str,
) {
    let theme = app.theme();
    let title = match formula {
        Some(f) => format!(" {tag} · {} ", f.title()),
        None => format!(" {tag} · nessuna formula "),
    };
    let side_block = block(&theme, &title, focused);
    let inner = side_block.inner(area);
    frame.render_widget(side_block, area);

    let Some(formula) = formula else { return };

    let rows = Layout::vertical([Constraint::Min(6), Constraint::Length(6)]).split(inner);

    frame.render_widget(
        Paragraph::new(pyramid::lines(
            formula,
            &app.materials,
            &theme,
            rows[0],
            app.pyramid_progress(),
            app.pulse(),
            None,
        )),
        rows[0],
    );

    let other = if focused {
        // Il riquadro con il focus mostra il delta rispetto all'altro lato.
        if app.compare_focus_right {
            app.formulas.get(app.formula_idx)
        } else {
            app.formulas.get(app.compare_right)
        }
    } else {
        None
    };

    frame.render_widget(
        Paragraph::new(summary_lines(formula, other, &theme, app.pulse(), rows[1]))
            .wrap(Wrap { trim: true }),
        rows[1],
    );
}

fn summary_lines<'a>(
    formula: &Formula,
    other: Option<&Formula>,
    theme: &Theme,
    pulse: f32,
    area: Rect,
) -> Vec<Line<'a>> {
    let total = formula.total_percent();
    let bar_width = (area.width as usize).saturating_sub(22).clamp(6, 24);

    let mut first = vec![Span::styled("Totale ", theme.dimmed())];
    first.extend(total_bar(total, bar_width, theme, pulse));
    let mut lines = vec![Line::from(first)];

    for tier in Tier::ALL {
        let value = formula.tier_percent(tier);
        let mut spans = vec![
            Span::styled(
                format!("{:<6} ", tier.label()),
                Style::default().fg(theme.tier_color(tier)),
            ),
            Span::styled(
                format!("{value:>6.2}%"),
                Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {:<14}", tier.span()),
                theme.dimmed(),
            ),
        ];
        if let Some(other) = other {
            let delta = value - other.tier_percent(tier);
            let color = if delta.abs() < 0.005 {
                theme.dim
            } else if delta > 0.0 {
                theme.ok
            } else {
                theme.danger
            };
            spans.push(Span::styled(
                format!("{delta:+.2}%"),
                Style::default().fg(color),
            ));
        }
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(vec![
        Span::styled(
            format!("{} note", formula.notes.len()),
            theme.dimmed(),
        ),
        Span::styled(
            format!(" · {} rilevazioni", formula.drydown.len()),
            theme.dimmed(),
        ),
        Span::styled(
            format!(" · modificata {}", formula.modified.format("%d/%m/%Y")),
            theme.dimmed(),
        ),
    ]));

    lines
}
