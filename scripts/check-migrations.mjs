// Fails when a migration does anything but define the schema (#169). It allows what the schema builder needs and
// refuses the rest, so data reached through a helper, a model or raw SQL is refused too.
import { readdirSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

// These inserted the built-in roles before the rule. #169 removes both, then this list.
const EXEMPT = ['2026_12_09_000000_create_admin_users_table.rs', '2026_12_16_090000_add_admin_role.rs'];

const IMPORTS = new Set([
    'laravel',
    'db',
    'self',
    'schema',
    'Transaction',
    'Connection',
    'Driver',
    'Lock',
    'col',
    'raw',
]);
const PATHS =
    /^(laravel::Result|(laravel::)?db::(Transaction|Connection|col|raw)|((laravel::)?db::)?Driver::\w+|((laravel::)?db::)?(schema::)?Lock::\w+)$/;
const MACROS = /^((laravel::)?db::raw|raw|laravel::(cache|queue|workflow)::tables|laravel::(feature|session)::table)$/;

// Comments go and literals are emptied, so their text is never read as code.
const codeOf = (source) =>
    source.replace(
        /\/\/[^\n]*|\/\*[\s\S]*?\*\/|\br(#*)"[\s\S]*?"\1|"(?:\\[\s\S]|[^"\\])*"|'(?:\\[^\n]+?|[^\\\n'])'/g,
        (token) => (token.startsWith('/') ? ' ' : '""'),
    );

export function violations(source) {
    const found = [];
    const code = codeOf(source).replace(/\buse\s+([^;]+);/g, (statement, tree) => {
        const names = tree.match(/\w+|\*/g) ?? [];
        if (names[0] !== 'laravel' || names.some((name) => !IMPORTS.has(name))) {
            found.push(statement.replace(/\s+/g, ' '));
        }
        return '';
    });

    for (const [, path, bang] of code.matchAll(/((?:\w+\s*::\s*)*\w+)\s*(!(?=\s*[([{]))?/g)) {
        const name = path.replace(/\s+/g, '');
        if (bang ? !MACROS.test(name) : name.includes('::') && !PATHS.test(name)) found.push(name + (bang ? '!' : ''));
    }
    if (/\bmod\s+\w+/.test(code)) found.push('mod');

    for (const [, connection] of code.matchAll(
        /(\w+)\s*:\s*&\s*(?:mut\s+)?(?:[\w:]*::)?(?:Transaction|Connection)\b/g,
    )) {
        const uses = new RegExp(String.raw`\b${connection}\b(?!\s*(?::|\.\s*(?:schema|driver)\s*\(\s*\)))[^\n;]*`, 'g');
        for (const [use] of code.matchAll(uses)) found.push(use.trim());
    }
    return found;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
    const directory = new URL('../database/migrations/', import.meta.url);
    const files = readdirSync(directory).filter((file) => file.endsWith('.rs'));
    const problems = files.flatMap((file) => {
        const found = violations(readFileSync(new URL(file, directory), 'utf8'));
        if (EXEMPT.includes(file)) return found.length > 0 ? [] : [`${file}: clean now, remove it from EXEMPT`];
        return found.map((violation) => `${file}: ${violation}`);
    });
    problems.push(
        ...EXEMPT.filter((file) => !files.includes(file)).map((file) => `${file}: gone, remove it from EXEMPT`),
    );

    if (problems.length > 0) {
        console.error(
            'Migrations may only define the schema, through `schema()`; put data in database/seeders/ (#169):',
        );
        for (const problem of problems) console.error(`  ${problem}`);
        console.error(
            'If one of these is schema work the check does not know yet, extend scripts/check-migrations.mjs.',
        );
        process.exit(1);
    }
}
