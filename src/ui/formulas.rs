//! Vista formule: elenco a sinistra, piramide e validazione a destra.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::{App, Pane};
use crate::model::Balance;
use crate::ui::pyramid::truncate;
use crate::ui::{block, empty_hint, pyramid, total_bar};

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let chunks = Layout::horizontal([Constraint::Length(34), Constraint::Min(30)]).split(area);

    render_list(frame, chunks[0], app);

    if app.formula().is_none() {
        empty_hint(
            frame,
            chunks[1],
            &theme,
            "Premi 'n' per creare la tua prima formula.",
        );
        return;
    }

    let right = Layout::vertical([Constraint::Min(8), Constraint::Length(6)]).split(chunks[1]);
    render_pyramid(frame, right[0], app);
    render_validation(frame, right[1], app);
}

fn render_list(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let focused = app.pane == Pane::List;
    let title = format!(" Formule ({}) ", app.formulas.len());
    let list_block = block(&theme, &title, focused);
    let inner = list_block.inner(area);
    frame.render_widget(list_block, area);

    if app.formulas.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(" Nessuna formula.", theme.dimmed())),
                Line::from(Span::styled(" 'n' per iniziare.", theme.dimmed())),
            ]),
            inner,
        );
        return;
    }

    let items: Vec<ListItem> = app
        .formulas
        .iter()
        .map(|formula| {
            let total = formula.total_percent();
            let (marker, marker_color) = match formula.balance() {
                Balance::Over => ("!", theme.danger),
                Balance::Full => ("=", theme.ok),
                Balance::Room => ("·", theme.dim),
            };
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(
                        format!("{marker} "),
                        Style::default().fg(marker_color).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        truncate(&formula.name, 20),
                        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!(" v{}", formula.version), theme.dimmed()),
                ]),
                Line::from(vec![
                    Span::raw("  "),
                    Span::styled(
                        format!("{:>6.2}%", total),
                        Style::default().fg(if total > 100.0 {
                            theme.danger
                        } else {
                            theme.accent2
                        }),
                    ),
                    Span::styled(
                        format!("  {} note  {}", formula.notes.len(), formula.modified.format("%d/%m")),
                        theme.dimmed(),
                    ),
                ]),
            ])
        })
        .collect();

    let mut state = ListState::default().with_selected(Some(app.formula_idx));
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::default())
            .highlight_style(if focused {
                theme.selection()
            } else {
                Style::default().add_modifier(Modifier::BOLD)
            })
            .highlight_symbol(""),
        inner,
        &mut state,
    );
}

fn render_pyramid(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let Some(formula) = app.formula() else { return };

    let focused = app.pane == Pane::Notes;
    let selected = app.selected_note();
    let title = format!(" Piramide olfattiva - {} ", formula.title());
    let pyramid_block = block(&theme, &title, focused);
    let inner = pyramid_block.inner(area);
    frame.render_widget(pyramid_block, area);

    let lines = pyramid::lines(
        formula,
        &app.materials,
        &theme,
        inner,
        app.pyramid_progress(),
        app.pulse(),
        // La nota si evidenzia solo quando il riquadro note ha il focus.
        focused.then_some(selected).flatten(),
    );

    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_validation(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let Some(formula) = app.formula() else { return };

    let validation_block = block(&theme, " Validazione ", false);
    let inner = validation_block.inner(area);
    frame.render_widget(validation_block, area);

    let total = formula.total_percent();
    // Lascia spazio a etichetta, percentuale e verdetto: la riga non deve andare a capo.
    let bar_width = (inner.width as usize).saturating_sub(46).clamp(6, 30);

    let mut lines = Vec::new();
    let mut first = vec![Span::styled(" Totale  ", theme.dimmed())];
    first.extend(total_bar(total, bar_width, &theme, app.pulse()));
    match formula.balance() {
        Balance::Over => first.push(Span::styled(
            format!("  SBILANCIATA: {:+.2}%", -formula.headroom()),
            Style::default().fg(theme.danger).add_modifier(Modifier::BOLD),
        )),
        Balance::Full => first.push(Span::styled(
            "  completa",
            Style::default().fg(theme.ok),
        )),
        Balance::Room => first.push(Span::styled(
            format!("  liberi {:.2}%", formula.headroom()),
            theme.dimmed(),
        )),
    }
    lines.push(Line::from(first));

    lines.push(Line::from(vec![
        Span::styled(" Fasce   ", theme.dimmed()),
        Span::styled(
            format!("testa {:.1}%", formula.tier_percent(crate::model::Tier::Top)),
            Style::default().fg(theme.tiers[0]),
        ),
        Span::raw("  "),
        Span::styled(
            format!("cuore {:.1}%", formula.tier_percent(crate::model::Tier::Heart)),
            Style::default().fg(theme.tiers[1]),
        ),
        Span::raw("  "),
        Span::styled(
            format!("fondo {:.1}%", formula.tier_percent(crate::model::Tier::Base)),
            Style::default().fg(theme.tiers[2]),
        ),
    ]));

    let alerts = formula.ifra_alerts(&app.materials);
    if alerts.is_empty() {
        let unknown = formula.unknown_materials(&app.materials);
        if unknown.is_empty() {
            lines.push(Line::from(Span::styled(
                " IFRA    nessun limite superato",
                Style::default().fg(theme.ok),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                format!(" Libreria fuori catalogo: {}", unknown.join(", ")),
                Style::default().fg(theme.warn),
            )));
        }
    } else {
        let detail = alerts
            .iter()
            .map(|a| format!("{} {:.2}% > {:.2}%", a.material, a.percent, a.limit))
            .collect::<Vec<_>>()
            .join(" · ");
        lines.push(Line::from(Span::styled(
            format!(" IFRA    {detail}"),
            Style::default().fg(theme.danger).add_modifier(Modifier::BOLD),
        )));
    }

    if !formula.description.is_empty() {
        lines.push(Line::from(vec![
            Span::styled(" Note    ", theme.dimmed()),
            Span::styled(formula.description.clone(), Style::default().fg(theme.fg)),
        ]));
    }

    // trim: false per non perdere il rientro delle etichette.
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}
