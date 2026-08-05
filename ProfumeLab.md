# Perfume Formula Lab TUI — Project Spec

> Strumento da terminale per catalogare e sviluppare formule di fragranze, con visualizzazione a piramide olfattiva e tracking del dry-down nel tempo.

---

## Concept

Un TUI pensato per chi crea fragranze artigianalmente con un look alchemico e cyberpunk: cataloga note (testa/cuore/fondo), percentuali, materie prime, e permette di visualizzare la struttura della formula come piramide ASCII, oltre a tracciare l'evoluzione olfattiva nel tempo.


## Comando di lancio
 profumelabtui

## Stack consigliato

- **Rust** + `ratatui` + `crossterm` (coerenza con SYNTUI).
- Formule salvate in `TOML`: nome fragranza, note per categoria, percentuali, materie prime, note di test.
- `serde` per serializzazione, `chrono` per timestamp delle sessioni di test/dry-down.

## Feature — Priorità Alta

- [ ] **Gestione formule**: creare, salvare, caricare formule con nome, note di testa/cuore/fondo e relative percentuali.
- [ ] **Piramide olfattiva visuale**: rappresentazione ASCII a piramide con le tre fasce (testa/cuore/fondo) e le note elencate per fascia, con percentuale a fianco.
- [ ] **Calcolo percentuale totale**: validazione automatica che la somma delle percentuali non superi il 100%, con warning visivo se sbilanciata.
- [ ] **Libreria materie prime**: catalogo riutilizzabile di ingredienti (nome, famiglia olfattiva, note IFRA se note) da riusare tra formule diverse.
- [ ] **Note di test/dry-down**: log testuale con timestamp per registrare come evolve la fragranza a intervalli (0h, 1h, 4h, 8h+).

## Feature — Priorità Media

- [ ] **Grafico evoluzione dry-down**: barra/grafico ASCII che mostra intensità percepita nel tempo basata sulle note di test registrate.
- [ ] **Confronto formule**: vista affiancata di due formule per confrontare struttura e percentuali.
- [ ] **Versionamento formula**: possibilità di salvare iterazioni successive della stessa fragranza (v1, v2, v3) mantenendo lo storico.
- [ ] **Alert limiti IFRA**: warning se una materia prima supera soglie di sicurezza note, se catalogate nella libreria ingredienti.

## Estetica Cyberpunk & Animazioni

- [ ] **Piramide animata**: le tre fasce della piramide si "costruiscono" dal basso verso l'alto quando si apre una formula, con breve effetto luminoso.
- [ ] **Barre percentuale pulsanti**: le barre che rappresentano le percentuali delle note pulsano leggermente quando la formula è sbilanciata (>100%).
- [ ] **Grafico dry-down animato**: la curva di evoluzione si disegna progressivamente da sinistra a destra quando si apre la vista, invece di apparire già completa.
- [ ] **Palette tematica**: variante colore dedicata "Alchemist" (ambra/oro su nero) oltre ai temi cyberpunk classici, per richiamare l'estetica da laboratorio/profumeria invece che puro hacking.

## Roadmap

| Fase | Focus |
|---|---|
| 1 | Gestione formule base + piramide olfattiva |
| 2 | Libreria materie prime + note di test/dry-down |
| 3 | Grafico evoluzione + animazioni piramide |
| 4 | Confronto formule + versionamento |

## Note tecniche

- Il modello dati (formula → note → materia prima) va progettato con relazioni chiare fin dall'inizio, per supportare in futuro la libreria ingredienti condivisa tra formule diverse.
- Data la natura molto specifica del dominio (profumeria), non esistono librerie Rust dedicate: la logica di calcolo percentuali/piramide sarà interamente custom, ma resta semplice da implementare.
