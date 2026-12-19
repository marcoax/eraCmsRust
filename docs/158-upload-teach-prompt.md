# Lezione #158 · Upload di immagini e documenti

[Issue #158](https://github.com/marcoax/eraCmsRust/issues/158) · [Ciclo di vita dei media #236](https://github.com/marcoax/eraCmsRust/issues/236)

Prima della lezione leggi [ADR 0004](adr/0004-model-field-specification.md) e la [specifica dei campi](architecture/admin-fields.md). La #158 prova la dichiarazione sul modello per i soli upload. Le altre decisioni si applicano nei rispettivi interventi.

## Prompt da copiare

```text
Affrontiamo la #158 in modalità teach HITL con TDD, in italiano.
Lavoriamo in eraCmsRust e seguiamo il metodo delle lezioni in
~/web/rust/rust-dojo/tech/eracms/. Procediamo un concetto alla volta.
Fammi una sola domanda o proponimi un solo esercizio per turno,
poi aspetta la mia risposta. Lasciami provare prima di mostrarmi la soluzione.

Partiamo da un caso concreto. Una terza Admin Section registrata dichiara
un campo immagine come Article. Il form mostra i limiti corretti, ma
la richiesta di upload riceve un 404. Dove si interrompe il percorso?

Prima della lezione
- Leggi la #158 e i commenti. Controlla lo stato di main, il branch attivo
  e le modifiche locali. Leggi la #236 per capire dove finisce la #158.
- Segui AGENTS.md, docs/agents/admin-sections.md, docs/agents/php-parity.md,
  la mappa docs/architecture/admin.html, le review pertinenti, ADR 0001
  e ADR 0004. Leggi il caso media in docs/architecture/admin-fields.md.
  Per le API usa la skill writing-laravel-rust-apps e i documenti della
  versione installata.
- Parti da PHP in ../eraCmsPhp. Confronta getFieldSpec() di Article,
  Example e Social, gli oggetti dei campi e MediaUploadConstraints.
  Segui un'immagine e un documento dal form fino al caricamento.
- In Rust confronta src/models/{article,example}/form.rs, src/admin_form/media.rs,
  il registro delle sezioni e src/http/handlers/admin/media.rs. Individua
  quali decisioni sono già condivise e dove si ripete la mappatura del campo.

Obiettivo della lezione
Dichiarare ogni campo una volta nella sezione. Il form, la validazione
del file e la destinazione devono usare quella dichiarazione. Riutilizza
UploadField e UploadLimits. Per aggiungere una sezione devono bastare
dichiarazioni locali, eventuali binding tipizzati, traduzioni e test.

Quando passiamo al codice
1. Parti dai test HTTP in tests/admin_article_media.rs e dalla sezione
   di prova in tests/admin_registry.rs. Proponimi un test per una terza
   sezione registrata con il solo campo immagine. Usa un utente autorizzato,
   CSRF valido e un file valido. Verifichiamo che il test fallisca proprio
   per il 404 nella risoluzione del campo prima di cambiare la produzione.
2. Facciamo passare il test con il minimo cambiamento. Poi eliminiamo
   la duplicazione in Article ed Example e controlliamo il diff necessario
   per aggiungere la terza sezione.
3. Verifichiamo i criteri della #158. Copriamo limiti esatti e appena
   superati, contenuti incompatibili, permessi, campi e sezioni sconosciuti.
   Controlliamo cartella e collezione scelte dal server e l'assenza di
   nuovi file o righe media quando la richiesta viene rifiutata.

Mantieni endpoint, formati e limiti attuali. Lascia alla #236 i controlli
di appartenenza degli ID al salvataggio, la sostituzione e la cancellazione.
Il crop resta invariato. Useremo Socials dopo entrambe le issue.

Nel primo turno mostrami solo una breve mappa del percorso PHP e Rust
e fammi la prima domanda sul 404. Fermati prima di scrivere codice o test.
```
