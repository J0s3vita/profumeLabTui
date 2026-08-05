//! Vista libreria materie prime, condivisa tra tutte le formule.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, TableState, Wrap};
use ratatui::Frame;

use crate::app::App;
use crate::ui::block;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let chunks = Layout::vertical([Constraint::Min(6), Constraint::Length(7)]).split(area);

    let title = format!(" Materie prime ({}) ", app.materials.len());
    let table_block = block(&theme, &title, true);
    let inner = table_block.inner(chunks[0]);
    frame.render_widget(table_block, chunks[0]);

    if app.materials.is_empty() {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    " Libreria vuota: 'n' per aggiungere un ingrediente.",
                    theme.dimmed(),
                )),
            ]),
            inner,
        );
    } else {
        let rows: Vec<Row> = app
            .materials
            .iter()
            .map(|material| {
                let usage = app
                    .formulas
                    .iter()
                    .filter(|f| f.notes.iter().any(|n| n.material == material.name))
                    .count();
                let ifra_style = if material.ifra_limit.is_some() {
                    Style::default().fg(theme.warn)
                } else {
                    theme.dimmed()
                };
                Row::new(vec![
                    Cell::from(Span::styled(
                        material.name.clone(),
                        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                    )),
                    Cell::from(Span::styled(
                        material.family.clone(),
                        Style::default().fg(theme.accent2),
                    )),
                    Cell::from(Span::styled(material.ifra_label(), ifra_style)),
                    Cell::from(Span::styled(
                        if usage > 0 {
                            format!("{usage}")
                        } else {
                            "-".to_string()
                        },
                        theme.dimmed(),
                    )),
                    Cell::from(Span::styled(
                        material.notes.clone(),
                        Style::default().fg(theme.dim),
                    )),
                ])
            })
            .collect();

        let table = Table::new(
            rows,
            [
                Constraint::Length(22),
                Constraint::Length(14),
                Constraint::Length(12),
                Constraint::Length(6),
                Constraint::Min(10),
            ],
        )
        .header(
            Row::new(vec!["INGREDIENTE", "FAMIGLIA", "IFRA", "USI", "NOTE"])
                .style(Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)),
        )
        .block(Block::default())
        .row_highlight_style(theme.selection())
        .highlight_symbol("");

        let mut state = TableState::default().with_selected(Some(app.material_idx));
        frame.render_stateful_widget(table, inner, &mut state);
    }

    render_detail(frame, chunks[1], app);
}

fn render_detail(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let detail_block = block(&theme, " Dettaglio ", false);
    let inner = detail_block.inner(area);
    frame.render_widget(detail_block, area);

    let Some(material) = app.material() else { return };

    // Dove viene usata questa materia prima, con la percentuale in ogni formula.
    let usages: Vec<String> = app
        .formulas
        .iter()
        .filter_map(|formula| {
            let percent: f32 = formula
                .notes
                .iter()
                .filter(|n| n.material == material.name)
                .map(|n| n.percent)
                .sum();
            (percent > 0.0).then(|| format!("{} {percent:.2}%", formula.title()))
        })
        .collect();

    let mut lines = vec![
        Line::from(vec![
            Span::styled(" Nome     ", theme.dimmed()),
            Span::styled(
                material.name.clone(),
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("   Famiglia  ", theme.dimmed()),
            Span::styled(
                if material.family.is_empty() {
                    "n.d.".to_string()
                } else {
                    material.family.clone()
                },
                Style::default().fg(theme.fg),
            ),
        ]),
        Line::from(vec![
            Span::styled(" IFRA     ", theme.dimmed()),
            Span::styled(
                material.ifra_label(),
                Style::default().fg(if material.ifra_limit.is_some() {
                    theme.warn
                } else {
                    theme.dim
                }),
            ),
            Span::styled(
                match material.ifra_limit {
                    Some(_) => "  oltre questa soglia la nota viene segnalata",
                    None => "  nessun limite catalogato",
                },
                theme.dimmed(),
            ),
        ]),
    ];

    if !material.notes.is_empty() {
        lines.push(Line::from(vec![
            Span::styled(" Appunti  ", theme.dimmed()),
            Span::styled(material.notes.clone(), Style::default().fg(theme.fg)),
        ]));
    }

    lines.push(Line::from(vec![
        Span::styled(" Usata in ", theme.dimmed()),
        Span::styled(
            if usages.is_empty() {
                "nessuna formula".to_string()
            } else {
                usages.join(" · ")
            },
            Style::default().fg(theme.accent2),
        ),
    ]));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}
