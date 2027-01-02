// Prints "true" when a release tag is the highest version among the published ones, "false" otherwise.
// Usage: node scripts/release-is-highest.mjs <tag> <released tag>...
import { pathToFileURL } from 'node:url';

const VERSION = /^v(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/;

const parse = (tag) => {
    const match = VERSION.exec(tag);
    return match && { core: match.slice(1, 4), pre: match[4]?.split('.') };
};

// Numbers compare as numbers and rank below words, as semantic versioning orders them.
const compareParts = (a, b) => a.localeCompare(b, 'en-US-u-kn-true');

// A version without a prerelease ranks above all of its prereleases.
const comparePrereleases = (a, b) => {
    if (!a || !b) return Number(!a) - Number(!b);
    for (let i = 0; i < Math.min(a.length, b.length); i++) {
        const numeric = [a[i], b[i]].map((part) => /^\d+$/.test(part));
        const order = numeric[0] === numeric[1] ? compareParts(a[i], b[i]) : numeric[0] ? -1 : 1;
        if (order !== 0) return order;
    }
    return a.length - b.length;
};

const compare = (a, b) => {
    for (let i = 0; i < 3; i++) {
        const order = compareParts(a.core[i], b.core[i]);
        if (order !== 0) return order;
    }
    return comparePrereleases(a.pre, b.pre);
};

export function isHighestVersion(tag, released) {
    const version = parse(tag);
    return version !== null && released.map(parse).every((other) => other === null || compare(version, other) >= 0);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
    const [tag, ...released] = process.argv.slice(2);
    console.log(isHighestVersion(tag, released));
}
