//! Modello dati del laboratorio: formule -> note -> materie prime.
//!
//! Le note di una formula referenziano le materie prime per nome, cosi la
//! libreria ingredienti resta condivisa tra formule diverse.

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

/// Fascia della piramide olfattiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    Top,
    Heart,
    Base,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Top, Tier::Heart, Tier::Base];

    /// Etichetta italiana, usata nella piramide e nei form.
    pub fn label(self) -> &'static str {
        match self {
            Tier::Top => "TESTA",
            Tier::Heart => "CUORE",
            Tier::Base => "FONDO",
        }
    }

    /// Durata indicativa della fascia, mostrata a fianco della piramide.
    pub fn span(self) -> &'static str {
        match self {
            Tier::Top => "0-30 min",
            Tier::Heart => "30 min - 4 h",
            Tier::Base => "4 h +",
        }
    }

    pub fn from_label(s: &str) -> Tier {
        match s.to_ascii_uppercase().as_str() {
            "TESTA" | "TOP" => Tier::Top,
            "FONDO" | "BASE" => Tier::Base,
            _ => Tier::Heart,
        }
    }
}

/// Una nota della formula: quanta materia prima, in che fascia.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub material: String,
    pub percent: f32,
    pub tier: Tier,
}

/// Rilevazione di dry-down a un dato momento dopo l'applicazione.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryDownEntry {
    /// Quando e' stata registrata la rilevazione.
    pub at: DateTime<Local>,
    /// Ore trascorse dall'applicazione (0, 1, 4, 8...).
    pub hours: f32,
    /// Intensita' percepita, 0-10.
    pub intensity: u8,
    pub text: String,
}

/// Stato di bilanciamento delle percentuali.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Balance {
    /// Somma sotto il 100%: c'e' ancora spazio.
    Room,
    /// Somma esattamente (o quasi) al 100%.
    Full,
    /// Somma oltre il 100%: formula sbilanciata.
    Over,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Formula {
    pub name: String,
    #[serde(default = "one")]
    pub version: u32,
    pub created: DateTime<Local>,
    pub modified: DateTime<Local>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub drydown: Vec<DryDownEntry>,
}

fn one() -> u32 {
    1
}

impl Formula {
    pub fn new(name: String, description: String) -> Self {
        let now = Local::now();
        Self {
            name,
            version: 1,
            created: now,
            modified: now,
            description,
            notes: Vec::new(),
            drydown: Vec::new(),
        }
    }

    /// Nuova iterazione della stessa fragranza: stessa struttura, storico dry-down azzerato.
    pub fn next_version(&self) -> Self {
        let now = Local::now();
        Self {
            name: self.name.clone(),
            version: self.version + 1,
            created: now,
            modified: now,
            description: self.description.clone(),
            notes: self.notes.clone(),
            drydown: Vec::new(),
        }
    }

    pub fn touch(&mut self) {
        self.modified = Local::now();
    }

    pub fn title(&self) -> String {
        format!("{} v{}", self.name, self.version)
    }

    pub fn total_percent(&self) -> f32 {
        self.notes.iter().map(|n| n.percent).sum()
    }

    pub fn tier_percent(&self, tier: Tier) -> f32 {
        self.notes
            .iter()
            .filter(|n| n.tier == tier)
            .map(|n| n.percent)
            .sum()
    }

    /// Note di una fascia, dalla percentuale piu' alta alla piu' bassa.
    pub fn tier_notes(&self, tier: Tier) -> Vec<(usize, &Note)> {
        let mut v: Vec<(usize, &Note)> = self
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.tier == tier)
            .collect();
        v.sort_by(|a, b| b.1.percent.total_cmp(&a.1.percent));
        v
    }

    pub fn balance(&self) -> Balance {
        let total = self.total_percent();
        if total > 100.0 + f32::EPSILON {
            Balance::Over
        } else if total >= 99.95 {
            Balance::Full
        } else {
            Balance::Room
        }
    }

    /// Percentuale ancora disponibile prima di saturare la formula.
    pub fn headroom(&self) -> f32 {
        100.0 - self.total_percent()
    }

    /// Note che sforano il limite IFRA catalogato per la loro materia prima.
    pub fn ifra_alerts(&self, library: &[Material]) -> Vec<IfraAlert> {
        self.notes
            .iter()
            .filter_map(|note| {
                let material = library.iter().find(|m| m.name == note.material)?;
                let limit = material.ifra_limit?;
                (note.percent > limit).then(|| IfraAlert {
                    material: note.material.clone(),
                    percent: note.percent,
                    limit,
                })
            })
            .collect()
    }

    /// Note che non hanno una corrispondenza nella libreria materie prime.
    pub fn unknown_materials(&self, library: &[Material]) -> Vec<String> {
        let mut out: Vec<String> = self
            .notes
            .iter()
            .filter(|n| !library.iter().any(|m| m.name == n.material))
            .map(|n| n.material.clone())
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Curva del dry-down: coppie (ore, intensita') ordinate nel tempo.
    pub fn drydown_curve(&self) -> Vec<(f32, u8)> {
        let mut pts: Vec<(f32, u8)> = self.drydown.iter().map(|d| (d.hours, d.intensity)).collect();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        pts
    }
}

/// Materia prima riutilizzabile tra formule diverse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    #[serde(default)]
    pub family: String,
    /// Limite IFRA in percentuale sul prodotto finito, se noto.
    #[serde(default)]
    pub ifra_limit: Option<f32>,
    #[serde(default)]
    pub notes: String,
}

impl Material {
    pub fn new(name: String, family: String, ifra_limit: Option<f32>, notes: String) -> Self {
        Self {
            name,
            family,
            ifra_limit,
            notes,
        }
    }

    pub fn ifra_label(&self) -> String {
        match self.ifra_limit {
            Some(l) => format!("max {l:.2}%"),
            None => "n.d.".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct IfraAlert {
    pub material: String,
    pub percent: f32,
    pub limit: f32,
}

/// Contenitore serializzato per `materials.toml`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MaterialLibrary {
    #[serde(default, rename = "material")]
    pub materials: Vec<Material>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(material: &str, percent: f32, tier: Tier) -> Note {
        Note {
            material: material.to_string(),
            percent,
            tier,
        }
    }

    fn formula_with(notes: Vec<Note>) -> Formula {
        let mut f = Formula::new("Test".into(), String::new());
        f.notes = notes;
        f
    }

    #[test]
    fn balance_tracks_total() {
        let f = formula_with(vec![note("Bergamotto", 20.0, Tier::Top)]);
        assert_eq!(f.balance(), Balance::Room);
        assert_eq!(f.headroom(), 80.0);

        let f = formula_with(vec![note("Bergamotto", 100.0, Tier::Top)]);
        assert_eq!(f.balance(), Balance::Full);

        let f = formula_with(vec![
            note("Bergamotto", 60.0, Tier::Top),
            note("Muschio", 60.0, Tier::Base),
        ]);
        assert_eq!(f.balance(), Balance::Over);
    }

    #[test]
    fn tier_notes_sorted_desc_and_scoped() {
        let f = formula_with(vec![
            note("Limone", 5.0, Tier::Top),
            note("Bergamotto", 12.0, Tier::Top),
            note("Rosa", 8.0, Tier::Heart),
        ]);
        let top = f.tier_notes(Tier::Top);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].1.material, "Bergamotto");
        assert_eq!(f.tier_percent(Tier::Top), 17.0);
    }

    #[test]
    fn ifra_alert_only_above_limit() {
        let lib = vec![
            Material::new("Eugenolo".into(), "Speziato".into(), Some(0.5), String::new()),
            Material::new("Bergamotto".into(), "Agrumato".into(), Some(2.0), String::new()),
        ];
        let f = formula_with(vec![
            note("Eugenolo", 1.5, Tier::Heart),
            note("Bergamotto", 1.0, Tier::Top),
        ]);
        let alerts = f.ifra_alerts(&lib);
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].material, "Eugenolo");
    }

    #[test]
    fn next_version_keeps_notes_resets_log() {
        let mut f = formula_with(vec![note("Iris", 4.0, Tier::Heart)]);
        f.drydown.push(DryDownEntry {
            at: Local::now(),
            hours: 1.0,
            intensity: 7,
            text: "polveroso".into(),
        });
        let v2 = f.next_version();
        assert_eq!(v2.version, 2);
        assert_eq!(v2.notes.len(), 1);
        assert!(v2.drydown.is_empty());
    }

    #[test]
    fn drydown_curve_is_time_ordered() {
        let mut f = formula_with(vec![]);
        for h in [4.0, 0.0, 1.0] {
            f.drydown.push(DryDownEntry {
                at: Local::now(),
                hours: h,
                intensity: 5,
                text: String::new(),
            });
        }
        let curve = f.drydown_curve();
        assert_eq!(curve.iter().map(|p| p.0).collect::<Vec<_>>(), vec![0.0, 1.0, 4.0]);
    }
}
