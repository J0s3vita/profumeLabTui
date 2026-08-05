//! Schermata di aiuto: tasti e organizzazione dei file.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::Frame;

use crate::app::App;
use crate::storage;
use crate::theme::Theme;
use crate::ui::block;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let columns = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(area);

    let keys_block = block(&theme, " Tasti ", true);
    let keys_inner = keys_block.inner(columns[0]);
    frame.render_widget(keys_block, columns[0]);
    frame.render_widget(Paragraph::new(keys_lines(&theme)), keys_inner);

    let info_block = block(&theme, " Laboratorio ", false);
    let info_inner = info_block.inner(columns[1]);
    frame.render_widget(info_block, columns[1]);
    frame.render_widget(
        Paragraph::new(info_lines(app, &theme)).wrap(Wrap { trim: false }),
        info_inner,
    );
}

fn section<'a>(title: &'a str, theme: &Theme) -> Line<'a> {
    Line::from(Span::styled(
        format!(" {title}"),
        Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
    ))
}

fn key<'a>(keys: &'a str, description: &'a str, theme: &Theme) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("  {keys:<12}"), Style::default().fg(theme.accent2)),
        Span::styled(description, Style::default().fg(theme.fg)),
    ])
}

fn keys_lines<'a>(theme: &Theme) -> Vec<Line<'a>> {
    vec![
        section("Globali", theme),
        key("1-5 / Tab", "cambia vista", theme),
        key("t", "cambia palette", theme),
        key("r", "rigioca le animazioni", theme),
        key("?", "questa schermata", theme),
        key("q / Esc", "esci", theme),
        Line::from(""),
        section("Formule", theme),
        key("← →", "riquadro formule / note", theme),
        key("↑ ↓ / j k", "scorri", theme),
        key("n", "nuova formula", theme),
        key("a", "aggiungi nota", theme),
        key("e", "modifica formula o nota", theme),
        key("x", "elimina formula o nota", theme),
        key("V", "nuova versione (v2, v3...)", theme),
        Line::from(""),
        section("Materie prime", theme),
        key("n / e / x", "nuova, modifica, elimina", theme),
        key("a / Invio", "usa nella formula corrente", theme),
        Line::from(""),
        section("Dry-down", theme),
        key("a", "registra rilevazione", theme),
        key("[ ]", "formula precedente / successiva", theme),
        Line::from(""),
        section("Confronto", theme),
        key("← →", "lato A / lato B", theme),
        key("↑ ↓", "scegli la formula del lato attivo", theme),
    ]
}

fn info_lines<'a>(app: &App, theme: &Theme) -> Vec<Line<'a>> {
    let mut lines = vec![
        section("Come lavora", theme),
        Line::from(Span::styled(
            "  Ogni modifica viene salvata subito su TOML: non serve un comando di salvataggio.",
            Style::default().fg(theme.fg),
        )),
        Line::from(""),
        section("File", theme),
        Line::from(vec![
            Span::styled("  cartella   ", theme.dimmed()),
            Span::styled(
                storage::data_dir().display().to_string(),
                Style::default().fg(theme.accent2),
            ),
        ]),
        Line::from(vec![
            Span::styled("  formule    ", theme.dimmed()),
            Span::styled("formulas/<nome>-v<n>.toml", Style::default().fg(theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("  libreria   ", theme.dimmed()),
            Span::styled("materials.toml", Style::default().fg(theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("  override   ", theme.dimmed()),
            Span::styled("PROFUMELAB_DIR", Style::default().fg(theme.fg)),
        ]),
        Line::from(""),
        section("Validazione", theme),
        Line::from(Span::styled(
            "  Il totale oltre il 100% marca la formula come sbilanciata e fa pulsare le barre.",
            Style::default().fg(theme.fg),
        )),
        Line::from(Span::styled(
            "  Una nota che supera il limite IFRA della sua materia prima viene marcata con '!'.",
            Style::default().fg(theme.fg),
        )),
        Line::from(""),
        section("Stato", theme),
        Line::from(vec![
            Span::styled("  formule    ", theme.dimmed()),
            Span::styled(
                format!("{}", app.formulas.len()),
                Style::default().fg(theme.fg),
            ),
            Span::styled("   materie prime  ", theme.dimmed()),
            Span::styled(
                format!("{}", app.materials.len()),
                Style::default().fg(theme.fg),
            ),
        ]),
    ];

    let unbalanced = app
        .formulas
        .iter()
        .filter(|f| f.total_percent() > 100.0)
        .count();
    if unbalanced > 0 {
        lines.push(Line::from(Span::styled(
            format!("  {unbalanced} formule sopra il 100%"),
            Style::default().fg(theme.warn),
        )));
    }

    lines
}
