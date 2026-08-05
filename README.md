# ProfumeLab TUI

Laboratorio di formule per fragranze nel terminale: piramide olfattiva ASCII,
validazione delle percentuali, libreria materie prime e tracking del dry-down.

```
╭ Formule (2) ───────────────────╮╭ Piramide olfattiva - Notte d'Ambra v1 ─────────────────────────╮
│· Notte d'Ambra v1              ││             ▲                Bergamotto   ▐▐▐▐▐▐▐▐▐··  12.00%  │
│   48.50%  6 note  26/07        ││            ╱░░╲              Limone       ▐▐▐········   4.00%  │
│· Notte d'Ambra v2              ││           ╱░░░░╲                                               │
│   54.50%  6 note  26/07        ││          ╱TESTA░╲                                              │
│                                ││         ╱░░░░░░░░╲                                             │
│                                ││        ╱▒▒▒▒▒▒▒▒▒▒╲          Iris         ▐▐▐▐▐······   6.00%  │
│                                ││       ╱▒▒▒▒▒▒▒▒▒▒▒▒╲         Gelsomino    ▐▐▐········   3.50% !│
│                                ││      ╱▒▒CUORE 9.5%▒▒╲                                          │
│                                ││    ╱▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╲                                        │
│                                ││   ╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲     Vetiver      ▐▐▐▐▐▐▐▐▐▐▐  14.00%  │
│                                ││  ╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲    Ambroxan     ▐▐▐▐▐▐▐····   9.00%  │
│                                ││ ╱▓▓▓▓▓▓FONDO 23.0%▓▓▓▓▓▓▓╲                                     │
│                                ││╱▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓╲                                    │
╰────────────────────────────────╯╰────────────────────────────────────────────────────────────────╯
```

## Installazione

```bash
cargo install --path .
```

Poi si lancia con:

```bash
profumelabtui
```

Per provarlo senza installare nulla:

```bash
cargo run
```

## Viste

| Tasto | Vista | Cosa fa |
|---|---|---|
| `1` | Formule | elenco formule, piramide olfattiva, validazione percentuali e IFRA |
| `2` | Materie prime | libreria ingredienti condivisa, con conteggio degli usi |
| `3` | Dry-down | grafico di evoluzione e log delle rilevazioni con timestamp |
| `4` | Confronto | due formule affiancate, con delta per fascia |
| `5` | Aiuto | tutti i tasti e i percorsi dei file |

## Tasti

**Globali** — `1`-`5` o `Tab` cambia vista · `t` cambia palette · `r` rigioca le
animazioni · `?` aiuto · `q` esce.

**Formule** — `←` `→` passa tra elenco e note · `↑` `↓` (o `j` `k`) scorre ·
`n` nuova formula · `a` aggiunge una nota · `e` modifica la formula o la nota
selezionata · `x` elimina (con conferma) · `V` salva una nuova versione.

**Materie prime** — `n` `e` `x` gestiscono la libreria · `a` (o `Invio`) porta
l'ingrediente selezionato nella formula corrente.

**Dry-down** — `a` registra una rilevazione · `x` la elimina · `[` `]` cambiano
formula.

**Confronto** — `←` `→` scelgono il lato attivo, `↑` `↓` la formula da mostrarci.

Nei form: `Tab` passa al campo successivo, `←` `→` scorrono le scelte fisse
(come la fascia), `Invio` conferma, `Esc` annulla. Le percentuali accettano la
virgola decimale (`12,5`).

## Validazione

- **Totale percentuale** — la barra in *Validazione* mostra la somma delle note.
  Oltre il 100% la formula e' marcata come sbilanciata e le barre pulsano.
- **Limiti IFRA** — se la materia prima ha un limite catalogato in libreria, le
  note che lo superano vengono marcate con `!` e riportate in chiaro.
- **Fuori catalogo** — le note che non corrispondono a nessuna materia prima
  della libreria vengono segnalate, senza bloccare nulla.

## File

Tutto viene salvato subito: non esiste un comando di salvataggio.

```
~/.profumelabtui/
  formulas/<nome>-v<n>.toml     una formula per file, una per versione
  materials.toml                libreria materie prime
```

`PROFUMELAB_DIR` sposta la cartella dati altrove; `profumelabtui --path` stampa
quella in uso. Al primo avvio la libreria parte con una dozzina di materie prime
di esempio, alcune con limite IFRA, per avere qualcosa su cui lavorare.

Una formula sul disco:

```toml
name = "Notte d'Ambra"
version = 1
created = "2026-07-26T15:31:02.745262+02:00"
modified = "2026-07-26T15:31:05.648889+02:00"
description = "prova di ambra e vetiver"

[[notes]]
material = "Bergamotto"
percent = 12.5
tier = "Top"

[[drydown]]
at = "2026-07-26T15:31:05.648859+02:00"
hours = 0.0
intensity = 7
text = "agrumi vivi"
```

## Sviluppo

```bash
cargo test
```

Le viste hanno test di render su `TestBackend`: per guardare a occhio
l'impaginazione di tutte le schermate,

```bash
cargo test dump_views -- --ignored --nocapture
```

Struttura del codice:

| File | Contenuto |
|---|---|
| `src/model.rs` | formula, note, materie prime, bilanciamento, alert IFRA |
| `src/storage.rs` | lettura e scrittura TOML, percorsi, libreria iniziale |
| `src/app.rs` | stato, form modali, gestione tasti, persistenza |
| `src/theme.rs` | palette Alchemist, Neon, Matrix |
| `src/ui/pyramid.rs` | piramide ASCII e animazione di costruzione |
| `src/ui/drydown.rs` | grafico di evoluzione tracciato progressivamente |
| `src/ui/*.rs` | le singole viste e la cornice comune |
