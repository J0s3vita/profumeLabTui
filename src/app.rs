//! Stato dell'applicazione, form modali e gestione tasti.

use std::time::Instant;

use chrono::Local;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::model::{DryDownEntry, Formula, Material, Note, Tier};
use crate::storage;
use crate::theme::{Theme, THEMES};

/// Durata dell'animazione di costruzione della piramide.
pub const PYRAMID_ANIM_MS: f32 = 700.0;
/// Durata del tracciamento progressivo della curva di dry-down.
pub const DRYDOWN_ANIM_MS: f32 = 900.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Formulas,
    Materials,
    DryDown,
    Compare,
    Help,
}

impl View {
    pub const TABS: [View; 5] = [
        View::Formulas,
        View::Materials,
        View::DryDown,
        View::Compare,
        View::Help,
    ];

    pub fn label(self) -> &'static str {
        match self {
            View::Formulas => "Formule",
            View::Materials => "Materie prime",
            View::DryDown => "Dry-down",
            View::Compare => "Confronto",
            View::Help => "Aiuto",
        }
    }

    fn index(self) -> usize {
        View::TABS.iter().position(|v| *v == self).unwrap_or(0)
    }
}

/// Riquadro attivo nella vista formule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    List,
    Notes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Ok,
    Warn,
    Error,
}

pub struct Status {
    pub text: String,
    pub level: Level,
    pub at: Instant,
}

impl Status {
    fn new(text: impl Into<String>, level: Level) -> Self {
        Self {
            text: text.into(),
            level,
            at: Instant::now(),
        }
    }

    /// I messaggi trascorsi sbiadiscono per non restare a schermo per sempre.
    pub fn is_stale(&self) -> bool {
        self.at.elapsed().as_secs_f32() > 6.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Number,
    /// Valore scelto tra alternative fisse, con frecce sinistra/destra.
    Choice(Vec<String>),
}

#[derive(Debug, Clone)]
pub struct Field {
    pub label: &'static str,
    pub value: String,
    pub kind: FieldKind,
    pub hint: &'static str,
}

impl Field {
    fn text(label: &'static str, value: impl Into<String>, hint: &'static str) -> Self {
        Self {
            label,
            value: value.into(),
            kind: FieldKind::Text,
            hint,
        }
    }

    fn number(label: &'static str, value: impl Into<String>, hint: &'static str) -> Self {
        Self {
            label,
            value: value.into(),
            kind: FieldKind::Number,
            hint,
        }
    }

    fn choice(label: &'static str, options: Vec<String>, current: String, hint: &'static str) -> Self {
        Self {
            label,
            value: current,
            kind: FieldKind::Choice(options),
            hint,
        }
    }

    fn cycle(&mut self, forward: bool) {
        if let FieldKind::Choice(options) = &self.kind {
            if options.is_empty() {
                return;
            }
            let pos = options.iter().position(|o| *o == self.value).unwrap_or(0);
            let next = if forward {
                (pos + 1) % options.len()
            } else {
                (pos + options.len() - 1) % options.len()
            };
            self.value = options[next].clone();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormAction {
    NewFormula,
    EditFormulaMeta,
    AddNote,
    EditNote(usize),
    NewMaterial,
    EditMaterial(usize),
    AddDryDown,
}

pub struct Form {
    pub title: String,
    pub action: FormAction,
    pub fields: Vec<Field>,
    pub idx: usize,
}

impl Form {
    fn new(title: impl Into<String>, action: FormAction, fields: Vec<Field>) -> Self {
        Self {
            title: title.into(),
            action,
            fields,
            idx: 0,
        }
    }

    fn value(&self, label: &str) -> String {
        self.fields
            .iter()
            .find(|f| f.label == label)
            .map(|f| f.value.trim().to_string())
            .unwrap_or_default()
    }
}

/// Cosa eliminare quando la conferma viene accettata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum ConfirmAction {
    DeleteFormula,
    DeleteNote,
    DeleteMaterial,
    DeleteDryDown,
}

pub struct Confirm {
    pub prompt: String,
    pub action: ConfirmAction,
}

pub enum Mode {
    Normal,
    Form(Form),
    Confirm(Confirm),
}

pub struct App {
    pub formulas: Vec<Formula>,
    pub materials: Vec<Material>,
    pub view: View,
    pub pane: Pane,
    pub formula_idx: usize,
    pub note_idx: usize,
    pub material_idx: usize,
    pub drydown_idx: usize,
    pub compare_right: usize,
    pub compare_focus_right: bool,
    pub theme_idx: usize,
    pub mode: Mode,
    pub status: Status,
    pub should_quit: bool,
    pyramid_anim: Instant,
    drydown_anim: Instant,
    started: Instant,
}

impl App {
    pub fn new() -> Self {
        let (formulas, mut warnings) = storage::load_formulas();
        let (materials, material_warnings) = storage::load_materials();
        warnings.extend(material_warnings);

        let status = if warnings.is_empty() {
            let count = formulas.len();
            Status::new(
                format!(
                    "{count} formule caricate da {}",
                    storage::data_dir().display()
                ),
                Level::Info,
            )
        } else {
            Status::new(
                format!("File non leggibili: {}", warnings.join("; ")),
                Level::Error,
            )
        };

        let now = Instant::now();
        Self {
            formulas,
            materials,
            view: View::Formulas,
            pane: Pane::List,
            formula_idx: 0,
            note_idx: 0,
            material_idx: 0,
            drydown_idx: 0,
            compare_right: 0,
            compare_focus_right: false,
            theme_idx: 0,
            mode: Mode::Normal,
            status,
            should_quit: false,
            pyramid_anim: now,
            drydown_anim: now,
            started: now,
        }
    }

    // ---------------------------------------------------------------- accessor

    pub fn theme(&self) -> Theme {
        THEMES[self.theme_idx % THEMES.len()]
    }

    pub fn formula(&self) -> Option<&Formula> {
        self.formulas.get(self.formula_idx)
    }

    fn formula_mut(&mut self) -> Option<&mut Formula> {
        self.formulas.get_mut(self.formula_idx)
    }

    pub fn material(&self) -> Option<&Material> {
        self.materials.get(self.material_idx)
    }

    /// Indici delle note nell'ordine in cui vengono mostrate: per fascia,
    /// dalla percentuale piu' alta alla piu' bassa.
    pub fn note_order(formula: &Formula) -> Vec<usize> {
        Tier::ALL
            .iter()
            .flat_map(|tier| {
                formula
                    .tier_notes(*tier)
                    .into_iter()
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Indice reale nella formula della nota attualmente selezionata.
    pub fn selected_note(&self) -> Option<usize> {
        let formula = self.formula()?;
        Self::note_order(formula).get(self.note_idx).copied()
    }

    // --------------------------------------------------------------- animation

    pub fn pyramid_progress(&self) -> f32 {
        (self.pyramid_anim.elapsed().as_secs_f32() * 1000.0 / PYRAMID_ANIM_MS).clamp(0.0, 1.0)
    }

    pub fn drydown_progress(&self) -> f32 {
        (self.drydown_anim.elapsed().as_secs_f32() * 1000.0 / DRYDOWN_ANIM_MS).clamp(0.0, 1.0)
    }

    /// Oscillazione 0..1 usata per far pulsare le barre sbilanciate.
    pub fn pulse(&self) -> f32 {
        let t = self.started.elapsed().as_secs_f32();
        0.5 - 0.5 * (t * 5.0).cos()
    }

    /// Porta le animazioni a fine corsa, per rendere deterministici i test di render.
    #[cfg(test)]
    pub fn finish_animations(&mut self) {
        let past = Instant::now()
            .checked_sub(std::time::Duration::from_secs(5))
            .unwrap_or_else(Instant::now);
        self.pyramid_anim = past;
        self.drydown_anim = past;
    }

    fn replay_pyramid(&mut self) {
        self.pyramid_anim = Instant::now();
    }

    fn replay_drydown(&mut self) {
        self.drydown_anim = Instant::now();
    }

    // ------------------------------------------------------------------ status

    fn info(&mut self, text: impl Into<String>) {
        self.status = Status::new(text, Level::Info);
    }

    fn ok(&mut self, text: impl Into<String>) {
        self.status = Status::new(text, Level::Ok);
    }

    fn warn(&mut self, text: impl Into<String>) {
        self.status = Status::new(text, Level::Warn);
    }

    fn error(&mut self, text: impl Into<String>) {
        self.status = Status::new(text, Level::Error);
    }

    // ----------------------------------------------------------- persistence

    fn persist_current(&mut self) {
        let Some(formula) = self.formulas.get_mut(self.formula_idx) else {
            return;
        };
        formula.touch();
        let formula = self.formulas[self.formula_idx].clone();
        if let Err(err) = storage::save_formula(&formula) {
            self.error(format!("Salvataggio fallito: {err}"));
        }
    }

    fn persist_materials(&mut self) {
        if let Err(err) = storage::save_materials(&self.materials) {
            self.error(format!("Salvataggio libreria fallito: {err}"));
        }
    }

    // ------------------------------------------------------------ key handling

    pub fn on_key(&mut self, key: KeyEvent) {
        match &mut self.mode {
            Mode::Form(_) => self.form_key(key),
            Mode::Confirm(_) => self.confirm_key(key),
            Mode::Normal => self.normal_key(key),
        }
    }

    fn normal_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && matches!(key.code, KeyCode::Char('c')) {
            self.should_quit = true;
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('?') => self.set_view(View::Help),
            KeyCode::Tab => self.cycle_view(true),
            KeyCode::BackTab => self.cycle_view(false),
            KeyCode::Char(c @ '1'..='5') => {
                let idx = c as usize - '1' as usize;
                self.set_view(View::TABS[idx]);
            }
            KeyCode::Char('t') => {
                self.theme_idx = (self.theme_idx + 1) % THEMES.len();
                let name = self.theme().name;
                self.info(format!("Palette: {name}"));
            }
            KeyCode::Char('r') => {
                self.replay_pyramid();
                self.replay_drydown();
                self.info("Animazioni rigiocate");
            }
            _ => match self.view {
                View::Formulas => self.formulas_key(key),
                View::Materials => self.materials_key(key),
                View::DryDown => self.drydown_key(key),
                View::Compare => self.compare_key(key),
                View::Help => {}
            },
        }
    }

    fn set_view(&mut self, view: View) {
        if self.view == view {
            return;
        }
        self.view = view;
        match view {
            View::Formulas | View::Compare => self.replay_pyramid(),
            View::DryDown => self.replay_drydown(),
            _ => {}
        }
    }

    fn cycle_view(&mut self, forward: bool) {
        let len = View::TABS.len();
        let pos = self.view.index();
        let next = if forward {
            (pos + 1) % len
        } else {
            (pos + len - 1) % len
        };
        self.set_view(View::TABS[next]);
    }

    fn formulas_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.pane = Pane::List,
            KeyCode::Right | KeyCode::Char('l') => self.pane = Pane::Notes,
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Char('n') => self.open_new_formula(),
            KeyCode::Char('e') => self.open_edit(),
            KeyCode::Char('a') => self.open_add_note(None),
            KeyCode::Char('x') | KeyCode::Delete => self.request_delete(),
            KeyCode::Char('V') => self.new_version(),
            _ => {}
        }
    }

    fn materials_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.material_idx = step(self.material_idx, -1, self.materials.len())
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.material_idx = step(self.material_idx, 1, self.materials.len())
            }
            KeyCode::Char('n') => self.open_new_material(),
            KeyCode::Char('e') => self.open_edit_material(),
            KeyCode::Char('x') | KeyCode::Delete => self.request_delete(),
            KeyCode::Char('a') | KeyCode::Enter => {
                // Scorciatoia: porta la materia prima selezionata nella formula corrente.
                let name = self.material().map(|m| m.name.clone());
                match name {
                    Some(name) if self.formula().is_some() => self.open_add_note(Some(name)),
                    Some(_) => self.warn("Nessuna formula selezionata: creane una con 'n' nella vista Formule"),
                    None => {}
                }
            }
            _ => {}
        }
    }

    fn drydown_key(&mut self, key: KeyEvent) {
        let len = self.formula().map(|f| f.drydown.len()).unwrap_or(0);
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.drydown_idx = step(self.drydown_idx, -1, len),
            KeyCode::Down | KeyCode::Char('j') => self.drydown_idx = step(self.drydown_idx, 1, len),
            KeyCode::Char('[') => {
                self.formula_idx = step(self.formula_idx, -1, self.formulas.len());
                self.on_formula_changed();
            }
            KeyCode::Char(']') => {
                self.formula_idx = step(self.formula_idx, 1, self.formulas.len());
                self.on_formula_changed();
            }
            KeyCode::Char('a') => self.open_add_drydown(),
            KeyCode::Char('x') | KeyCode::Delete => self.request_delete(),
            _ => {}
        }
    }

    fn compare_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.compare_focus_right = false,
            KeyCode::Right | KeyCode::Char('l') => self.compare_focus_right = true,
            KeyCode::Tab => self.compare_focus_right = !self.compare_focus_right,
            KeyCode::Up | KeyCode::Char('k') => self.move_compare(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_compare(1),
            _ => {}
        }
    }

    fn move_compare(&mut self, delta: isize) {
        let len = self.formulas.len();
        if self.compare_focus_right {
            self.compare_right = step(self.compare_right, delta, len);
        } else {
            self.formula_idx = step(self.formula_idx, delta, len);
            self.on_formula_changed();
        }
        self.replay_pyramid();
    }

    fn move_selection(&mut self, delta: isize) {
        match self.pane {
            Pane::List => {
                self.formula_idx = step(self.formula_idx, delta, self.formulas.len());
                self.on_formula_changed();
                self.replay_pyramid();
            }
            Pane::Notes => {
                let len = self.formula().map(|f| f.notes.len()).unwrap_or(0);
                self.note_idx = step(self.note_idx, delta, len);
            }
        }
    }

    fn on_formula_changed(&mut self) {
        self.note_idx = 0;
        self.drydown_idx = 0;
        self.replay_drydown();
    }

    // -------------------------------------------------------------- form flow

    fn open_new_formula(&mut self) {
        self.mode = Mode::Form(Form::new(
            "Nuova formula",
            FormAction::NewFormula,
            vec![
                Field::text("Nome", "", "nome della fragranza"),
                Field::text("Descrizione", "", "opzionale"),
            ],
        ));
    }

    fn open_edit(&mut self) {
        match self.pane {
            Pane::List => self.open_edit_formula_meta(),
            Pane::Notes => self.open_edit_note(),
        }
    }

    fn open_edit_formula_meta(&mut self) {
        let Some(formula) = self.formula() else {
            self.warn("Nessuna formula da modificare");
            return;
        };
        let (name, description) = (formula.name.clone(), formula.description.clone());
        self.mode = Mode::Form(Form::new(
            "Modifica formula",
            FormAction::EditFormulaMeta,
            vec![
                Field::text("Nome", name, "rinominare rinomina anche il file"),
                Field::text("Descrizione", description, "opzionale"),
            ],
        ));
    }

    fn open_add_note(&mut self, material: Option<String>) {
        if self.formula().is_none() {
            self.warn("Crea prima una formula con 'n'");
            return;
        }
        // Il campo parte vuoto: prefill solo quando l'utente ha scelto una
        // materia prima dalla libreria, altrimenti si scriverebbe di seguito al default.
        let default_material = material.unwrap_or_default();
        let headroom = self.formula().map(|f| f.headroom()).unwrap_or(100.0);
        self.mode = Mode::Form(Form::new(
            "Aggiungi nota",
            FormAction::AddNote,
            vec![
                Field::text(
                    "Materia prima",
                    default_material,
                    "nome libero, o scegli dalla libreria con 'a' in Materie prime",
                ),
                Field::number(
                    "Percentuale",
                    // Proposta prudente: mai oltre lo spazio che resta.
                    format!("{:.1}", headroom.clamp(0.0, 5.0)),
                    "% sul totale",
                ),
                Field::choice(
                    "Fascia",
                    Tier::ALL.iter().map(|t| t.label().to_string()).collect(),
                    Tier::Top.label().to_string(),
                    "frecce sinistra/destra",
                ),
            ],
        ));
    }

    fn open_edit_note(&mut self) {
        let Some(idx) = self.selected_note() else {
            self.warn("Nessuna nota selezionata");
            return;
        };
        let note = self.formulas[self.formula_idx].notes[idx].clone();
        self.mode = Mode::Form(Form::new(
            "Modifica nota",
            FormAction::EditNote(idx),
            vec![
                Field::text("Materia prima", note.material, "nome libero o dalla libreria"),
                Field::number("Percentuale", format!("{:.2}", note.percent), "% sul totale"),
                Field::choice(
                    "Fascia",
                    Tier::ALL.iter().map(|t| t.label().to_string()).collect(),
                    note.tier.label().to_string(),
                    "frecce sinistra/destra",
                ),
            ],
        ));
    }

    fn open_new_material(&mut self) {
        self.mode = Mode::Form(Form::new(
            "Nuova materia prima",
            FormAction::NewMaterial,
            vec![
                Field::text("Nome", "", "come compare nelle formule"),
                Field::text("Famiglia", "", "es. Agrumato, Legnoso"),
                Field::number("Limite IFRA", "", "% massima, vuoto se n.d."),
                Field::text("Note", "", "appunti liberi"),
            ],
        ));
    }

    fn open_edit_material(&mut self) {
        let Some(material) = self.material().cloned() else {
            self.warn("Nessuna materia prima selezionata");
            return;
        };
        let idx = self.material_idx;
        self.mode = Mode::Form(Form::new(
            "Modifica materia prima",
            FormAction::EditMaterial(idx),
            vec![
                Field::text("Nome", material.name, "come compare nelle formule"),
                Field::text("Famiglia", material.family, "es. Agrumato, Legnoso"),
                Field::number(
                    "Limite IFRA",
                    material
                        .ifra_limit
                        .map(|l| format!("{l}"))
                        .unwrap_or_default(),
                    "% massima, vuoto se n.d.",
                ),
                Field::text("Note", material.notes, "appunti liberi"),
            ],
        ));
    }

    fn open_add_drydown(&mut self) {
        if self.formula().is_none() {
            self.warn("Nessuna formula selezionata");
            return;
        }
        let next_hours = self
            .formula()
            .and_then(|f| f.drydown_curve().last().map(|(h, _)| *h))
            .map(|h| if h < 1.0 { 1.0 } else { h * 2.0 })
            .unwrap_or(0.0);
        self.mode = Mode::Form(Form::new(
            "Rilevazione dry-down",
            FormAction::AddDryDown,
            vec![
                Field::number("Ore", format!("{next_hours:.1}"), "ore dall'applicazione"),
                Field::number("Intensita", "7", "0-10"),
                Field::text("Nota", "", "cosa senti adesso"),
            ],
        ));
    }

    fn form_key(&mut self, key: KeyEvent) {
        let Mode::Form(form) = &mut self.mode else {
            return;
        };

        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
            }
            KeyCode::Enter => {
                self.submit_form();
            }
            KeyCode::Tab | KeyCode::Down => {
                form.idx = (form.idx + 1) % form.fields.len();
            }
            KeyCode::BackTab | KeyCode::Up => {
                form.idx = (form.idx + form.fields.len() - 1) % form.fields.len();
            }
            KeyCode::Left => form.fields[form.idx].cycle(false),
            KeyCode::Right => form.fields[form.idx].cycle(true),
            KeyCode::Backspace => {
                let field = &mut form.fields[form.idx];
                if field.kind != FieldKind::Choice(Vec::new()) {
                    field.value.pop();
                }
            }
            KeyCode::Char(c) => {
                let field = &mut form.fields[form.idx];
                match &field.kind {
                    FieldKind::Choice(_) => {}
                    FieldKind::Number => {
                        if c.is_ascii_digit() || c == '.' || c == ',' {
                            field.value.push(if c == ',' { '.' } else { c });
                        }
                    }
                    FieldKind::Text => field.value.push(c),
                }
            }
            _ => {}
        }
    }

    fn submit_form(&mut self) {
        let Mode::Form(form) = &self.mode else {
            return;
        };

        match form.action {
            FormAction::NewFormula => {
                let name = form.value("Nome");
                if name.is_empty() {
                    self.warn("Il nome e' obbligatorio");
                    return;
                }
                if self
                    .formulas
                    .iter()
                    .any(|f| f.name.eq_ignore_ascii_case(&name) && f.version == 1)
                {
                    self.warn(format!("'{name}' v1 esiste gia': usa 'V' per una nuova versione"));
                    return;
                }
                let formula = Formula::new(name, form.value("Descrizione"));
                match storage::save_formula(&formula) {
                    Ok(path) => {
                        let title = formula.title();
                        self.formulas.push(formula);
                        self.sort_formulas_selecting(&title);
                        self.mode = Mode::Normal;
                        self.pane = Pane::Notes;
                        self.replay_pyramid();
                        self.ok(format!("Creata {title} in {}", path.display()));
                    }
                    Err(err) => self.error(format!("Salvataggio fallito: {err}")),
                }
            }

            FormAction::EditFormulaMeta => {
                let name = form.value("Nome");
                if name.is_empty() {
                    self.warn("Il nome e' obbligatorio");
                    return;
                }
                let description = form.value("Descrizione");
                let Some(old) = self.formula().cloned() else {
                    return;
                };
                let old_path = storage::formula_path(&old);
                if let Some(formula) = self.formula_mut() {
                    formula.name = name;
                    formula.description = description;
                }
                self.persist_current();
                let new_path = self
                    .formula()
                    .map(storage::formula_path)
                    .unwrap_or_else(|| old_path.clone());
                if new_path != old_path {
                    // Il rename cambia il nome file: rimuovo il vecchio per non lasciare duplicati.
                    if let Err(err) = std::fs::remove_file(&old_path)
                        && err.kind() != std::io::ErrorKind::NotFound {
                            self.error(format!("Vecchio file non rimosso: {err}"));
                        }
                }
                let title = self.formula().map(|f| f.title()).unwrap_or_default();
                self.sort_formulas_selecting(&title);
                self.mode = Mode::Normal;
                self.ok(format!("Aggiornata {title}"));
            }

            FormAction::AddNote | FormAction::EditNote(_) => {
                let material = form.value("Materia prima");
                if material.is_empty() {
                    self.warn("Indica la materia prima");
                    return;
                }
                let Some(percent) = parse_percent(&form.value("Percentuale")) else {
                    self.warn("Percentuale non valida (0-100)");
                    return;
                };
                let tier = Tier::from_label(&form.value("Fascia"));
                let action = form.action;

                let unknown = !self.materials.iter().any(|m| m.name == material);
                if let Some(formula) = self.formula_mut() {
                    match action {
                        FormAction::EditNote(idx) if idx < formula.notes.len() => {
                            formula.notes[idx] = Note {
                                material: material.clone(),
                                percent,
                                tier,
                            };
                        }
                        _ => formula.notes.push(Note {
                            material: material.clone(),
                            percent,
                            tier,
                        }),
                    }
                }
                self.persist_current();
                self.mode = Mode::Normal;
                self.pane = Pane::Notes;
                self.replay_pyramid();
                self.report_note_change(&material, unknown);
            }

            FormAction::NewMaterial | FormAction::EditMaterial(_) => {
                let name = form.value("Nome");
                if name.is_empty() {
                    self.warn("Il nome e' obbligatorio");
                    return;
                }
                let raw_limit = form.value("Limite IFRA");
                let ifra_limit = if raw_limit.is_empty() {
                    None
                } else {
                    match parse_percent(&raw_limit) {
                        Some(v) => Some(v),
                        None => {
                            self.warn("Limite IFRA non valido (0-100)");
                            return;
                        }
                    }
                };
                let material = Material::new(
                    name.clone(),
                    form.value("Famiglia"),
                    ifra_limit,
                    form.value("Note"),
                );
                let action = form.action;

                match action {
                    FormAction::EditMaterial(idx) if idx < self.materials.len() => {
                        let previous = self.materials[idx].name.clone();
                        self.materials[idx] = material;
                        if previous != name {
                            self.rename_material_in_formulas(&previous, &name);
                        }
                    }
                    _ => {
                        if self
                            .materials
                            .iter()
                            .any(|m| m.name.eq_ignore_ascii_case(&name))
                        {
                            self.warn(format!("'{name}' e' gia' in libreria"));
                            return;
                        }
                        self.materials.push(material);
                    }
                }
                self.materials.sort_by(|a, b| a.name.cmp(&b.name));
                self.material_idx = self
                    .materials
                    .iter()
                    .position(|m| m.name == name)
                    .unwrap_or(0);
                self.persist_materials();
                self.mode = Mode::Normal;
                self.ok(format!("Libreria aggiornata: {name}"));
            }

            FormAction::AddDryDown => {
                let Some(hours) = parse_hours(&form.value("Ore")) else {
                    self.warn("Ore non valide");
                    return;
                };
                let Some(intensity) = parse_intensity(&form.value("Intensita")) else {
                    self.warn("Intensita' non valida (0-10)");
                    return;
                };
                let text = form.value("Nota");
                if let Some(formula) = self.formula_mut() {
                    formula.drydown.push(DryDownEntry {
                        at: Local::now(),
                        hours,
                        intensity,
                        text,
                    });
                    formula.drydown.sort_by(|a, b| a.hours.total_cmp(&b.hours));
                }
                self.persist_current();
                self.mode = Mode::Normal;
                self.replay_drydown();
                self.ok(format!("Rilevazione a {hours:.1} h registrata"));
            }
        }
    }

    fn report_note_change(&mut self, material: &str, unknown: bool) {
        let Some(formula) = self.formula() else { return };
        let total = formula.total_percent();
        let alerts = formula.ifra_alerts(&self.materials);

        if let Some(alert) = alerts.iter().find(|a| a.material == material) {
            let (percent, limit) = (alert.percent, alert.limit);
            self.warn(format!(
                "IFRA: {material} al {percent:.2}% supera il limite di {limit:.2}%"
            ));
        } else if total > 100.0 {
            self.warn(format!("Totale {total:.2}%: formula sbilanciata"));
        } else if unknown {
            self.info(format!("{material} non e' in libreria: aggiungila con 'n' in Materie prime"));
        } else {
            self.ok(format!("{material} aggiunta - totale {total:.2}%"));
        }
    }

    /// Allinea le note delle formule quando una materia prima viene rinominata.
    fn rename_material_in_formulas(&mut self, from: &str, to: &str) {
        let mut touched = Vec::new();
        for (idx, formula) in self.formulas.iter_mut().enumerate() {
            let mut changed = false;
            for note in formula.notes.iter_mut().filter(|n| n.material == from) {
                note.material = to.to_string();
                changed = true;
            }
            if changed {
                formula.touch();
                touched.push(idx);
            }
        }
        for idx in touched {
            let formula = self.formulas[idx].clone();
            if let Err(err) = storage::save_formula(&formula) {
                self.error(format!("Salvataggio {} fallito: {err}", formula.title()));
            }
        }
    }

    fn sort_formulas_selecting(&mut self, title: &str) {
        self.formulas
            .sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
        self.formula_idx = self
            .formulas
            .iter()
            .position(|f| f.title() == title)
            .unwrap_or(0);
        self.note_idx = 0;
        self.drydown_idx = 0;
    }

    fn new_version(&mut self) {
        let Some(formula) = self.formula() else {
            self.warn("Nessuna formula selezionata");
            return;
        };
        // La nuova iterazione parte dalla versione piu' alta esistente per quella fragranza.
        let highest = self
            .formulas
            .iter()
            .filter(|f| f.name == formula.name)
            .map(|f| f.version)
            .max()
            .unwrap_or(formula.version);
        let mut next = formula.next_version();
        next.version = highest + 1;

        match storage::save_formula(&next) {
            Ok(_) => {
                let title = next.title();
                self.formulas.push(next);
                self.sort_formulas_selecting(&title);
                self.replay_pyramid();
                self.ok(format!("Creata {title} dalla versione precedente"));
            }
            Err(err) => self.error(format!("Salvataggio fallito: {err}")),
        }
    }

    // ----------------------------------------------------------- confirm flow

    fn request_delete(&mut self) {
        match self.view {
            View::Formulas => match self.pane {
                Pane::List => {
                    let Some(formula) = self.formula() else {
                        self.warn("Nessuna formula da eliminare");
                        return;
                    };
                    self.mode = Mode::Confirm(Confirm {
                        prompt: format!("Eliminare {} e il suo file TOML?", formula.title()),
                        action: ConfirmAction::DeleteFormula,
                    });
                }
                Pane::Notes => {
                    let Some(idx) = self.selected_note() else {
                        self.warn("Nessuna nota da eliminare");
                        return;
                    };
                    let note = &self.formulas[self.formula_idx].notes[idx];
                    self.mode = Mode::Confirm(Confirm {
                        prompt: format!("Eliminare la nota {} ({:.2}%)?", note.material, note.percent),
                        action: ConfirmAction::DeleteNote,
                    });
                }
            },
            View::Materials => {
                let Some(material) = self.material() else {
                    self.warn("Nessuna materia prima da eliminare");
                    return;
                };
                let name = material.name.clone();
                let used = self
                    .formulas
                    .iter()
                    .filter(|f| f.notes.iter().any(|n| n.material == name))
                    .count();
                let prompt = if used > 0 {
                    format!("{name} e' usata in {used} formule. Eliminarla dalla libreria?")
                } else {
                    format!("Eliminare {name} dalla libreria?")
                };
                self.mode = Mode::Confirm(Confirm {
                    prompt,
                    action: ConfirmAction::DeleteMaterial,
                });
            }
            View::DryDown => {
                let Some(formula) = self.formula() else { return };
                if formula.drydown.is_empty() {
                    self.warn("Nessuna rilevazione da eliminare");
                    return;
                }
                self.mode = Mode::Confirm(Confirm {
                    prompt: "Eliminare la rilevazione selezionata?".to_string(),
                    action: ConfirmAction::DeleteDryDown,
                });
            }
            _ => {}
        }
    }

    fn confirm_key(&mut self, key: KeyEvent) {
        let Mode::Confirm(confirm) = &self.mode else {
            return;
        };
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                let action = confirm.action;
                self.mode = Mode::Normal;
                self.apply_delete(action);
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.info("Annullato");
            }
            _ => {}
        }
    }

    fn apply_delete(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::DeleteFormula => {
                let Some(formula) = self.formula().cloned() else {
                    return;
                };
                if let Err(err) = storage::delete_formula(&formula) {
                    self.error(format!("Eliminazione fallita: {err}"));
                    return;
                }
                self.formulas.remove(self.formula_idx);
                self.formula_idx = self.formula_idx.min(self.formulas.len().saturating_sub(1));
                self.compare_right = self.compare_right.min(self.formulas.len().saturating_sub(1));
                self.on_formula_changed();
                self.ok(format!("{} eliminata", formula.title()));
            }
            ConfirmAction::DeleteNote => {
                let Some(idx) = self.selected_note() else { return };
                let removed = self.formulas[self.formula_idx].notes.remove(idx);
                let len = self.formulas[self.formula_idx].notes.len();
                self.note_idx = self.note_idx.min(len.saturating_sub(1));
                self.persist_current();
                self.replay_pyramid();
                self.ok(format!("Nota {} rimossa", removed.material));
            }
            ConfirmAction::DeleteMaterial => {
                if self.material_idx >= self.materials.len() {
                    return;
                }
                let removed = self.materials.remove(self.material_idx);
                self.material_idx = self.material_idx.min(self.materials.len().saturating_sub(1));
                self.persist_materials();
                self.ok(format!("{} rimossa dalla libreria", removed.name));
            }
            ConfirmAction::DeleteDryDown => {
                let idx = self.drydown_idx;
                let Some(formula) = self.formula_mut() else { return };
                if idx >= formula.drydown.len() {
                    return;
                }
                formula.drydown.remove(idx);
                let len = formula.drydown.len();
                self.drydown_idx = self.drydown_idx.min(len.saturating_sub(1));
                self.persist_current();
                self.replay_drydown();
                self.ok("Rilevazione rimossa");
            }
        }
    }
}

/// Sposta un indice dentro `len`, senza wrap: agli estremi resta fermo.
fn step(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let max = len as isize - 1;
    (current as isize + delta).clamp(0, max) as usize
}

fn parse_percent(raw: &str) -> Option<f32> {
    let value: f32 = raw.trim().replace(',', ".").parse().ok()?;
    (value.is_finite() && (0.0..=100.0).contains(&value)).then_some(value)
}

fn parse_hours(raw: &str) -> Option<f32> {
    let value: f32 = raw.trim().replace(',', ".").parse().ok()?;
    (value.is_finite() && (0.0..=1000.0).contains(&value)).then_some(value)
}

fn parse_intensity(raw: &str) -> Option<u8> {
    let value: f32 = raw.trim().replace(',', ".").parse().ok()?;
    (0.0..=10.0)
        .contains(&value)
        .then(|| value.round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// App su una cartella temporanea vuota, isolata per test.
    fn app_in_temp_dir(name: &str) -> App {
        let dir = std::env::temp_dir().join(format!("profumelabtui-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        storage::set_test_dir(dir);
        storage::ensure_dirs().expect("cartella dati");
        App::new()
    }

    fn press(app: &mut App, code: KeyCode) {
        app.on_key(KeyEvent::from(code));
    }

    fn type_text(app: &mut App, text: &str) {
        for ch in text.chars() {
            press(app, KeyCode::Char(ch));
        }
    }

    #[test]
    fn creating_a_formula_with_a_note_writes_it_to_disk_and_reloads() {
        let mut app = app_in_temp_dir("crea-formula");
        assert!(app.formulas.is_empty());

        // Nuova formula: 'n', nome, Tab, descrizione, Invio.
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Notte d'Ambra");
        press(&mut app, KeyCode::Tab);
        type_text(&mut app, "prova");
        press(&mut app, KeyCode::Enter);

        assert_eq!(app.formulas.len(), 1);
        assert!(matches!(app.mode, Mode::Normal), "il form deve chiudersi");
        assert!(storage::formula_path(app.formula().unwrap()).exists());

        // Nota: 'a', materia prima, percentuale, fascia FONDO, Invio.
        press(&mut app, KeyCode::Char('a'));
        type_text(&mut app, "Vetiver");
        press(&mut app, KeyCode::Tab);
        for _ in 0..4 {
            press(&mut app, KeyCode::Backspace);
        }
        type_text(&mut app, "14,5");
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Right);
        press(&mut app, KeyCode::Right);
        press(&mut app, KeyCode::Enter);

        let note = &app.formula().unwrap().notes[0];
        assert_eq!(note.material, "Vetiver");
        assert_eq!(note.percent, 14.5, "la virgola decimale va accettata");
        assert_eq!(note.tier, Tier::Base);

        // Ricaricando da disco si ritrova tutto.
        let (reloaded, warnings) = storage::load_formulas();
        assert!(warnings.is_empty(), "warning inattesi: {warnings:?}");
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].name, "Notte d'Ambra");
        assert_eq!(reloaded[0].notes.len(), 1);
        assert_eq!(reloaded[0].notes[0].percent, 14.5);
    }

    #[test]
    fn new_version_keeps_the_previous_file_and_adds_one() {
        let mut app = app_in_temp_dir("versioni");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Iterazioni");
        press(&mut app, KeyCode::Enter);

        press(&mut app, KeyCode::Char('V'));
        press(&mut app, KeyCode::Char('V'));

        let versions: Vec<u32> = app.formulas.iter().map(|f| f.version).collect();
        assert_eq!(versions, vec![1, 2, 3]);
        let (on_disk, _) = storage::load_formulas();
        assert_eq!(on_disk.len(), 3, "ogni versione ha il suo file");
    }

    #[test]
    fn renaming_a_formula_does_not_leave_the_old_file_behind() {
        let mut app = app_in_temp_dir("rinomina");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Primo Nome");
        press(&mut app, KeyCode::Enter);
        let old_path = storage::formula_path(app.formula().unwrap());

        app.pane = Pane::List;
        press(&mut app, KeyCode::Char('e'));
        for _ in 0.."Primo Nome".len() {
            press(&mut app, KeyCode::Backspace);
        }
        type_text(&mut app, "Secondo Nome");
        press(&mut app, KeyCode::Enter);

        assert!(!old_path.exists(), "il vecchio file va rimosso");
        let (on_disk, _) = storage::load_formulas();
        assert_eq!(on_disk.len(), 1);
        assert_eq!(on_disk[0].name, "Secondo Nome");
    }

    #[test]
    fn deleting_a_formula_asks_first_and_then_removes_the_file() {
        let mut app = app_in_temp_dir("elimina");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Da Eliminare");
        press(&mut app, KeyCode::Enter);
        let path = storage::formula_path(app.formula().unwrap());

        app.pane = Pane::List;
        press(&mut app, KeyCode::Char('x'));
        assert!(matches!(app.mode, Mode::Confirm(_)), "serve una conferma");

        // Un rifiuto lascia tutto al suo posto.
        press(&mut app, KeyCode::Char('n'));
        assert_eq!(app.formulas.len(), 1);
        assert!(path.exists());

        press(&mut app, KeyCode::Char('x'));
        press(&mut app, KeyCode::Char('y'));
        assert!(app.formulas.is_empty());
        assert!(!path.exists());
    }

    #[test]
    fn renaming_a_material_updates_the_formulas_that_use_it() {
        let mut app = app_in_temp_dir("rinomina-materia");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Con Vetiver");
        press(&mut app, KeyCode::Enter);

        press(&mut app, KeyCode::Char('a'));
        type_text(&mut app, "Vetiver");
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.formula().unwrap().notes[0].material, "Vetiver");

        // In libreria: rinomina "Vetiver" in "Vetiver Haiti".
        app.view = View::Materials;
        app.material_idx = app
            .materials
            .iter()
            .position(|m| m.name == "Vetiver")
            .expect("Vetiver in libreria");
        press(&mut app, KeyCode::Char('e'));
        type_text(&mut app, " Haiti");
        press(&mut app, KeyCode::Enter);

        assert_eq!(
            app.formulas[0].notes[0].material, "Vetiver Haiti",
            "la nota deve seguire il nuovo nome"
        );
        let (on_disk, _) = storage::load_formulas();
        assert_eq!(on_disk[0].notes[0].material, "Vetiver Haiti");
    }

    #[test]
    fn a_note_over_the_ifra_limit_is_reported_as_a_warning() {
        let mut app = app_in_temp_dir("ifra");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Troppo Eugenolo");
        press(&mut app, KeyCode::Enter);

        press(&mut app, KeyCode::Char('a'));
        type_text(&mut app, "Eugenolo");
        press(&mut app, KeyCode::Tab);
        for _ in 0..4 {
            press(&mut app, KeyCode::Backspace);
        }
        // Il limite catalogato per l'eugenolo e' 0.50%.
        type_text(&mut app, "2");
        press(&mut app, KeyCode::Enter);

        assert_eq!(app.status.level, Level::Warn);
        assert!(
            app.status.text.contains("IFRA"),
            "atteso un avviso IFRA, trovato: {}",
            app.status.text
        );
        assert_eq!(app.formula().unwrap().ifra_alerts(&app.materials).len(), 1);
    }

    #[test]
    fn an_unbalanced_total_is_reported_as_a_warning() {
        let mut app = app_in_temp_dir("sbilanciata");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Oltre Cento");
        press(&mut app, KeyCode::Enter);

        for _ in 0..3 {
            press(&mut app, KeyCode::Char('a'));
            type_text(&mut app, "Lavanda");
            press(&mut app, KeyCode::Tab);
            for _ in 0..4 {
                press(&mut app, KeyCode::Backspace);
            }
            type_text(&mut app, "40");
            press(&mut app, KeyCode::Enter);
        }

        let formula = app.formula().unwrap();
        assert_eq!(formula.total_percent(), 120.0);
        assert_eq!(formula.balance(), crate::model::Balance::Over);
        assert_eq!(app.status.level, Level::Warn);
        assert!(app.status.text.contains("sbilanciata"));
    }

    #[test]
    fn a_drydown_entry_is_stored_in_time_order() {
        let mut app = app_in_temp_dir("drydown");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Evoluzione");
        press(&mut app, KeyCode::Enter);
        app.view = View::DryDown;

        for hours in ["4", "0"] {
            press(&mut app, KeyCode::Char('a'));
            for _ in 0..8 {
                press(&mut app, KeyCode::Backspace);
            }
            type_text(&mut app, hours);
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Tab);
            type_text(&mut app, "nota di test");
            press(&mut app, KeyCode::Enter);
        }

        let curve = app.formula().unwrap().drydown_curve();
        assert_eq!(curve.iter().map(|p| p.0).collect::<Vec<_>>(), vec![0.0, 4.0]);
        let (on_disk, _) = storage::load_formulas();
        assert_eq!(on_disk[0].drydown.len(), 2);
    }

    #[test]
    fn escape_closes_a_form_without_saving_anything() {
        let mut app = app_in_temp_dir("annulla");
        press(&mut app, KeyCode::Char('n'));
        type_text(&mut app, "Mai Salvata");
        press(&mut app, KeyCode::Esc);

        assert!(matches!(app.mode, Mode::Normal));
        assert!(app.formulas.is_empty());
        let (on_disk, _) = storage::load_formulas();
        assert!(on_disk.is_empty());
    }

    #[test]
    fn step_clamps_at_both_ends() {
        assert_eq!(step(0, -1, 3), 0);
        assert_eq!(step(2, 1, 3), 2);
        assert_eq!(step(1, 1, 3), 2);
        assert_eq!(step(0, 1, 0), 0);
    }

    #[test]
    fn percent_accepts_comma_decimal_and_rejects_out_of_range() {
        assert_eq!(parse_percent("2,5"), Some(2.5));
        assert_eq!(parse_percent(" 12.75 "), Some(12.75));
        assert_eq!(parse_percent("120"), None);
        assert_eq!(parse_percent("-1"), None);
        assert_eq!(parse_percent("abc"), None);
    }

    #[test]
    fn intensity_rounds_and_bounds() {
        assert_eq!(parse_intensity("7"), Some(7));
        assert_eq!(parse_intensity("6,6"), Some(7));
        assert_eq!(parse_intensity("11"), None);
    }

    #[test]
    fn choice_field_cycles_both_ways() {
        let mut f = Field::choice(
            "Fascia",
            vec!["TESTA".into(), "CUORE".into(), "FONDO".into()],
            "TESTA".into(),
            "",
        );
        f.cycle(true);
        assert_eq!(f.value, "CUORE");
        f.cycle(false);
        assert_eq!(f.value, "TESTA");
        f.cycle(false);
        assert_eq!(f.value, "FONDO");
    }

    #[test]
    fn note_order_groups_by_tier_then_percent() {
        let mut formula = Formula::new("X".into(), String::new());
        formula.notes = vec![
            Note { material: "Muschio".into(), percent: 10.0, tier: Tier::Base },
            Note { material: "Limone".into(), percent: 3.0, tier: Tier::Top },
            Note { material: "Bergamotto".into(), percent: 8.0, tier: Tier::Top },
        ];
        let order = App::note_order(&formula);
        // testa (8, 3) poi fondo (10)
        assert_eq!(order, vec![2, 1, 0]);
    }
}
