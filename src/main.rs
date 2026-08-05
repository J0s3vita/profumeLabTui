//! profumelabtui - laboratorio di formule per fragranze nel terminale.

mod app;
mod model;
mod storage;
mod theme;
mod ui;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEventKind};

use crate::app::App;

/// ~30 fps: abbastanza fluido per le animazioni, senza scaldare la CPU.
const FRAME: Duration = Duration::from_millis(33);

fn main() -> io::Result<()> {
    if let Some(arg) = std::env::args().nth(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                return Ok(());
            }
            "-V" | "--version" => {
                println!("profumelabtui {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--path" => {
                println!("{}", storage::data_dir().display());
                return Ok(());
            }
            other => {
                eprintln!("Argomento non riconosciuto: {other}\n");
                print_usage();
                std::process::exit(2);
            }
        }
    }

    if let Err(err) = storage::ensure_dirs() {
        eprintln!(
            "Impossibile preparare {}: {err}",
            storage::data_dir().display()
        );
        std::process::exit(1);
    }

    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn print_usage() {
    println!(
        "profumelabtui - catalogo e sviluppo di formule per fragranze\n\n\
         USO:\n    profumelabtui\n\n\
         OPZIONI:\n    \
         -h, --help       mostra questo messaggio\n    \
         -V, --version    mostra la versione\n    \
         --path           mostra la cartella dati\n\n\
         AMBIENTE:\n    \
         PROFUMELAB_DIR   cartella dati alternativa (default ~/.profumelabtui)"
    );
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut app = App::new();

    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, &app))?;

        // Il disegno riparte a ogni frame per far avanzare le animazioni,
        // ma nel frattempo gli eventi vengono consumati appena arrivano.
        let deadline = Instant::now() + FRAME;
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            if !event::poll(remaining)? {
                break;
            }
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
                Event::Resize(_, _) => break,
                _ => {}
            }
        }
    }

    Ok(())
}
