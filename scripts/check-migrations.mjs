// Fails when a migration does anything but define the schema (#169). It allows what the schema builder needs and
// refuses the rest, so data reached through a helper, a model or raw SQL is refused too.
import { readdirSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const IMPORTS = new Set([
    'laravel',
    'db',
    'self',
    'schema',
    'Transaction',
    'AssertSqlSafe',
    'Connection',
    'Driver',
    'Lock',
    'col',
    'raw',
]);
const PATHS =
    /^(laravel::Result|(laravel::)?db::(Transaction|Connection|col|raw)|((laravel::)?db::)?Driver::\w+|((laravel::)?db::)?(schema::)?Lock::\w+)$/;
const MACROS = /^((laravel::)?db::raw|raw|laravel::(cache|queue|workflow)::tables|laravel::(feature|session)::table)$/;

// Strip comments and literal contents. Only a single index statement gets the marker accepted below.
const codeOf = (source) =>
    source.replace(
        /\/\/[^\n]*|\/\*[\s\S]*?\*\/|\br(#*)"[\s\S]*?"\1|"(?:\\[\s\S]|[^"\\])*"|'(?:\\[^\n]+?|[^\\\n'])'/g,
        (token) => {
            if (token.startsWith('/')) return ' ';
            const sql = token.slice(1, -1).replace(/\\\r?\n\s*/g, ' ');
            return token.startsWith('"') && SCHEMA_DDL.test(sql) ? '"index"' : '""';
        },
    );

// Raw schema DDL an index needs when the schema builder has no method for it, such as a partial index.
const SCHEMA_DDL = /^(?:create (?:unique )?index|drop index(?: if exists)?) [a-z0-9_ (),\s]+$/i;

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
        const withoutSchemaDdl = code.replace(
            new RegExp(
                String.raw`\b${connection}\.query\(\s*AssertSqlSafe\(\s*"index"\s*,?\s*\)\s*\)\s*\.statement\(\s*\)`,
                'g',
            ),
            '',
        );
        const uses = new RegExp(String.raw`\b${connection}\b(?!\s*(?::|\.\s*(?:schema|driver)\s*\(\s*\)))[^\n;]*`, 'g');
        for (const [use] of withoutSchemaDdl.matchAll(uses)) found.push(use.trim());
    }
    return found;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
    const directory = new URL('../database/migrations/', import.meta.url);
    const files = readdirSync(directory).filter((file) => file.endsWith('.rs'));
    const problems = files.flatMap((file) =>
        violations(readFileSync(new URL(file, directory), 'utf8')).map((violation) => `${file}: ${violation}`),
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
