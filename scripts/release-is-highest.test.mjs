import { describe, expect, it } from 'vite-plus/test';
import { isHighestVersion } from './release-is-highest.mjs';

describe('isHighestVersion', () => {
    const released = ['v0.1.0-beta.1', 'v0.2.0-beta.1', 'v0.2.0-beta.2'];

    it('accepts the highest version, prereleases included', () => {
        expect(isHighestVersion('v0.2.0-beta.2', released)).toBe(true);
        expect(isHighestVersion('v0.3.0', released)).toBe(true);
    });

    it('refuses a later patch of an old version', () => {
        expect(isHighestVersion('v0.1.1', released)).toBe(false);
    });

    it('ranks a final release above its prereleases', () => {
        expect(isHighestVersion('v1.0.0', ['v1.0.0-rc.1'])).toBe(true);
        expect(isHighestVersion('v1.0.0-rc.1', ['v1.0.0'])).toBe(false);
    });

    it('compares numbers as numbers, also inside a prerelease', () => {
        expect(isHighestVersion('v0.10.0', ['v0.9.0'])).toBe(true);
        expect(isHighestVersion('v1.0.0-beta.2', ['v1.0.0-beta.10'])).toBe(false);
        expect(isHighestVersion('v1.0.0-beta', ['v1.0.0-alpha.1'])).toBe(true);
    });

    it('orders alphanumeric prerelease identifiers lexically', () => {
        expect(isHighestVersion('v1.0.0-rc10', ['v1.0.0-rc2'])).toBe(false);
    });

    it('accepts build metadata without giving it precedence', () => {
        expect(isHighestVersion('v1.0.0', ['v1.1.0+build.1'])).toBe(false);
        expect(isHighestVersion('v1.1.0+build.1', ['v1.1.0+build.2'])).toBe(true);
    });

    it('ignores tags that are not versions, and refuses to publish one', () => {
        expect(isHighestVersion('v0.2.0', ['nightly'])).toBe(true);
        expect(isHighestVersion('1.0.0', released)).toBe(false);
        expect(isHighestVersion('nightly', released)).toBe(false);
    });
});
