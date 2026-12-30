// Lists what a language still lacks in the admin, the website or both. It only reads.
// Usage: node missing-translations.mjs <code> <admin|frontend|both>
// Exits with 0 when nothing is missing, 1 when something is, 2 when the language or the part is refused.
import { existsSync, readFileSync, realpathSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import frameworkMessages from './framework-messages.json' with { type: 'json' };

const ROOT = new URL('../../../../', import.meta.url);
const LANGUAGES = 'resources/languages.json';
const CATALOGS = { admin: ['admin.json'], frontend: ['website.json', 'routes.json'] };
CATALOGS.both = [...CATALOGS.admin, ...CATALOGS.frontend];
// What the `locale` columns hold: `MAX_CODE_LENGTH` in `src/config/website_locales.rs`.
const MAX_CODE_LENGTH = 10;

const isBlank = (text) => typeof text !== 'string' || text.trim() === '';
const isSame = (text, english) => text.toLowerCase() === english.toLowerCase();

/** `Intl` answers with the system's language for one it does not know, which then has the one form all languages have. */
export function pluralForms(code) {
    const known = Intl.PluralRules.supportedLocalesOf(code).length > 0;
    return known ? new Intl.PluralRules(code).resolvedOptions().pluralCategories : ['other'];
}

/** Each Label of a catalog by its dotted key. */
function labels(catalog, path = '') {
    return Object.entries(catalog).flatMap(([key, value]) =>
        typeof value === 'object' && value !== null ? labels(value, `${path}${key}.`) : [[`${path}${key}`, value]],
    );
}

export function labelGaps(english, translation, forms) {
    const reference = new Map(labels(english));
    const translated = new Map(labels(translation));
    const expected = new Map();
    for (const [key, text] of reference) {
        const [, base] = key.match(/^(.+)_(?:zero|one|two|few|many|other)$/) ?? [];
        if (base === undefined || !reference.has(`${base}_other`)) {
            expected.set(key, text);
            continue;
        }
        for (const form of forms) {
            expected.set(`${base}_${form}`, reference.get(`${base}_${form}`) ?? reference.get(`${base}_other`));
        }
    }
    const keys = [...expected.keys()];
    return {
        missing: keys.filter((key) => isBlank(translated.get(key))),
        identical: keys.filter(
            (key) => !isBlank(translated.get(key)) && isSame(translated.get(key), expected.get(key)),
        ),
    };
}

/** The framework reference comes from `lang:publish it` in an empty directory. Only the target locale decides the forms. */
export function messageGaps(italian, messages, forms, framework = frameworkMessages) {
    const missing = [];
    const identical = [];
    const catalogs = [messages, italian, framework];
    for (const key of new Set(catalogs.flatMap(Object.keys))) {
        const isPlural = catalogs.some((catalog) => typeof catalog[key] === 'object' && catalog[key] !== null);
        const texts = isPlural
            ? forms.map((form) => [`${key} [${form}]`, messages[key]?.[form]])
            : [[key, messages[key]]];
        for (const [name, text] of texts) {
            if (isBlank(text)) missing.push(name);
            else if (isSame(text, key)) identical.push(name);
        }
    }
    return { missing, identical };
}

/** Why the language cannot be used for the part, if it cannot. */
export function refusal(languages, code, part) {
    if (!Object.hasOwn(CATALOGS, part)) return 'Usage: missing-translations.mjs <code> <admin|frontend|both>';
    if (code === 'en') return '`en` is the reference the other languages are translated from.';
    if (!languages.some((language) => language.code === code)) {
        const wanted = code.toLowerCase();
        const similar = languages.filter(
            (language) =>
                language.code.toLowerCase().split('-')[0] === wanted.split('-')[0].slice(0, 2) ||
                [language.name, language.native].some((name) => name.toLowerCase().includes(wanted)),
        );
        const names = similar.map((language) => `${language.code} (${language.name})`).join(', ');
        return `\`${code}\` is not in ${LANGUAGES}.${names && ` Similar: ${names}.`}`;
    }
    if (part !== 'frontend' && !/^[a-z]{2}$/.test(code)) {
        const alone = part === 'both' && code.length <= MAX_CODE_LENGTH ? ' `frontend` alone is possible.' : '';
        return `The admin takes two-letter codes only, not \`${code}\`.${alone}`;
    }
    if (part !== 'admin' && code.length > MAX_CODE_LENGTH) {
        return `The website takes codes of at most ${MAX_CODE_LENGTH} characters, not \`${code}\`.`;
    }
    return null;
}

const read = (file) => {
    const url = new URL(file, ROOT);
    return existsSync(url) ? JSON.parse(readFileSync(url, 'utf8')) : null;
};

function main(code = '', part = '') {
    const languages = read(LANGUAGES);
    const reason = refusal(languages, code, part);
    if (reason) {
        console.error(reason);
        return 2;
    }

    const language = languages.find((candidate) => candidate.code === code);
    const catalog = (name) => `resources/js/i18n/${code}/${name}`;
    const messages = `lang/${code}.json`;
    const found = [...CATALOGS.both.map(catalog), messages].filter((file) => read(file) !== null);
    if (language.active) found.unshift(`active in ${LANGUAGES}`);
    console.log(`${code}, ${language.name} (${language.native}): ${found.length ? 'present' : 'new'}`);
    for (const item of found) console.log(`    ${item}`);

    const forms = pluralForms(code);
    const gaps = CATALOGS[part].map((name) => [
        catalog(name),
        labelGaps(read(`resources/js/i18n/en/${name}`), read(catalog(name)) ?? {}, forms),
    ]);
    gaps.push([messages, messageGaps(read('lang/it.json'), read(messages) ?? {}, forms)]);
    if (part !== 'admin') {
        gaps.push([LANGUAGES, { missing: language.active ? [] : [`"active": true for ${code}`], identical: [] }]);
    }

    const count = (kind) => gaps.reduce((sum, [, gap]) => sum + gap[kind].length, 0);
    for (const [kind, title] of [
        ['missing', 'Missing'],
        ['identical', 'Identical to English, right or forgotten'],
    ]) {
        console.log(`\n${title}: ${count(kind)}`);
        for (const [file, gap] of gaps) {
            if (gap[kind].length) console.log([`  ${file}`, ...gap[kind].map((key) => `    ${key}`)].join('\n'));
        }
    }
    return count('missing') ? 1 : 0;
}

// The skill is also reached through its link in `.claude/skills/`.
if (process.argv[1] && import.meta.url === pathToFileURL(realpathSync(process.argv[1])).href) {
    process.exitCode = main(...process.argv.slice(2));
}
