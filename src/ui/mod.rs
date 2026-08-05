//! Composizione dello schermo: intestazione, viste, barra di stato, modali.

pub mod compare;
pub mod drydown;
pub mod formulas;
pub mod help;
pub mod materials;
pub mod pyramid;

use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Tabs, Wrap};
use ratatui::Frame;

use crate::app::{App, FieldKind, Level, Mode, View};
use crate::theme::Theme;

pub fn render(frame: &mut Frame, app: &App) {
    let theme = app.theme();
    let area = frame.area();

    // Sfondo uniforme: la palette deve coprire tutto il terminale.
    frame.render_widget(Block::default().style(theme.base()), area);

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(6),
        Constraint::Length(1),
    ])
    .split(area);

    render_header(frame, chunks[0], app, &theme);

    match app.view {
        View::Formulas => formulas::render(frame, chunks[1], app),
        View::Materials => materials::render(frame, chunks[1], app),
        View::DryDown => drydown::render(frame, chunks[1], app),
        View::Compare => compare::render(frame, chunks[1], app),
        View::Help => help::render(frame, chunks[1], app),
    }

    render_footer(frame, chunks[2], app, &theme);

    match &app.mode {
        Mode::Form(_) => render_form(frame, area, app, &theme),
        Mode::Confirm(_) => render_confirm(frame, area, app, &theme),
        Mode::Normal => {}
    }
}

fn render_header(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let titles: Vec<Line> = View::TABS
        .iter()
        .enumerate()
        .map(|(i, view)| {
            Line::from(vec![
                Span::styled(format!("{} ", i + 1), theme.dimmed()),
                Span::raw(view.label()),
            ])
        })
        .collect();

    let selected = View::TABS.iter().position(|v| *v == app.view).unwrap_or(0);
    let title = format!(" ⚗  PROFUME LAB · {} ", theme.name);

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border))
                .title(Span::styled(title, theme.title())),
        )
        .style(Style::default().fg(theme.dim))
        .highlight_style(
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
        )
        .select(selected)
        .divider(Span::styled(" · ", Style::default().fg(theme.border)));

    frame.render_widget(tabs, area);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let (message, style) = if app.status.is_stale() {
        (keys_hint(app), theme.dimmed())
    } else {
        let color = match app.status.level {
            Level::Info => theme.fg,
            Level::Ok => theme.ok,
            Level::Warn => theme.warn,
            Level::Error => theme.danger,
        };
        (app.status.text.clone(), Style::default().fg(color))
    };

    let chunks = Layout::horizontal([Constraint::Min(20), Constraint::Length(28)]).split(area);
    frame.render_widget(
        Paragraph::new(Span::styled(format!(" {message}"), style)),
        chunks[0],
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            "q esci · ? aiuto · t palette ",
            theme.dimmed(),
        ))
        .alignment(Alignment::Right),
        chunks[1],
    );
}

fn keys_hint(app: &App) -> String {
    match app.view {
        View::Formulas => {
            "↑↓ scorri · ←→ riquadro · n nuova · a nota · e modifica · x elimina · V versione".into()
        }
        View::Materials => "↑↓ scorri · n nuova · e modifica · x elimina · a usa nella formula".into(),
        View::DryDown => "↑↓ scorri · a rileva · x elimina · [ ] formula · r rigioca".into(),
        View::Compare => "←→ lato · ↑↓ scegli formula".into(),
        View::Help => "Tab cambia vista".into(),
    }
}

/// Riquadro standard, con bordo acceso quando il riquadro ha il focus.
pub fn block<'a>(theme: &Theme, title: &'a str, focused: bool) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style(focused))
        .title(Span::styled(
            title.to_string(),
            if focused {
                theme.title()
            } else {
                Style::default().fg(theme.dim)
            },
        ))
}

/// Messaggio centrato per le viste senza dati.
pub fn empty_hint(frame: &mut Frame, area: Rect, theme: &Theme, text: &str) {
    let inner_block = block(theme, " Laboratorio vuoto ", false);
    let inner = inner_block.inner(area);
    frame.render_widget(inner_block, area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(text, Style::default().fg(theme.fg))),
        ])
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true }),
        inner,
    );
}

/// Barra del totale percentuale, pulsante quando la formula sfora il 100%.
pub fn total_bar<'a>(
    total: f32,
    width: usize,
    theme: &Theme,
    pulse: f32,
) -> Vec<Span<'a>> {
    let width = width.max(4);
    let ratio = (total / 100.0).clamp(0.0, 1.0);
    let filled = (ratio * width as f32).round() as usize;
    let over = total > 100.0;

    let color = if over {
        theme.fade(theme.danger, 0.4 + 0.6 * pulse)
    } else if total >= 99.95 {
        theme.ok
    } else {
        theme.accent
    };

    vec![
        Span::styled("[", Style::default().fg(theme.border)),
        Span::styled("▐".repeat(filled), Style::default().fg(color)),
        Span::styled(
            "·".repeat(width.saturating_sub(filled)),
            Style::default().fg(theme.dim),
        ),
        Span::styled("]", Style::default().fg(theme.border)),
        Span::styled(
            format!(" {total:>6.2}%"),
            Style::default()
                .fg(if over { theme.danger } else { theme.fg })
                .add_modifier(Modifier::BOLD),
        ),
    ]
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let horizontal = Layout::horizontal([Constraint::Length(width.min(area.width))])
        .flex(Flex::Center)
        .split(area);
    Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .split(horizontal[0])[0]
}

fn render_form(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Mode::Form(form) = &app.mode else { return };

    let height = form.fields.len() as u16 * 2 + 5;
    let popup = centered(area, 64, height);
    frame.render_widget(Clear, popup);

    let form_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.bg))
        .title(Span::styled(format!(" {} ", form.title), theme.title()));
    let inner = form_block.inner(popup);
    frame.render_widget(form_block, popup);

    let mut lines: Vec<Line> = Vec::new();
    for (i, field) in form.fields.iter().enumerate() {
        let active = i == form.idx;
        let marker = if active { "▶ " } else { "  " };
        let label_style = if active {
            Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.dim)
        };

        let value_span = match &field.kind {
            FieldKind::Choice(_) => Span::styled(
                format!("‹ {} ›", field.value),
                Style::default().fg(theme.accent2).add_modifier(Modifier::BOLD),
            ),
            _ => Span::styled(
                if active {
                    format!("{}▏", field.value)
                } else {
                    field.value.clone()
                },
                Style::default().fg(theme.fg),
            ),
        };

        lines.push(Line::from(vec![
            Span::styled(marker, label_style),
            Span::styled(format!("{:<14}", field.label), label_style),
            value_span,
        ]));
        lines.push(Line::from(vec![
            Span::raw("                "),
            Span::styled(field.hint, theme.dimmed()),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Invio conferma · Tab campo successivo · Esc annulla",
        theme.dimmed(),
    )));

    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_confirm(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let Mode::Confirm(confirm) = &app.mode else {
        return;
    };

    let popup = centered(area, 62, 7);
    frame.render_widget(Clear, popup);

    let confirm_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(theme.danger))
        .style(Style::default().bg(theme.bg))
        .title(Span::styled(
            " Conferma ",
            Style::default().fg(theme.danger).add_modifier(Modifier::BOLD),
        ));
    let inner = confirm_block.inner(popup);
    frame.render_widget(confirm_block, popup);

    frame.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                confirm.prompt.clone(),
                Style::default().fg(theme.fg),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "y confermo · n annulla",
                Style::default().fg(theme.warn),
            )),
        ])
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true }),
        inner,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DryDownEntry, Formula, Note, Tier};
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// App popolata a mano: i test di render non devono toccare il disco.
    fn demo_app() -> App {
        // Cartella inesistente: il caricamento parte vuoto e non scrive nulla.
        crate::storage::set_test_dir(std::path::PathBuf::from("/profumelab-vista-inesistente"));
        let mut app = App::new();

        let mut formula = Formula::new("Notte d'Ambra".into(), "prova di ambra e vetiver".into());
        formula.notes = vec![
            Note { material: "Bergamotto".into(), percent: 12.0, tier: Tier::Top },
            Note { material: "Limone".into(), percent: 4.0, tier: Tier::Top },
            Note { material: "Iris".into(), percent: 6.0, tier: Tier::Heart },
            Note { material: "Gelsomino".into(), percent: 3.5, tier: Tier::Heart },
            Note { material: "Vetiver".into(), percent: 14.0, tier: Tier::Base },
            Note { material: "Ambroxan".into(), percent: 9.0, tier: Tier::Base },
        ];
        formula.drydown = vec![
            DryDownEntry { at: chrono::Local::now(), hours: 0.0, intensity: 10, text: "agrumi in apertura".into() },
            DryDownEntry { at: chrono::Local::now(), hours: 1.0, intensity: 8, text: "iris polveroso".into() },
            DryDownEntry { at: chrono::Local::now(), hours: 4.0, intensity: 6, text: "vetiver dominante".into() },
            DryDownEntry { at: chrono::Local::now(), hours: 8.0, intensity: 3, text: "scia ambrata".into() },
        ];

        let mut second = formula.next_version();
        second.notes[0].percent = 18.0;
        app.formulas = vec![formula, second];
        app.compare_right = 1;
        // Senza questo il render coglie le animazioni al frame zero, a schermo vuoto.
        app.finish_animations();
        app
    }

    fn screen(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        terminal.draw(|frame| render(frame, app)).expect("draw");
        terminal
            .backend()
            .buffer()
            .content()
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn every_view_renders_at_a_standard_terminal_size() {
        let mut app = demo_app();
        for view in View::TABS {
            app.view = view;
            let out = screen(&app, 100, 30);
            assert!(
                out.contains("PROFUME LAB"),
                "intestazione mancante in {:?}",
                view
            );
            assert!(
                out.contains(view.label()),
                "la scheda {:?} non e' etichettata",
                view
            );
        }
    }

    #[test]
    fn formulas_view_shows_pyramid_tiers_and_totals() {
        let mut app = demo_app();
        app.view = View::Formulas;
        let out = screen(&app, 100, 30);

        for label in ["TESTA", "CUORE", "FONDO"] {
            assert!(out.contains(label), "manca la fascia {label}:\n{out}");
        }
        assert!(out.contains("Notte d'Ambra"), "manca il nome della formula");
        assert!(out.contains("48.50%"), "manca il totale percentuale:\n{out}");
        assert!(out.contains("Bergamotto"), "manca la lista note");
    }

    #[test]
    fn drydown_view_draws_the_curve_and_the_log() {
        let mut app = demo_app();
        app.view = View::DryDown;
        let out = screen(&app, 100, 30);
        assert!(out.contains('█') || out.contains('▄'), "curva non disegnata");
        assert!(out.contains("vetiver dominante"), "manca il log delle rilevazioni");
        assert!(out.contains("8h"), "manca l'asse delle ore:\n{out}");
    }

    #[test]
    fn compare_view_shows_both_sides_with_deltas() {
        let mut app = demo_app();
        app.view = View::Compare;
        let out = screen(&app, 120, 30);
        assert!(out.contains("A ·") && out.contains("B ·"), "manca uno dei due lati");
        // Il lato con il focus mostra il delta rispetto all'altro (testa: 16% contro 22%).
        assert!(out.contains("-6.00%"), "manca il delta tra le due versioni:\n{out}");
    }

    #[test]
    fn modals_render_over_the_view() {
        let mut app = demo_app();
        app.on_key(KeyEvent::from(KeyCode::Char('n')));
        let out = screen(&app, 100, 30);
        assert!(out.contains("Nuova formula"), "form non mostrato:\n{out}");
        assert!(out.contains("Esc annulla"));

        app.on_key(KeyEvent::from(KeyCode::Esc));
        app.on_key(KeyEvent::from(KeyCode::Char('x')));
        let out = screen(&app, 100, 30);
        assert!(out.contains("Conferma"), "conferma non mostrata:\n{out}");
        assert!(out.contains("y confermo"));
    }

    /// Strumento di lavoro: stampa tutte le viste per controllare l'impaginazione.
    /// `cargo test dump_views -- --ignored --nocapture`
    #[test]
    #[ignore = "utile a mano, non un'asserzione"]
    fn dump_views() {
        let mut app = demo_app();
        for view in View::TABS {
            app.view = view;
            println!("\n=== {:?} ===\n{}", view, screen(&app, 100, 30));
        }
    }

    #[test]
    fn narrow_terminal_does_not_panic() {
        let mut app = demo_app();
        for view in View::TABS {
            app.view = view;
            for (w, h) in [(40u16, 12u16), (60, 16), (200, 50)] {
                let _ = screen(&app, w, h);
            }
        }
    }
}
