# Country ed Example · Quali garanzie offre il salvataggio?

Analisi del 21 dicembre 2026 sul checkout `262-state-layout` a `27b761a`, con modifiche locali in corso per State. Proposta da discutere. Le conclusioni derivano dalla lettura del codice e dei test. I casi nuovi descritti sotto sono da eseguire.

**Raccomandazione.** Usare Country come riferimento per dichiarare campi scalari condivisi tra form e lista. In Example chiarire prima quali valori accetta il salvataggio diretto. Rimandare una nuova astrazione comune finché un secondo modello non mostra la stessa necessità.

## Una domanda per distinguere i due modelli

Se un chiamante costruisce l'input in Rust, chi applica le regole del form?

| Percorso | Country | Example |
| --- | --- | --- |
| Creazione e modifica HTTP | Il middleware prepara il codice ISO. Le regole ricevono l'ID corrente per l'unicità. | Le regole verificano anche le coppie di valori, come inizio e fine. Il salvataggio verifica i riferimenti nel database. |
| Modifica inline | Nome, ISO e IVA riusano le definizioni del form. I due flag usano la conversione booleana comune. | Solo `sort` è scrivibile. Una modifica dell'ordine deve lasciare intatti gli altri dati. |
| Chiamata diretta | Nessun chiamante applicativo diretto individuato per `create_record` o `update_record`. I metodi presuppongono un input preparato. | Il [seeder Dummy](../../database/seeders/dummy.rs#L318) chiama `Example::save_form` con un input costruito in Rust. Anche i test usano questo ingresso. |

Il percorso condiviso passa dalle [route](../../src/routes/admin/sections.rs#L44) al [gestore del form](../../src/http/handlers/admin/sections.rs#L23). Per le modifiche inline, [list_changes](../../src/http/handlers/admin/list_changes.rs#L27) controlla permessi, record e colonna prima di invocare la scrittura tipizzata. Condividere una regola di campo lascia separate queste autorizzazioni.

### Riferimento PHP

Nel checkout fratello `../eraCmsPhp`, `app/Models/Country.php` dichiara obbligatorietà, lunghezza e unicità di ISO. `app/Models/Example.php` rende obbligatoria la seconda relazione con Article. `AdminForm::initForm` legge la specifica. `AdminFormRequest` e `AdminListFieldRequest` usano `BuildsFieldSpecRules`. Il form salva modello, relazioni e traduzioni nella transazione di `AdminFormFieldsProcessor`. La lista scrive tramite `AjaxController::update`.

Rust conserva due scelte già documentate nella [parità PHP](../agents/php-parity.md). Il codice ISO viene salvato in maiuscolo (#208). La lista accetta solo le colonne esplicitamente scrivibili per il ruolo (#146).

## Country · Una decisione condivisa, due percorsi

Seguendo il valore `it` si vede dove risiede la **Depth** del modulo.

1. [fields.rs](../../src/models/country/fields.rs#L8) dichiara una volta `ISO_CODE`, con maiuscolo, lunghezza massima di tre caratteri e unicità che esclude il record corrente.
2. Nel form, [prepare_form](../../src/field_spec.rs#L495) trasforma il valore in `IT`. [CountryInput](../../src/models/country/input.rs#L38) passa l'ID corrente alle regole. [form.rs](../../src/models/country/form.rs#L13) estrae i valori necessari alla scrittura tipizzata.
3. Nella [lista](../../src/models/country/list.rs#L90) la stessa costante arriva a [TransformedText::parse](../../src/admin_fields.rs#L181), che trasforma prima di validare. Il resto del record rimane invariato.

Il **Leverage** si vede cambiando la regola ISO in un solo punto. La **Locality** si può verificare aggiungendo un altro campo scalare già supportato. A schema disponibile, il lavoro riguarda modello, campi, input, binding del form e, se presente, colonna locale. I gestori condivisi restano invariati.

**Limite dell'Interface.** In creazione e modifica si ripetono tre estrazioni. `ISO_CODE.field.require` verifica la presenza del valore e presuppone che il maiuscolo e l'unicità siano già stati gestiti. La ripetizione riguarda il collegamento ai campi del modello. Non giustifica da sola un nuovo modulo. Se emergerà un chiamante diretto, verificare prima che cosa debba garantire quell'ingresso.

Country resta un riferimento per le responsabilità. Per nuove dichiarazioni usare la sintassi corrente descritta in [Estendere le sezioni admin](../agents/admin-sections.md), anche dove Country usa ancora gli helper `add_*`.

## Example · Un ingresso usato anche fuori da HTTP

[Example::save_form](../../src/models/example/mod.rs#L77) protegge operazioni che devono restare coordinate. Gestisce ordinamento, traduzioni, relazioni, allegati e ritaglio. Eliminarlo senza sostituire questa responsabilità distribuirebbe il lavoro tra i chiamanti.

Il punto da chiarire è il **Seam** fra input costruito dal chiamante e scrittura. In Laravel Rust 0.4.0, `Validate::validate()` esegue le regole dichiarate sul tipo. Le regole aggiunte da `ValidatesRequest::rules` vengono applicate nel percorso della richiesta. La distinzione è descritta in `validation.md` del framework installato, nella sezione “Validating outside a request”.

- [ExampleInput::rules](../../src/models/example/input.rs#L146) include le [regole delle coppie](../../src/field_spec.rs#L665). [take_validated_texts](../../src/models/translated_text/mod.rs#L82) invoca anche `self.validate()`, che da solo non esegue quelle regole aggiuntive.
- Il salvataggio diretto converte le date singolarmente. Due date valide in ordine inverso distinguono la conversione di ciascuna data dalla validazione dell'intervallo. Analogamente, [parse_coordinate](../../src/models/coordinates.rs#L41) converte il numero senza verificare la coppia o i limiti geografici.
- L'obbligatorietà di `article_2_id` e il messaggio sono presenti sia in [fields.rs](../../src/models/example/fields.rs#L11) sia in [validate_articles](../../src/models/example/input.rs#L127). Rimuovere subito il secondo controllo lascerebbe scoperto il chiamante diretto. L'esistenza degli articoli va comunque ricontrollata nella transazione sotto lock.

Il seeder attuale fornisce coppie complete. Il rischio riguarda ciò che un chiamante può inviare. Nessuna evidenza di dati corrotti nel seeder.

### Prima verifica proposta

Costruire un Example valido con traduzioni, articolo e valori già salvati. Cambiare un solo dato per prova. Confrontare la richiesta HTTP con la chiamata diretta usando lo stesso stato iniziale.

| Caso | Risultato da verificare |
| --- | --- |
| Inizio successivo alla fine, oppure un solo estremo | Rifiuto e intervallo precedente intatto |
| Latitudine 91, oppure longitudine omessa con latitudine presente | Rifiuto e posizione precedente intatta |
| Secondo articolo assente o inesistente | Errore su `article_2_id`, record e pivot invariati |
| Entrambe le date omesse nel form | Conservare la cancellazione prevista dal form. La modifica inline di `sort` conserva invece le date |
| Ritaglio nuovo e fallimento della scrittura dipendente | Nessun nuovo allegato orfano. Se fallisce la pulizia dopo il commit, il nuovo ritaglio resta collegato |

Se i test confermano la differenza, riusare le regole dei campi prima delle scritture e della creazione del ritaglio. Mantenere nel percorso HTTP autorizzazione, protezione dei campi e messaggi aggregati. Evitare di rieseguire due volte le query di validazione. Centralizzare poi il vincolo di `article_2_id` preservando il controllo transazionale di esistenza.

## Interventi indipendenti

**Media.** [Article](../../src/models/article/mod.rs#L244) e [Example](../../src/models/example/mod.rs#L95) passano l'ID del proprietario in posizioni diverse. [Media](../../src/models/media/mod.rs#L361) conosce le colonne di entrambi. Qui esistono già due Adapter reali. Per [#236](https://github.com/marcoax/eraCmsRust/issues/236) il criterio di riuscita è che una terza sezione dichiari localmente i propri allegati mantenendo l'esclusività fra sezioni. Solo dopo rivalutare la collocazione del salvataggio indicata in [model-layout.md](../agents/model-layout.md).

**Lista dimostrativa.** [Example::list_page](../../src/models/example/list.rs#L91) carica tutti i titoli della lingua primaria per ogni pagina non vuota. La [pagina React](../../resources/js/pages/Admin/List.tsx#L135) li concatena e la [cella](../../resources/js/components/admin/list/cells.tsx#L159) li mostra. Isolare questa eccezione migliora la Locality. Limitare i titoli alla pagina corrente cambierebbe il risultato visibile e richiede una decisione separata.

## Evidenze da riutilizzare

- [Country](../../tests/countries.rs) copre creazione, riapertura, ISO maiuscolo, duplicati, IVA zero o assente, ruolo e modifica di una sola cella.
- [Example](../../tests/admin_examples.rs) copre rifiuti HTTP, traduzioni, omissioni, rollback e pulizia dopo commit. Aggiungere qui le prove dirette che mancano, passando dall'ingresso usato dal seeder.
- [Liste](../../tests/admin_lists.rs#L297) verifica la lingua primaria dei titoli dimostrativi.

**Prima decisione proposta per la specifica.** Garantire che chi invoca `Example::save_form` ottenga gli stessi controlli sui valori persistibili del form, anche fuori da HTTP. Conservare il percorso attuale di Country come confronto. La verifica iniziale può restare circoscritta a Example.
