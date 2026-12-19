# Piano di lavoro · Campi dichiarativi delle Admin Section

Bozze per la discussione del 19 dicembre 2026, prima della pubblicazione. Le sigle in questa pagina sono riferimenti locali. I numeri GitHub indicano issue esistenti. Dopo la pubblicazione usare le dipendenze su GitHub e sostituire le bozze con i riferimenti alle issue.

## Issue principale proposta · Dichiarare i campi una volta per modello

**Problema.** Oggi un modello può mostrare un campo che l'endpoint rifiuta. Per altri campi il form e la lista specificano due volte la stessa trasformazione. Il costo emerge ogni volta che una sezione riusa una funzionalità.

**Risultato atteso.** Applicare [ADR 0004](../adr/0004-model-field-specification.md) alle sezioni admin esistenti. Un modello dichiara chiavi e regole. Form, lista e upload le consumano senza interrogare il database per costruire la specifica. La [specifica](admin-fields.md) raccoglie le 21 decisioni e distingue comportamento attuale e obiettivo.

**Chiusura.** Dimostrare due usi reali per ciascuna capacità condivisa e documentare le eccezioni. Verificare anche la lista senza form, la colonna indipendente e il modello senza media. Confrontare con PHP, conservare le differenze approvate e aggiornare guida, skill e mappa. Escludere nuovi port, API pubbliche, crop, gallerie, nuovi formati e pulizia dei file orfani.

## Lavoro esistente da collegare

- [#149](https://github.com/marcoax/eraCmsRust/issues/149) e le sue nove sotto-issue sono chiuse. Conservare il lavoro su registrazione, form e inline. Questa proposta parte da quei risultati.
- [#158](https://github.com/marcoax/eraCmsRust/issues/158) resta la prima prova guidata. Inserire qui la minima specifica tipizzata per gli upload, senza una seconda implementazione generica preliminare. Iniziare dal test HTTP rosso della terza sezione. Verificare 404 per campo sconosciuto, accesso e CSRF, limiti esatti e appena superati, contenuto, cartella e collezione, assenza di scritture sui rifiuti. Conservare endpoint e limiti. Decisioni 1, 2 e 13.
- [#236](https://github.com/marcoax/eraCmsRust/issues/236) usa la stessa dichiarazione dal salvataggio dell'ID in poi. Verificare proprietà esclusiva, concorrenza, sostituzione, rimozione, rollback e cancellazione singola e multipla. Non condiziona la chiusura della #158. Socials viene dopo entrambe, separatamente.
- [#181](https://github.com/marcoax/eraCmsRust/issues/181) copre la verifica dei Field Kind in Example. Riutilizzarne il controllo per il catalogo. Non confonderla con il requisito sui titoli tradotti.

## Sotto-issue proposte

Ogni riga è una bozza autonoma. Le dipendenze sono proposte tecniche, non modifiche al tracker. Per ogni PR indicare cosa cambia al secondo uso e fornire i test del comportamento osservabile. Nessun obbligo di completare un ramo indipendente prima di iniziare gli altri.

| ID e titolo | Dipende da | Perimetro e prova di accettazione |
| --- | --- | --- |
| A · Portare Country e Role sulla specifica condivisa | #158 per riusare il nucleo | Estendere il builder a testo e numeri. Risolvere label con override e default di creazione. Verificare IVA, ISO maiuscolo prima dell'unicità, modifica del record corrente, omissione e null. Le stesse regole valgono per i writer autorizzati. Testare chiavi duplicate. Decisioni 1–4, 10, 16–18. |
| B · Separare popolamento e autorizzazione dei dati | A | Usare l'albero di Article e i ruoli di AdminUser. Risolvere una chiave senza caricare opzioni. In create ed edit verificare per utente controlli, valori, opzioni e anteprime. Un dato senza permesso di lettura deve essere assente anche dopo un errore. Verificare il rifiuto delle scritture dirette non consentite. Decisioni 5 e 11. |
| C · Comporre gruppi, righe e campi con più chiavi | A | Riusare il gruppo SEO e l'intervallo di Example. Verificare nomi personalizzati, collisioni, fine precedente all'inizio e due istanze indipendenti. Testare anche le coordinate. Controllare nel browser due celle da sei colonne, label ed errori inclusi, mobile a larghezza piena. Usare l'indirizzo PHP come caso di confronto senza introdurre Location. Decisioni 6, 7 e 12. |
| D · Derivare le traduzioni dal modello | A | Portare Domain e Tag mantenendo l'obbligatorietà diversa del titolo secondario. Verificare lingua principale del sito distinta dalla lingua admin, omissione, cancellazione e riapertura. Nessun upload multilingua implicito. Decisioni 8 e 9. |
| E · Richiedere il titolo di Example in ogni lingua | D | Cambiamento intenzionale rispetto ai test attuali. In create e update rifiutare titolo secondario omesso o vuoto su sito bilingue. Verificare errore localizzato, dati invariati, successo con entrambi i titoli e caso monolingua. Decisione 9. |
| F · Personalizzare i limiti dei media per campo | #158 | Esporre solo opzioni compatibili con il tipo. Due campi dello stesso tipo con formati e limiti diversi devono mostrare e applicare le stesse regole al client e al server. Verificare un limite superiore al default, uno inferiore e contenuti incompatibili. Lasciare invariati i default esistenti. Decisioni 14 e 15. |
| G · Rendere locali colonne, input e factory | A | Partire da Country e Newsletter. Conservare il registro centrale, gli import pubblici e i writer tipizzati. Verificare lista senza form, azioni e generazione dei dati. Aggiornare insieme AGENTS.md, guida, ADR 0003 per la collocazione e riferimenti della skill. Decisioni 18–20. |
| H · Condividere i filtri di stato dei query builder | Nessuna | In Article e Widget verificare attivi, inattivi, filtro assente e composizione con un filtro preesistente. Conservare ordinamento, regole di pubblicazione e comportamento locale di Role. Decisione 21. |
| I · Completare l'adozione nelle sezioni esistenti | Per sezione, solo le capacità usate | Confrontare le voci di `SECTIONS` con i casi già migrati. Separare le PR per modello o comportamento. Per i media attendere #236 prima di sostituire la gestione degli ID. Documentare eccezioni e diff del secondo uso. Rimuovere i percorsi duplicati solo dopo l'ultimo chiamante. Aggiornare la mappa e verificare la skill su una sezione ulteriore. |

## Ordine consigliato

Partire da #158 e verificare il costo della terza sezione prima di stabilizzare il builder. Dopo #158 possono procedere A, F e #236. B, C, D e G usano A. E segue D. H è indipendente. I raccoglie le migrazioni residue e si chiude con la verifica di tutte le sezioni, senza bloccare il rilascio delle singole funzionalità.

## Evidenze da allegare

Per ogni modifica eseguire le suite HTTP pertinenti. Mostrare richieste autorizzate e rifiutate, riapertura, dati riletti e assenza di effetti collaterali dopo un errore. Per modifiche grafiche aggiungere verifiche browser nei due layout. Riportare la revisione verificata, i test eseguiti e le lacune. Distinguere il comportamento attuale dalla [baseline storica](../agents/admin-http-baseline.md).
