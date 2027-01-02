// Usage: node scripts/release-is-highest.mjs <tag> < published-tags.txt
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import semver from 'semver';

const version = (tag) => tag.startsWith('v') && semver.valid(tag);

export function isHighestVersion(tag, released) {
    const candidate = version(tag);
    if (!candidate) return false;

    return released.every((other) => {
        const published = version(other);
        return !published || semver.gte(candidate, published);
    });
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
    const released = readFileSync(0, 'utf8').split(/\r?\n/);
    console.log(isHighestVersion(process.argv[2], released));
}
