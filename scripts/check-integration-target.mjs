import { execFileSync } from 'node:child_process';
import { relative, sep } from 'node:path';

const metadata = JSON.parse(
    execFileSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], { encoding: 'utf8' }),
);
const tests = metadata.packages.flatMap((pkg) => pkg.targets.filter((target) => target.kind.includes('test')));
const paths = tests.map((target) => relative(metadata.workspace_root, target.src_path).split(sep).join('/'));

if (tests.length !== 1 || tests[0].name !== 'integration' || paths[0] !== 'tests/integration.rs') {
    const found = tests.map((target, i) => `${target.name} (${paths[i]})`).join(', ');
    console.error(`Expected only the integration target at tests/integration.rs. Found: ${found || 'none'}.`);
    console.error('Add new tests as modules under tests/<area>/ and register them in the module tree.');
    process.exitCode = 1;
}
