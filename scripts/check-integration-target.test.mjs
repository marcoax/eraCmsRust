import { spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const script = fileURLToPath(new URL('./check-integration-target.mjs', import.meta.url));

it('allows resource modules but rejects a second Cargo test target', () => {
    const cwd = mkdtempSync(join(tmpdir(), 'integration-target-'));
    const check = () => spawnSync(process.execPath, [script], { cwd, encoding: 'utf8' });
    try {
        writeFileSync(join(cwd, 'Cargo.toml'), '[package]\nname = "fixture"\nversion = "0.1.0"\n');
        mkdirSync(join(cwd, 'tests/admin'), { recursive: true });
        mkdirSync(join(cwd, 'src'));
        writeFileSync(join(cwd, 'src/lib.rs'), '');
        expect(check().stderr).toContain('Found: none');

        writeFileSync(join(cwd, 'tests/integration.rs'), '');
        writeFileSync(join(cwd, 'tests/admin/categories.rs'), '');
        expect(check().status).toBe(0);

        writeFileSync(join(cwd, 'tests/categories.rs'), '');
        const result = check();
        expect(result.status).toBe(1);
        expect(result.stderr).toContain('tests/categories.rs');

        rmSync(join(cwd, 'tests/categories.rs'));
        appendFileSync(join(cwd, 'Cargo.toml'), '[[test]]\nname = "extra"\npath = "tests/admin/categories.rs"\n');
        expect(check().stderr).toContain('extra (tests/admin/categories.rs)');
    } finally {
        rmSync(cwd, { recursive: true, force: true });
    }
});
