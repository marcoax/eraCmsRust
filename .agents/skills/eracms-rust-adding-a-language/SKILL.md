---
name: eracms-rust-adding-a-language
description: Add a language to the eraCmsRust admin, to its public website or to both, or complete one that is partly translated.
argument-hint: <code or name> <admin|frontend|both> [--update]
---

# Adding a language

Answer in the language of the request. English is the **reference**: every text is translated from the English one.

| Part | What it adds |
| --- | --- |
| `admin` | `resources/js/i18n/<code>/admin.json`, whose presence makes the language an Admin Locale |
| `frontend` (the website) | `website.json` and `routes.json` in the same folder, and `"active": true` in `resources/languages.json` |
| always | `lang/<code>.json`, the server messages both parts use: validation, field names, emails |

These are the only files to write: code, tests and the entries of the language list stay as they are. `.env` stays unread.

Everything that needs an answer comes in steps 1 and 2, before the first file is written.

## 1. Settle the request

Ask for the language or the part when the request does not give it. Find the code in `resources/languages.json`, then run the **gap list**. It uses Cargo to build the app and runs `lang:publish` in a temporary directory that it removes afterwards. The project's catalogs stay untouched.

```shell
node .agents/skills/eracms-rust-adding-a-language/scripts/missing-translations.mjs <code> <admin|frontend|both>
```

- **Exit code 2**: the language cannot be used. Give its reason and its suggestions, and stop.
- **Exit code 3**: the check failed. Report the error and stop.
- **`present` without `--update`**: say so, show what is missing, name `--update` as the way to complete it, and stop. A language is present when it is active or has any translation file, of either part.
- **`new` with `--update`**: say to drop the flag, and stop.
- **A right-to-left language**: warn that the layout is not adapted, and go on.

Done when the language, the part and the mode are settled and `git status --short` is noted for step 4.

## 2. Confirm the paths

For `frontend`, propose a path for each key the gap list shows missing from `routes.json`, the ones that stay as in English included:

- a short, generic word: `projets`, not `projets-de-territoire`;
- lowercase letters, numbers and hyphens, without accents;
- the `{…}` segments as in English;
- a first segment different from the other paths' and from `RESERVED_PREFIXES` in `src/config/admin_path.rs`.

**The language is not active**: show the paths and wait for a confirmation.

**The language is active**: its addresses are online, and `--update` is no permission to change them. For each missing path, warn, show the current address (the English path) and the new one, and wait for an explicit yes. On a no, write the English path: the address stays the same.

Done when every missing path has an answer.

## 3. Translate

Settle two things first and hold them across all the files:

- **Form of address**: the one usual for software in the language, such as "vous" in French and "tu" in Italian. A present language keeps the form its files already use.
- **Terms**: one translation for each term of `GLOSSARY.md` that the texts use.

Keep the keys, their order and the placeholders (`{{name}}`, `:attribute`) exactly as in English. Give each plural text the forms the gap list names, which may differ from the English ones. **In a present language, add only what is missing**: an existing translation stays as it is, and a doubtful one goes in the report.

**Server messages.** No file holds the whole English list, so build it from two sources:

1. `cargo run -- lang:publish <code>` adds the framework's messages, empty, and keeps the existing ones.
2. `lang/it.json` has the keys of the application's messages. Take the keys alone: the key is the English text to translate.

A lowercase key such as `article 2 id` is a **field name**, put in place of `:attribute`. Translate it from the Label its form shows, so that a message names the field as the person sees it. The Italian files pair the two: the text of `article 2 id` in `lang/it.json` is the text of `field.searchableArticleRelation` in `it/admin.json`. Where several Labels share the text, search the field (`article_2_id`) in `src/models/`. Use the Label's own translation when `<code>/admin.json` has it, else translate the Label in `en/admin.json`. The fields of the contact form take theirs from `contacts` in `website.json`. A key two forms share, such as `name`, has one translation: choose Labels it fits in both.

**Labels.** Write `admin.json` and `website.json` for the part requested. For `frontend`, write the confirmed `routes.json` in the same pass that marks the language active, so that its addresses are final from the first day.

Done when the gap list exits with 0. Then read its list of texts identical to English and translate the forgotten ones.

## 4. Check

Run all three in full; `CONTRIBUTING.md` gives the database `cargo test` needs:

```shell
cargo test
npm test
npx vp check
```

Correct the failures your translations cause, in the translation files. Report any other failure with its output, leaving code and tests as they are.

Done when each check passes or its failure is explained, the gap list still exits with 0, and `git status --short` adds only the files of the table above to what step 1 noted.

## 5. Report

- the files changed;
- the confirmed paths, and the addresses kept or changed for a language already active;
- the page slugs to set in the admin: the menu links the contact and news pages by the slug of their Article, so in this language each slug must equal the confirmed `contacts` and `news` path, or the menu opens a plain page without the form or the list;
- the form of address;
- the texts identical to English, and why they are right;
- the terms a speaker of the language should review, and the doubtful translations left as they were;
- what puts the language in use: build the server and the frontend, deploy `lang/`, restart the server and the queue workers.

The work ends here, with the changes in the working tree. Commit, push, pull request, production build, restart and changelog belong to the user.
