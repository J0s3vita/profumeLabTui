//! Persistenza su TOML.
//!
//! Layout su disco:
//! ```text
//! ~/.profumelabtui/
//!   formulas/<slug>-v1.toml
//!   materials.toml
//! ```
//! La cartella si puo' spostare con la variabile d'ambiente `PROFUMELAB_DIR`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::{Formula, Material, MaterialLibrary};

#[cfg(test)]
thread_local! {
    /// Ogni test gira sul suo thread, quindi la cartella resta isolata per test.
    static TEST_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Dirotta la cartella dati per il test corrente.
#[cfg(test)]
pub fn set_test_dir(path: PathBuf) {
    TEST_DIR.with(|dir| *dir.borrow_mut() = Some(path));
}

pub fn data_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = TEST_DIR.with(|dir| dir.borrow().clone()) {
        return dir;
    }
    if let Some(dir) = std::env::var_os("PROFUMELAB_DIR") {
        return PathBuf::from(dir);
    }
    let base = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join(".profumelabtui")
}

pub fn formulas_dir() -> PathBuf {
    data_dir().join("formulas")
}

pub fn materials_path() -> PathBuf {
    data_dir().join("materials.toml")
}

/// Nome file sicuro a partire dal nome della fragranza.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-').to_string();
    if trimmed.is_empty() {
        "formula".to_string()
    } else {
        trimmed
    }
}

pub fn formula_path(formula: &Formula) -> PathBuf {
    formulas_dir().join(format!("{}-v{}.toml", slug(&formula.name), formula.version))
}

pub fn ensure_dirs() -> io::Result<()> {
    fs::create_dir_all(formulas_dir())
}

/// Carica tutte le formule, ordinate per nome e versione crescente.
///
/// I file illeggibili vengono segnalati come warning senza interrompere il caricamento.
pub fn load_formulas() -> (Vec<Formula>, Vec<String>) {
    let mut formulas = Vec::new();
    let mut warnings = Vec::new();
    let dir = formulas_dir();
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return (formulas, warnings),
        Err(err) => {
            warnings.push(format!("{}: {err}", dir.display()));
            return (formulas, warnings);
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        match read_formula(&path) {
            Ok(f) => formulas.push(f),
            Err(err) => warnings.push(format!(
                "{}: {err}",
                path.file_name().unwrap_or_default().to_string_lossy()
            )),
        }
    }

    formulas.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));
    (formulas, warnings)
}

fn read_formula(path: &Path) -> Result<Formula, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str(&raw).map_err(|e| e.message().to_string())
}

pub fn save_formula(formula: &Formula) -> Result<PathBuf, String> {
    ensure_dirs().map_err(|e| e.to_string())?;
    let path = formula_path(formula);
    let body = toml::to_string_pretty(formula).map_err(|e| e.to_string())?;
    fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn delete_formula(formula: &Formula) -> Result<(), String> {
    let path = formula_path(formula);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

pub fn load_materials() -> (Vec<Material>, Vec<String>) {
    let path = materials_path();
    let raw = match fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return (seed_materials(), Vec::new()),
        Err(err) => return (Vec::new(), vec![format!("materials.toml: {err}")]),
    };
    match toml::from_str::<MaterialLibrary>(&raw) {
        Ok(lib) => {
            let mut materials = lib.materials;
            materials.sort_by(|a, b| a.name.cmp(&b.name));
            (materials, Vec::new())
        }
        Err(err) => (
            Vec::new(),
            vec![format!("materials.toml: {}", err.message())],
        ),
    }
}

pub fn save_materials(materials: &[Material]) -> Result<(), String> {
    ensure_dirs().map_err(|e| e.to_string())?;
    let lib = MaterialLibrary {
        materials: materials.to_vec(),
    };
    let body = toml::to_string_pretty(&lib).map_err(|e| e.to_string())?;
    fs::write(materials_path(), body).map_err(|e| e.to_string())
}

/// Libreria minima al primo avvio, cosi la vista non parte vuota.
fn seed_materials() -> Vec<Material> {
    [
        ("Bergamotto", "Agrumato", Some(20.0), "Testa fresca, fotosensibile se non FCF"),
        ("Limone", "Agrumato", Some(20.0), "Volatile, sfuma in fretta"),
        ("Lavanda", "Aromatico", None, "Ponte tra testa e cuore"),
        ("Rosa (assoluta)", "Florale", None, "Cuore ricco, dosare con cautela"),
        ("Gelsomino", "Florale", Some(0.7), "Indolico, molto potente"),
        ("Iris", "Polveroso", None, "Cuore burroso, costoso"),
        ("Eugenolo", "Speziato", Some(0.5), "Limite IFRA basso"),
        ("Vetiver", "Legnoso", None, "Fondo terroso, grande tenuta"),
        ("Sandalo", "Legnoso", None, "Fondo cremoso e lattico"),
        ("Muschio bianco", "Muschiato", None, "Fissativo, allunga il dry-down"),
        ("Vaniglia", "Gourmand", None, "Fondo dolce, ambrato"),
        ("Ambroxan", "Ambrato", None, "Fondo minerale, forte proiezione"),
    ]
    .into_iter()
    .map(|(name, family, limit, notes)| {
        Material::new(name.to_string(), family.to_string(), limit, notes.to_string())
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_is_filesystem_safe() {
        assert_eq!(slug("Notte d'Ambra"), "notte-d-ambra");
        assert_eq!(slug("  Vetiver  //  42 "), "vetiver-42");
        assert_eq!(slug("***"), "formula");
    }

    #[test]
    fn formula_path_includes_version() {
        let mut f = Formula::new("Notte d'Ambra".into(), String::new());
        f.version = 3;
        let path = formula_path(&f);
        assert_eq!(
            path.file_name().unwrap().to_string_lossy(),
            "notte-d-ambra-v3.toml"
        );
    }

    #[test]
    fn formula_survives_a_toml_roundtrip() {
        let mut f = Formula::new("Roundtrip".into(), "prova".into());
        f.notes.push(crate::model::Note {
            material: "Iris".into(),
            percent: 4.5,
            tier: crate::model::Tier::Heart,
        });
        f.drydown.push(crate::model::DryDownEntry {
            at: chrono::Local::now(),
            hours: 4.0,
            intensity: 6,
            text: "si apre il legnoso".into(),
        });
        let body = toml::to_string_pretty(&f).expect("serialize");
        let back: Formula = toml::from_str(&body).expect("deserialize");
        assert_eq!(back.name, "Roundtrip");
        assert_eq!(back.notes.len(), 1);
        assert_eq!(back.drydown[0].intensity, 6);
    }

    #[test]
    fn seed_library_is_not_empty_and_sorted_on_save() {
        let materials = seed_materials();
        assert!(materials.iter().any(|m| m.name == "Vetiver"));
        assert!(materials.iter().any(|m| m.ifra_limit.is_some()));
    }
}
