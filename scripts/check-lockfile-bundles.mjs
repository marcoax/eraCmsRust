// Fails when package-lock.json lists a bundled dependency it has no entry for. npm on macOS prunes the @emnapi entries
// bundled under @tailwindcss/oxide-wasm32-wasi (#53, #67), and `npm ci` on Linux then refuses the lockfile.
import { readFileSync } from 'node:fs';

const { packages } = JSON.parse(readFileSync(new URL('../package-lock.json', import.meta.url), 'utf8'));
const missing = Object.entries(packages).flatMap(([path, { bundleDependencies = [] }]) =>
    bundleDependencies.map((name) => `${path}/node_modules/${name}`).filter((entry) => !(entry in packages)),
);

if (missing.length > 0) {
    console.error('package-lock.json is missing bundled dependencies, so `npm ci` will fail on CI:');
    for (const entry of missing) console.error(`  ${entry}`);
    console.error(
        "Copy these entries back from main's package-lock.json; another npm install on macOS prunes them again.",
    );
    process.exit(1);
}
