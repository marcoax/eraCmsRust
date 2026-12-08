# Scaletta di implementazione

Ordine in cui costruire la migrazione eraCms PHP → Rust. La fonte di verità per stato e blocchi resta GitHub: mappa [#1](https://github.com/marcoax/eraCmsRust/issues/1), spec dell'autenticazione [#21](https://github.com/marcoax/eraCmsRust/issues/21). Questo file va aggiornato a mano quando un ticket si chiude.

Aggiornato al 2026-12-08.

## 1. Modello Article — si parte da qui

Branch `feat/article-model`. Spec [#27](https://github.com/marcoax/eraCmsRust/issues/27). Ogni ticket elenca i test da scrivere nella sezione "Test".

#28–#31 sono chiusi, committati sul branch. Partibile subito:

- [ ] [#11](https://github.com/marcoax/eraCmsRust/issues/11) Modello Article e traduzioni (ticket ombrello della mappa)

## 2. Home

Spec [#27](https://github.com/marcoax/eraCmsRust/issues/27). #32 è fatto, committato sul branch `feat/article-model`.

## 3. Autenticazione admin

Spec [#21](https://github.com/marcoax/eraCmsRust/issues/21). Indipendente dai passi 1 e 2: può procedere in parallelo.

Partibili subito:

- [x] [#18](https://github.com/marcoax/eraCmsRust/issues/18) Admin User e ruolo su
- [x] [#19](https://github.com/marcoax/eraCmsRust/issues/19) Password Policy
- [x] [#22](https://github.com/marcoax/eraCmsRust/issues/22) Admin Path configurato e validato all'avvio

Dopo #18 e #19:

- [ ] [#20](https://github.com/marcoax/eraCmsRust/issues/20) First Administrator con `eracms:create-admin`

Dopo #18 e #22:

- [ ] [#23](https://github.com/marcoax/eraCmsRust/issues/23) Login admin e dashboard protetta

Dopo #23, in qualsiasi ordine:

- [ ] [#24](https://github.com/marcoax/eraCmsRust/issues/24) Logout admin
- [ ] [#25](https://github.com/marcoax/eraCmsRust/issues/25) Admin User non attivo respinto
- [ ] [#26](https://github.com/marcoax/eraCmsRust/issues/26) Limite ai tentativi di login admin

Chiusi tutti i precedenti tranne #19 e #20:

- [ ] [#12](https://github.com/marcoax/eraCmsRust/issues/12) Autenticazione admin (ticket ombrello della mappa)

## 4. Decisioni ancora da prendere

Servono prima del passo 5. Non richiedono codice.

- [ ] [#9](https://github.com/marcoax/eraCmsRust/issues/9) Campi di Example e relazioni verso Article (grilling)
- [ ] [#10](https://github.com/marcoax/eraCmsRust/issues/10) Forma di una Admin Section: lista e modifica in React (prototipo), compresa la scelta dell'editor HTML

## 5. Admin Section Articles ed Examples

Si sblocca quando sono chiusi #9, #10, #11 e #12.

- [ ] [#13](https://github.com/marcoax/eraCmsRust/issues/13) Admin Section Articles ed Examples

## 6. Dopo

Non ancora specificato, vedi "Not yet specified" nella mappa #1:

- Sezione AdminUsers, con la protezione dell'ultimo `su` attivo
- Pagine degli Article: indirizzi, `/home`, collisione degli slug con l'Admin Path
- Dati di installazione equivalenti a `db/era_install.sql`
- Media e immagini, Domain e template, campi SEO
- Ruoli e permessi completi
- Reset password e "ricordami" per Admin User, controllo delle password compromesse

## Fatto

- [x] [#32](https://github.com/marcoax/eraCmsRust/issues/32) Home e coming soon: `/` rende la pagina `Home` con l'Article letto da `Article::home` (Published, slug `home`), altrimenti `ComingSoon` con `noindex`. Il seeder di sviluppo crea l'Article `home` con `Article::compose` e si può rieseguire. Pagina di benvenuto del framework rimossa. Test in `tests/home.rs` e `tests/seeders.rs`
- [x] [#31](https://github.com/marcoax/eraCmsRust/issues/31) Sanificazione dell'HTML: `abstract` e `description` puliti con `ammonia` (allowlist predefinita) negli hook `creating` e `updating` di `ArticleTranslation`, così vale per `compose`, `revise` e factory. Le scritture via query (`insert`, `upsert`, `update!` su query) saltano gli hook. Test in `tests/articles.rs`
- [x] [#30](https://github.com/marcoax/eraCmsRust/issues/30) Albero degli Article: padre validato e cicli rifiutati in `Article::compose` e `revise`, `sort` in coda ai fratelli, `Article::children_of` per leggerli in ordine, `ArticleHasChildren` se si elimina un Article con figli. Test in `tests/articles.rs`
- [x] [#29](https://github.com/marcoax/eraCmsRust/issues/29) Slug degli Article: generato dal titolo in `Article::compose`, suffisso `-2`, `-3` in caso di collisione, stabile in `revise`, slug a mano validato su `[a-z0-9-]` e unicità. Test in `tests/articles.rs`
- [x] [#28](https://github.com/marcoax/eraCmsRust/issues/28) Article con la sua traduzione `it`: `Article::compose`, `revise`, `published`, factory. Test in `tests/articles.rs`
- [x] [#2](https://github.com/marcoax/eraCmsRust/issues/2) Ricerca: autenticazione a sessione per Admin User
- [x] [#3](https://github.com/marcoax/eraCmsRust/issues/3) Ricerca: modelli con tabella `*_translations`
- [x] [#4](https://github.com/marcoax/eraCmsRust/issues/4) Workspace teach
- [x] [#5](https://github.com/marcoax/eraCmsRust/issues/5) Decisione: campi di Article e Published
- [x] [#6](https://github.com/marcoax/eraCmsRust/issues/6) Decisione: Admin User, ruolo su, First Administrator, Password Policy
- [x] [#7](https://github.com/marcoax/eraCmsRust/issues/7) Decisione: Admin Path e route admin
- [x] [#8](https://github.com/marcoax/eraCmsRust/issues/8) Decisione: Home
- [x] [#14](https://github.com/marcoax/eraCmsRust/issues/14) Decisione: sanificazione dell'HTML
