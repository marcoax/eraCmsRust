# Dizionario dei campi admin · PHP e Rust

Analisi del codice di eraCms PHP `d14dcde` ed eraCmsRust `4de3df7`. La [mappa admin](admin.html) descrive il sistema attuale. La [proposta](#proposta) qui sotto è da verificare con test HTTP. Nessuna nuova API è richiesta per usare questa guida.

La decisione è registrata in [ADR 0004](../adr/0004-model-field-specification.md). Il [piano di lavoro](admin-fields-plan.md) distingue le bozze dalle issue già aperte.

## Come leggere un campo

Parti dalla chiave nel modello. Segui separatamente **cosa dichiara**, **quali dati servono per mostrarlo** e **quali operazioni accetta il server**. Lo stesso controllo grafico può avere regole di scrittura diverse. Per esempio, un albero di selezione e una select semplice condividono un componente React.

| Domanda | PHP, percorsi sotto `app/eraCms/` | Rust e React |
| --- | --- | --- |
| Quali nomi riconosce il sistema? | `Admin/Dictionary/{FormInputType,FormComponentType,MediaType}.php` | [FieldKind](../../src/admin_form/fields.rs), [tipi TypeScript](../../resources/js/components/admin/form/types.ts) |
| Chi compone la dichiarazione? | `app/Models/*::getFieldSpec()` usa `Admin/Decorators/DataTypeFactory.php`. `add` converte oggetti o array e indicizza per chiave. `addValidation` integra le regole. `get` restituisce la specifica. | [AdminForm](../../src/admin_form/mod.rs) e i `form.rs` dei modelli compongono i campi già popolati. [admin_fields.rs](../../src/admin_fields.rs) contiene regole riutilizzabili. |
| Dove sono i valori predefiniti? | `Tools/ValueObject/Form/`, metodi di fabbrica come `RelationObject::tree`, gruppi come `HasSeoFields::getSeoAdminFields` | Costruttori di `FormField`, definizioni tipizzate, input del modello e `extra_values`. Verificare anche il valore mostrato in creazione. |
| Chi popola e disegna? | `Admin/Helpers/AdminFormResolverComponentTrait.php` risolve decorator, select di relazione o vista. Gestisce anche campi nascosti e select statiche. | [sections.rs](../../src/http/handlers/admin/sections.rs) chiama `S::fields` e `shown`. [FIELD_KINDS](../../resources/js/components/admin/form/AdminForm.tsx) associa ciascun tipo al controllo React. |
| Chi decide cosa salvare? | Richiesta, processori del form e modello. Per i file distinguere controller AJAX e `Admin/FormProcessing/AdminMediaProcessor.php`. | Input tipizzato, validazione, `create_record` e `update_record`. Il caricamento del file ha una richiesta propria. |
| Cosa succede nella lista? | `Admin/Dictionary/{ListFieldType,SearchFieldType}.php`, configurazione della lista e `AdminListFieldRequest` | [ColumnKind](../../src/admin_list/columns.rs), [FilterKind](../../src/admin_list/filters.rs), colonna e writer esplicito in [admin_list.rs](../../src/config/admin_list.rs). Vedi [ADR 0003](../adr/0003-admin-inline-edits.md). |

Il dizionario PHP da solo non descrive l'intero form. Per esempio, `GeoMap` usa il tipo generico `COMPONENT`, mentre `image` e `doc` condividono `MEDIA`. Per trovare le differenze occorre leggere anche l'oggetto, le opzioni locali e il percorso effettivamente scelto dal resolver.

Per una relazione consultare anche `Admin/Dictionary/RelationDictionary.php` e le opzioni effettive di `RelationObject`. I nomi di relazione, le chiavi del modello e i tipi di controllo hanno ruoli diversi. Per i media, se la specifica PHP non contiene regole, `getRules` ricorre a `mixedRules` dopo aver verificato il campo. Conservare i limiti specifici di Rust.

## Inventario dei Field Kind

Le 30 varianti Rust sono raggruppate per comportamento. La colonna PHP indica dove cercare un caso di confronto. Una corrispondenza visiva non certifica la parità del salvataggio.

| Famiglia | Varianti Rust | Riferimenti PHP e verifica |
| --- | --- | --- |
| Testo | `Input`, `Email`, `Textarea`, `ReadOnly` | `InputObject`, `EmailObject`, `TextAreaObject`, `ReadOnlyObject`. Distinguere obbligatorietà, sola lettura e scrittura diretta. |
| Azioni sul testo | `CopyableInput`, `ClearableInput`, `CodeGenerator` | `VueObject` e nome del componente in Example e Article, `CodeGeneratorObject`. Controllare il valore inviato dopo la cancellazione. |
| Password | `Password`, `PasswordGenerator` | `PasswordObject`, `PasswordGeneratorObjectObject`. Verificare cosa torna in modifica e cosa succede se si omette il campo. |
| Contenuto | `RichText`, `CountedText`, `Link`, `Colour` | `WysiwygObject`, decorator SEO, `LinkObject`, `ColorPickerObject`. Distinguere un contatore consigliato da un limite bloccante. |
| Numeri | `Integer`, `Decimal` | `SortObject`, `NumberObject`. Verificare conversione, intervallo e passo. |
| Booleani | `Checkbox`, `Switch` | `CheckBoxObject` e vista `switch`. Verificare false, valore assente e default. |
| Scelte | `Select`, `TextSelect`, `MultipleSelect`, `SearchableSelect` | `SelectObject`, `RelationObject` e opzioni locali. Verificare tipo della chiave, cardinalità e opzioni consentite all'utente. |
| Relazioni | `ParentTree`, `RelationCheckboxes` | `RelationTreeComponent`, `RelationCheckBoxesComponent`. Verificare nodi esclusi e sincronizzazione dei valori. |
| Data e ora | `Date`, `DateRange`, `Time` | `DatePickerObject`, `DateRangeObject`, `TimePickerObject`. L'intervallo coinvolge due chiavi. |
| Mappa | `Coordinates` | `GeoMap`. Verificare latitudine e longitudine insieme, compreso lo svuotamento. |
| File | `ImageUpload`, `DocumentUpload`, `ImageCrop` | `MediaUploadObject`, `MediaDocUploadObject`, `ImageCropperObject`. Il ritaglio segue il salvataggio del form. |

**Casi da verificare separatamente.** `FileManagerObject`, `JsonTextAreaObject` e `HiddenObject` non hanno varianti Rust omonime. Un controllo nascosto può riguardare la composizione del form. Un file manager può selezionare un file esistente. Prima di proporre un nuovo tipo verificare il caso d'uso. In Example PHP convivono `image` per l'upload e `image_media_id` per il file manager. In Rust `image_media_id` identifica l'immagine caricata secondo [ADR 0001](../adr/0001-one-media-record-for-every-upload.md).

## Tre percorsi verificati nel codice

### Relazione parent_id di Article

PHP registra modello, chiave e ordinamento con `RelationObject::tree`. Il resolver traduce `relation_tree` in `RelationTreeComponent`. Solo durante `render` il decorator usa `AdminFormRelation::getRelation` per eseguire la query e `AdminTree` per ordinare i nodi.

In [Article::fields](../../src/models/article/form.rs), `Article::tree_nodes().await?` precede la costruzione del campo. Usare questo metodo per trovare un upload farebbe caricare anche l'albero. L'handler di upload risolve il campo dalla `FieldSpec` del modello, che non esegue query di popolamento.

### IVA di Country

PHP dichiara `vat` con `NumberObject(required: true)`. In Rust [country::VAT](../../src/models/country/mod.rs) alimenta [FieldSpec::form_fields](../../src/field_spec.rs), le regole dell'input e il writer della colonna. È un precedente da riusare. La sezione decide separatamente se consentire la modifica inline.

### Immagini e documenti

PHP costruisce l'intera specifica anche per un upload. `AjaxBaseMediaController::resolveSectionModel` chiama `getFieldSpec()` e `getRules` seleziona la chiave e verifica il tipo servito. `MediaDocUploadObject` specializza `MediaUploadObject` con `MediaType::Doc`. `MediaUploadConstraints` fornisce i limiti. Social usa invece `MediaFileUploadObject`, tipo `FILEUPLOAD`, cartella `social`. Verificare quel percorso prima di migrare Socials.

In Rust [Article](../../src/models/article/fields.rs) ed [Example](../../src/models/example/fields.rs) dichiarano i propri upload una volta in `fields.rs` con [FieldSpec](../../src/field_spec.rs), esposto da `AdminSection::field_spec` e conservato in `SectionRoutes`. [media_upload](../../src/admin_form/media.rs) e l'handler condiviso risolvono i limiti e la destinazione da quella dichiarazione tramite [UploadField](../../src/models/media/mod.rs). Il form ripete ancora la chiave in `FormField::new`. Le chiavi duplicate sono rifiutate.

1. Il form prepara URL, limiti e file esistente leggendo la `FieldSpec` della sezione. React usa `MediaUploadField` per entrambi i tipi.
2. Su `POST /media/{section}/{field}` il [gestore](../../src/http/handlers/admin/media.rs) consulta `Sections::find` per autorizzare, rifiuta con 404 una sezione senza form e risolve il campo dalla `field_spec` del registro, senza rami sui modelli.
3. Una terza sezione registrata dichiara la propria `FieldSpec` in locale e riusa lo stesso gestore: è verificato in `tests/admin_registry.rs` e `tests/admin_article_media.rs` per la [#158](https://github.com/marcoax/eraCmsRust/issues/158).

## Proposta

Una sezione dichiara ogni chiave insieme alla sua configurazione una sola volta. Il dizionario documenta i tipi disponibili. La dichiarazione locale stabilisce quali campi esistono davvero per quella sezione.

    FieldSpec del modello
        ├── lista → colonne dichiarate → eventuale scrittura inline autorizzata
        ├── apertura form → dati del record e dell'utente → FormField → React
        └── upload autorizzato → ricerca per chiave → UploadField → regole e storage

- **Definizione.** Rendere consultabili chiave, tipo e vincoli senza eseguire query di popolamento. Per due immagini come cover e thumbnail la chiave distingue le due dichiarazioni. Rifiutare chiavi ambigue. Evitare una seconda lista manuale dei media.
- **Accesso dal registro.** Il registro della sezione conserva l’accesso tipizzato alla specifica del modello anche quando la sezione offre solo la lista. Il gestore risolve il campo nella sezione autorizzata. Una sezione senza form o senza quel campo non espone l'upload. Evitare combinazioni di costruttori per media, SEO e traduzioni.
- **Popolamento.** Conservare `FormField` e `FieldKind` come formato verso React. Risolvere opzioni e anteprime quando si apre il form. Mantenere il contesto dell'utente, come per i ruoli assegnabili in [AdminUser](../../src/models/admin_user/form.rs). Una regola di accesso dipendente dal record va verificata anche sulla richiesta diretta. Non dedurre permessi dalla visibilità.
- **Scrittura.** Conservare binding verificati dal compilatore e regole condivise. Il client non sceglie cartella, collezione o limiti. Riutilizzare [UploadField](../../src/models/media/mod.rs) e [UploadLimits](../../src/config/media.rs). Nessun accesso dinamico alle colonne.
- **Estensione progressiva.** Provare la separazione sui media prima di generalizzarla. Il criterio è poter aggiungere una sezione senza modificare il gestore, altre sezioni o il dizionario di tipi esistenti.

### Decisioni concordate per la specifica

Queste decisioni descrivono il risultato atteso. Gli esempi di sintassi sono illustrativi.

1. Il modello dichiara i campi una sola volta in `field_spec()`, metodo sincrono indipendente dal record, da `AdminForm` e da `AdminList`. Il popolamento mantiene il contesto del record e dell'utente.
2. Un builder fluente `FieldSpec::new().add(...)` compone i campi in ordine e permette la ricerca per chiave.
3. Il nome del campo determina la chiave di traduzione, per esempio `menu_title` diventa `field.menuTitle`. Il modello può specificare una label diversa.
4. Ogni tipologia offre validazioni predefinite personalizzabili. Creazione, modifica e scrittura inline autorizzata riusano le stesse regole applicabili. Le eccezioni di dominio restano esplicite.
5. Il dizionario delle relazioni raccoglie definizioni riutilizzabili e carica le opzioni solo al popolamento.
6. I gruppi riutilizzabili, per esempio `.group(Fields::seo)`, includono campi con regole e layout propri.
7. Un campo composto coordina più chiavi, anche con regole incrociate. Supporta nomi predefiniti, prefissi per più istanze e nomi personalizzati per singola chiave. Il binding verso il modello resta tipizzato.
8. Il modello dichiara una sola volta gli attributi traducibili, come `$translatedAttributes` in PHP. La specifica del form ricava `per_locale` da questa dichiarazione. Nome e rappresentazione Rust dell'elenco restano da definire.
9. Separare traducibilità e obbligatorietà. Per un attributo traducibile, `required()` richiede il valore nella lingua principale del sito e `required_in_each_locale()` lo richiede in ogni lingua configurata. La stessa scelta deve guidare form e validazione server.
10. Il dizionario può definire un valore iniziale per tipologia. In creazione la dichiarazione locale del campo può sostituirlo con `.default(...)`. In modifica prevale il valore salvato, anche quando è `false`, `0`, una stringa vuota o `null`.
11. La dichiarazione del campo stabilisce la visibilità in creazione e modifica e può condizionarla ai permessi dell'utente. Senza permesso di lettura il server omette il campo e il suo valore dalla risposta. Il server verifica autonomamente ogni scrittura.
12. Il builder raggruppa i campi con `.row([...])`. Su desktop `.span(n)` assegna n colonne all’intera cella, inclusi etichetta, controllo, suggerimenti ed errori. Senza `.span()` e su mobile ogni cella occupa tutte le 12 colonne. Sono disponibili opzioni per placeholder, testo di aiuto, lunghezza massima e classi CSS.
13. Per gli upload ordinari il tipo di campo determina la collezione e la chiave della sezione determina la cartella predefinita. Il modello può indicare una cartella diversa sul singolo campo con `.folder(...)`. Solo il server decide la destinazione.
14. Ogni campo di upload può personalizzare i formati ammessi, il peso massimo in KiB e, per le immagini, il lato massimo in pixel. I valori omessi provengono dai limiti del tipo. La stessa configurazione effettiva alimenta il form e la validazione server.
15. I valori globali di peso e dimensioni sono predefiniti. Il modello può aumentarli o ridurli per campo. I limiti infrastrutturali restano indipendenti e prevalgono sulla configurazione applicativa.
16. La dichiarazione del campo può aggiungere regole personalizzate tipizzate e riutilizzabili tramite `.rule(...)`. Queste si sommano alle regole del tipo. La stessa definizione si applica in creazione, modifica e scrittura inline autorizzata, dove il contesto lo consente.
17. Dichiarare le trasformazioni una sola volta sul campo. Applicarle nell'ordine dichiarato prima della validazione in creazione, modifica e scrittura inline autorizzata. Salvare il valore trasformato che ha superato la validazione.
18. Form, lista e upload consultano lo stesso `FieldSpec` del modello. Una colonna associata a un campo ne eredita la label predefinita e la rappresentazione compatibile. Le scritture autorizzate riusano conversioni e regole. La lista decide quali colonne mostrare, ordine, filtri, ordinamento e modificabilità.
19. Organizzare le dichiarazioni nella directory del modello. Mantenere `mod.rs` essenziale e spostare la factory in `factory.rs`. Centralizzare il registro delle sezioni e la relativa configurazione.
20. Raccogliere in `input.rs` le strutture di input del modello, le conversioni e la validazione della richiesta. Richiamare le regole di `fields.rs` senza duplicarle. Una sezione priva di input non richiede questo file.
21. Aggiungere `builder.rs` quando il modello estende il query builder con operazioni di dominio componibili. Riutilizzare il builder comune e tenere le estensioni specifiche accanto al modello.

### Organizzazione del modello

Struttura prevista per una sezione completa come Article, resa obbligatoria da [Model layout](../agents/model-layout.md) (#260), che prevale su questa tabella. Aggiungere i file solo quando servono. Mantenere i moduli specifici già presenti, come `placeholder_content.rs`.

| File sotto `src/models/article/` | Responsabilità |
| --- | --- |
| `mod.rs` | Modello, relazioni, comportamento di dominio, dichiarazione dei moduli ed eventuali esportazioni pubbliche. |
| `builder.rs` | Estensioni tipizzate delle query del modello, quando necessarie. |
| `fields.rs` | Specifica dei campi, vincoli e trasformazioni condivise dalla sezione. |
| `input.rs` | `ArticleInput`, conversione dal record e applicazione delle regole della richiesta con il contesto dell'operazione. |
| `form.rs` | Composizione del form, popolamento e salvataggio con binding tipizzati. |
| `list.rs` | Colonne, filtri, ordinamento e modifiche inline abilitate. |
| `translation.rs` | Codice della traduzione quando supera `mod.rs`. Gli attributi traducibili (`translated_fields!`) restano dichiarati in `mod.rs`, come `$translatedAttributes` in PHP. |
| `factory.rs` | Factory, valori generati e configurazioni dei dati di prova. |

Country e Newsletter seguono questa struttura dalla #260, Example, Role e State dalla #262: colonne nel proprio `list.rs`, factory in `factory.rs`, input in `input.rs` per Country, Example, Role e State. Il contenuto e l’ordine di ogni file e i passi della migrazione sono in [Model layout](../agents/model-layout.md). [AGENTS.md](../../AGENTS.md) e la skill `eracms-rust-admin-module` rimandano a [Model layout](../agents/model-layout.md). Le altre sezioni, Article compresa, migrano nella #262, una PR per modello, preservando import pubblici e valori della factory.

### Query condivise e specifiche del modello

In PHP `ArticleBuilder` e `AdminUserBuilder` estendono `EraCmsBuilder`. In Rust [RoleBuilder](../../src/models/role/builder.rs) è un trait di estensione implementato per `laravel::db::Builder<Role>`. Il metodo `assignable_by` restituisce il builder e permette di concatenare altre condizioni. Il [form di AdminUser](../../src/models/admin_user/form.rs) e la [validazione dei ruoli](../../src/models/admin_user/mod.rs) usano lo stesso criterio per escludere il ruolo `su` quando chi opera non è superuser.

Seguire questo esempio per le query di dominio. Lasciare in `list.rs` la scelta dei filtri e dell'ordinamento della lista. Se più modelli condividono la stessa operazione, valutarne l'estrazione in un trait comune con i vincoli di tipo necessari. Il builder delle query è distinto dal builder che compone `FieldSpec`.

#### Operazioni comuni del query builder

La decisione 21 comprende operazioni condivise come `active()`. Proposta di contratto per i modelli con una colonna booleana `is_active` non nulla. I nomi sono indicativi. Il tipo del modello deve garantire che la colonna esista. Applicare le condizioni alla query ricevuta, conservando i filtri precedenti e senza eseguire la query.

| Operazione | Comportamento e limiti |
| --- | --- |
| `status(bool)` | Filtra sulla colonna tipizzata. [Article](../../src/models/article/list.rs) e [Widget](../../src/models/widget/list.rs) convertono entrambi il filtro admin in un booleano. Se manca il filtro, mostrare entrambi gli stati. |
| `active()`, `inactive()` | Specializzazioni per vero e falso. In PHP `EraCmsBuilder::inactive()` comprende anche NULL. Per una futura colonna nullable decidere esplicitamente come trattarlo e raggruppare le alternative sotto i vincoli già applicati. |
| `published()` | Responsabilità del modello. In PHP `NewsBuilder` richiede anche data raggiunta e contenuto tradotto. In Rust [Article](../../src/models/article/mod.rs) carica la traduzione con `published()` e vincola la lingua in `published_texts(locale)`. Conservare queste differenze. |
| Ordinamento | In PHP `sorted()` applica anche la pubblicazione e `listed()` filtra gli attivi. Evitare entrambi come ordinamento generico delle liste admin. [ordered](../../src/http/handlers/admin/lists.rs) aggiunge già la chiave primaria per sciogliere le parità. |

[AdminUser::active](../../src/models/admin_user/mod.rs) oggi parte da una nuova query. Un metodo di estensione chiamato su una query già filtrata deve mantenerne il perimetro. [RoleBuilder](../../src/models/role/builder.rs) resta locale perché la possibilità di assegnare un ruolo dipende dall'operatore.

**Prova di riuso.** In Article e Widget predisporre record attivi e inattivi dentro e fuori da una selezione iniziale. Verificare che ogni filtro di stato restituisca solo i record corrispondenti della selezione, che senza filtro siano visibili entrambi gli stati e che cambiare l'ordine non cambi l'insieme dei risultati. Nessun filtro implicito di pubblicazione nelle liste admin.

### Dal campo alla colonna

La lista seleziona esplicitamente le colonne. Un campo presente nella specifica non compare automaticamente nella lista. Se manca una rappresentazione compatibile, la sezione dichiara come mostrare il valore. Le colonne calcolate o di relazione possono esistere senza un campo corrispondente. Non occorre popolare il form per costruire la lista.

Verificare tre casi in [admin_list.rs](../../src/config/admin_list.rs).

- **Country.** Per `iso_code` e `vat` form e lista applicano le stesse regole. La modifica inline richiede ancora un binding tipizzato esplicito, una colonna scrivibile e i permessi previsti da ADR 0003.
- **Setting.** `domain`, `key`, `value` e `description` sono dichiarati una volta in `FieldSpec`: form e regole li usano tutti, i writer inline di `domain`, `value` e `description` riusano le stesse costanti. `key` resta in sola lettura in lista, come in PHP. `value` resta facoltativo, diversamente da PHP, come prima della migrazione. Le etichette `list.keyRequired` e `list.keyTaken` sostituiscono i messaggi predefiniti del framework per `key`.
- **Newsletter.** La lista resta utilizzabile senza implementare `AdminForm`. La presenza di una specifica non abilita rotte di creazione, modifica o upload.
- **Article.** La colonna `image` può mostrare una miniatura in sola lettura anche se il campo di upload si chiama `image_media_id`. Rifiutare la scrittura inline diretta.

### Trasformazioni

[country::ISO_CODE](../../src/models/country/mod.rs) dichiara `.uppercase()` una volta. La [specifica](../../src/models/country/form.rs) registra il campo con `add_transformed_text`. Il [middleware del form](../../src/routes/admin/sections.rs) applica la conversione prima della validazione di POST e PUT. Il [writer autorizzato](../../src/config/admin_list.rs) usa la stessa definizione per PATCH. Le altre trasformazioni standard restano da introdurre quando necessarie.

Verificare che `it` venga salvato come `IT`. Se un altro record usa già `IT`, inviare `it` deve fallire per unicità in tutti i percorsi abilitati. In modifica il record corrente può conservare il proprio codice. Verificare sempre il valore riletto dal database.

### Regole personalizzate

In [Example](../../src/models/example/mod.rs) la data finale combina `FormDate` e `OnOrAfterDate("date_start")`. Mantenere sia il controllo del formato sia il confronto tra date. Per un campo composto con nomi personalizzati, il confronto deve usare la chiave iniziale effettiva.

Per l'unicità seguire [rules_for(current_id)](../../src/admin_fields.rs). Il modello indica la colonna tipizzata. Il server ricava dal record in modifica l'ID da escludere. Verificare che conservare il proprio valore sia consentito e che il valore di un altro record sia rifiutato, anche in modifica inline quando abilitata.

### Tipo di media e limiti per campo

Per gli upload ordinari il costruttore del campo fissa il tipo esplicito, `MediaType::Image` oppure `MediaType::Document`. Form, validazione e salvataggio leggono il tipo dalla stessa dichiarazione. Il limite `max_dimension` indica soltanto la misura massima del lato di un'immagine. Esporre `.max_dimension()` solo sul builder delle immagini, così il compilatore rifiuta la chiamata su un documento. Il solo enum non garantisce questo vincolo.

Oggi [media_upload](../../src/admin_form/media.rs) sceglie il controllo in base a `max_dimension`. Verificare anche le [regole HTTP](../../src/http/handlers/admin/media.rs) e la lettura delle dimensioni in [Media](../../src/models/media/mod.rs). Modificare un limite deve preservare il tipo di controllo, la verifica del contenuto e la collezione di destinazione. Il ritaglio resta separato.

Partire da [UploadLimits](../../src/config/media.rs). Per esempio, un avatar limitato a 512 KiB e 800 pixel mantiene i formati immagine predefiniti. Una brochure limitata al PDF mantiene il peso massimo dei documenti. Ricavare i tipi MIME accettati dal browser dai formati effettivi e verificare il contenuto sul server. La personalizzazione di un campo lascia invariati gli altri.

Verificare due campi dello stesso tipo con limiti diversi. Provare il valore esatto, un byte o un pixel oltre e un formato consentito solo da uno dei due campi. La #158 conserva i limiti e i formati attuali di Article ed Example. Per esempio, una brochure con `.max_size(10240)` ammette fino a 10 MiB se il server accetta la richiesta completa, compreso il contenuto aggiuntivo del multipart. Verificare che un PDF da 3 MiB sia accettato per la brochure e rifiutato per un documento con il valore predefinito di 2048 KiB.

### Destinazione dei media

Per Article i percorsi relativi al disco sono `images/articles/<file>` e `docs/articles/<file>`. Una dichiarazione come `Field::image("image_media_id").folder("social")` produrrebbe `images/social/<file>`. Cambia solo la cartella. Restano invariati collezione, limiti, registrazione in `media` e riferimento tramite ID previsti dal flusso Rust. Il ritaglio mantiene il proprio percorso.

Oggi Article ed Example passano esplicitamente la chiave della sezione ai costruttori di [UploadField](../../src/models/media/mod.rs). La proposta sposta questo default nella costruzione condivisa del campo. Verificare sia il percorso fisico sia `media.file_name` e `media.collection_name` con e senza override, anche quando il client invia una cartella diversa.

### Visibilità, lettura e scrittura

Un campo nascosto per ragioni di layout può avere un valore nel form se l'utente è autorizzato a leggerlo. Quando manca il permesso di lettura, il server esclude dalla risposta sia il campo sia il dato riservato. Omettere la chiave e il valore anche da `values`, dalle traduzioni, dalle opzioni e dalle anteprime. La sola lettura permette di mostrare il dato senza autorizzarne la modifica.

Oggi [sections.rs](../../src/http/handlers/admin/sections.rs) costruisce separatamente `fields` e `values`. Il [form di AdminUser](../../src/models/admin_user/form.rs) rimuove `role` quando l'utente non può assegnare ruoli, mentre `extra_values` recupera gli ID in modifica. Il permesso di assegnare ruoli riguarda la scrittura. Da solo non determina chi può leggerli.

Verificare le risposte HTTP di creazione e modifica con e senza permesso di lettura. Usare un valore riconoscibile e controllare che sia assente da tutte le proprietà inviate all'utente senza accesso, anche dopo un errore di validazione. Per un utente autorizzato alla sola lettura verificare che il valore sia visibile e che una richiesta diretta non modifichi il record o le relazioni protette. La visibilità nel form non abilita la scrittura inline.

### Valori iniziali

Oggi [form_values](../../src/admin_form/mod.rs) parte da `Input::default()` in creazione e da `Input::from(record)` in modifica. In entrambi i casi `extra_values` può sovrascrivere una chiave. Durante la migrazione evitare di mantenere lo stesso valore iniziale sia nella specifica sia nell'input. Distinguere i valori calcolati per il record dai default statici.

Verificare il valore del dizionario e la personalizzazione locale aprendo due form di creazione. Salvare un valore diverso e riaprire in modifica. Per esempio, un checkbox con `.default(true)` deve rimanere deselezionato se il record contiene `false`. Il valore iniziale del form non cambia le regole per i campi omessi nelle richieste né i default dello schema.

### Attributi traducibili

In PHP `AdminFormLanguageSection`, `AdminModalDataMapper`, `AdminTranslationWriter` e `AjaxController` consultano la dichiarazione del modello. Per gli upload inviati con il form, `AdminMediaProcessor` verifica la stessa proprietà tramite `AdminFormWriteContext`.

In Rust la dichiarazione deve guidare form, lettura, validazione e salvataggio per lingua, comprese le modifiche inline già autorizzate. Mantenere i binding tipizzati. Dichiarare un attributo traducibile non concede permessi e non stabilisce in quali lingue sia obbligatorio.

Verificare che due lingue possano avere titoli diversi e che modificare un titolo lasci invariati l'altra lingua e i valori comuni. In Example PHP `image_media_id` è traducibile e appartiene al file manager. I campi di upload `image` e `doc` non compaiono nell'elenco. La decisione non estende la #158 agli upload multilingua.

### Obbligatorietà delle traduzioni

In PHP `Example::getFieldSpec()` applica a `title` sia `required` sia `field_locale`. La regola `app/eraCms/Rules/FieldLocale.php` verifica le altre lingue rispetto alla lingua corrente. Rust distingue le lingue del sito da quella dell'admin. Per la sola lingua principale usare la configurazione del sito.

[translated_fields!](../../src/models/translated_text/mod.rs) genera gli attributi traducibili e i binding tipizzati per Domain, Metric, Tag, Article, Example e Widget. [FieldSpec](../../src/field_spec.rs) applica l’obbligo alla lingua primaria del sito. Solo Tag lo estende esplicitamente con `required_in_each_locale()`. Un pannello secondario facoltativo con contenuto continua a richiedere un titolo.

**Decisione per Example.** Allineare il form a PHP. In creazione e modifica `title` usa `required_in_each_locale()`. Ogni lingua configurata deve avere un titolo nella richiesta, anche se la traduzione esiste già. In un sito monolingua basta il titolo principale. La scelta riguarda Example e lascia invariate le regole delle altre sezioni.

**Criteri di accettazione per la futura implementazione** in [tests/admin_examples.rs](../../tests/admin_examples.rs)

- Aggiornare le aspettative dei test sul pannello secondario omesso e su quello completamente vuoto. Oggi in modifica il primo conserva la traduzione e il secondo la elimina. Entrambe le richieste dovranno essere respinte con errore su `secondary.title`, lasciando invariati record e traduzioni.
- In creazione, verificare che un titolo mancante o vuoto in una lingua impedisca la creazione del record e delle traduzioni. Mantenere il rifiuto del pannello compilato solo in parte e privo di titolo.
- Verificare che il form indichi l'obbligo in ogni lingua e che il server lo applichi anche su richiesta diretta. Con tutti i titoli validi creare, modificare e riaprire il record. In modalità monolingua verificare che il pannello secondario sia assente e che il salvataggio riesca.

### Campi composti

| Caso | Chiavi e comportamento |
| --- | --- |
| Intervallo | `DateRangeObject` usa `date_start` e `date_end`. La fine può coincidere con l'inizio. PHP le richiede entrambe per default. In [Example Rust](../../src/models/example/mod.rs) si possono omettere entrambe. Conservare questa differenza durante la migrazione. |
| Indirizzo | In PHP `Location::getFieldSpec()` dichiara `address` tramite `DataAddress`. La vista `resources/views/admin/inputs/address.blade.php` invia `street`, `number`, `zip_code`, `city` e `province`. Le prime tre sono obbligatorie per default. `country_code` è una relazione separata. |
| Due indirizzi | Con i prefissi `billing` e `shipping`, verificare che `billing_street` e `shipping_street` siano indipendenti. Un nome personalizzato per il CAP deve essere usato anche per il valore iniziale, gli errori e il salvataggio. |

Verificare collisioni anche tra chiavi interne e campi semplici. Provare due intervalli con nomi diversi e controllare che ogni fine sia confrontata con il proprio inizio. Le regole di un campo composto valgono indipendentemente da come i controlli si dispongono sullo schermo.

### Layout e opzioni grafiche

```rust
.row([
    Field::input("name").span(6).placeholder("field.namePlaceholder"),
    Field::input("surname").span(6).hint("field.surnameHint"),
])
```

In [Role](../../src/models/role/form.rs) il builder assegna a ogni cella della riga un identificatore di riga e uno span. [AdminForm.tsx](../../resources/js/components/admin/form/AdminForm.tsx) applica lo span al contenitore con etichetta, controllo, suggerimenti ed errori. Se il server omette una cella, le righe conservano la propria identità. Le sezioni che usano ancora `rowItem` e `width` mantengono il layout precedente.

Usare chiavi di traduzione per `.placeholder()` e `.hint()`. Conservare la precedenza del messaggio del campo sul suggerimento del tipo. Distinguere il testo di aiuto dal tooltip esistente. `.class()` permette una personalizzazione CSS. Per i campi testuali ricavare il vincolo HTML `maxlength` dalla stessa regola di lunghezza usata dal server, evitando due valori indipendenti.

Verificare due campi da sei colonne affiancati su desktop e impilati su mobile. Mostrare un errore su più righe nel primo campo e verificare che rimanga nella sua cella senza spostare il secondo campo sulla riga successiva su desktop. Controllare anche una riga con un campo nascosto per permessi, le etichette, i messaggi di errore e le traduzioni.

## Come verificare la proposta

| Prova | Risultato atteso |
| --- | --- |
| Terza sezione di prova in [admin_registry.rs](../../tests/admin_registry.rs), solo immagine, utente autorizzato, CSRF e file validi | Prima dimostrare il 404 nella ricerca del campo. Poi verificare upload riuscito, cartella e collezione della sezione, documento ancora rifiutato. |
| Article ed Example, apertura e richiesta diretta, partendo da [admin_article_media.rs](../../tests/admin_article_media.rs) | Stessi limiti nel form e sul server. Immagini JPEG, PNG, GIF e WebP, documenti PDF, ZIP e DOC. Verificare 2048 KiB e un byte oltre, lato maggiore di 3000 e 3001 pixel per le immagini. |
| Contenuto incompatibile, permessi insufficienti, CSRF mancante, sezione o campo ignoto, campo di altro tipo | Verificare il rifiuto specifico e che nel disco e nella tabella media non ci siano aggiunte. Controllare che parametri client non cambino la destinazione. |
| Secondo uso dello stesso tipo | Mostrare il diff della sola aggiunta. Sono attesi dichiarazione e registrazione locali, eventuali binding, traduzioni e test. Nessuna nuova diramazione per nome di modello. |

La #158 termina con il file e la riga media. La [#236](https://github.com/marcoax/eraCmsRust/issues/236) copre l'ID inviato al salvataggio, appartenenza, sostituzione, rimozione e cancellazione. Oggi anche `attachment_rules` e `validate_attachment_owners` dipendono dai modelli. Un upload riuscito da solo non dimostra che il ciclo di vita sia riutilizzabile. Ritaglio invariato. Socials resta un port separato.
