import { describe, expect, test } from 'vite-plus/test';
import {
    labelGaps,
    messageGaps,
    pluralForms,
    refusal,
} from '../.agents/skills/eracms-rust-adding-a-language/scripts/missing-translations.mjs';

describe('labelGaps', () => {
    const english = { a: { hello: 'Hello', bye: 'Bye' }, item_one: 'One item', item_other: '{{count}} items' };

    test('lists missing and empty Labels, and apart the ones left in English', () => {
        expect(
            labelGaps(english, { a: { hello: 'hello', bye: ' ' }, item_one: 'x', item_other: 'y' }, ['one', 'other']),
        ).toEqual({ missing: ['a.bye'], identical: ['a.hello'] });
    });

    test('asks for the plural forms of the language, not for the English ones', () => {
        const translated = { a: { hello: 'x', bye: 'y' }, item_other: 'z' };
        expect(labelGaps(english, translated, ['other']).missing).toEqual([]);
        expect(labelGaps(english, translated, ['one', 'few', 'other']).missing).toEqual(['item_one', 'item_few']);
    });
});

test('messageGaps joins the messages of the application and those the framework published', () => {
    const italian = { title: 'Titolo', link: 'Link', ':count files': { one: 'un file', other: ':count file' } };
    const messages = { Next: '', link: 'Link', ':count files': { one: 'x', other: '' } };
    expect(messageGaps(italian, messages, ['one', 'many', 'other'], { Next: '' })).toEqual({
        missing: ['Next', ':count files [many]', ':count files [other]', 'title'],
        identical: ['link'],
    });
});

test('reports unpublished framework messages even when both catalogs lack them', () => {
    const { missing } = messageGaps({}, {}, ['few', 'other']);
    const attempts = 'Too many attempts. Please try again in :seconds seconds.';
    expect(missing).toContain('Your login has expired. Please log in again.');
    expect(missing).toContain(`${attempts} [few]`);
    expect(missing).toContain(`${attempts} [other]`);
    expect(missing).not.toContain(`${attempts} [one]`);
});

test('a language unknown to Intl has one plural form, whatever the language of the system', () => {
    expect(pluralForms('fr')).toEqual(expect.arrayContaining(['one', 'many', 'other']));
    expect(pluralForms('ace')).toEqual(['other']);
});

describe('refusal', () => {
    const languages = [
        { code: 'fr', name: 'French', native: 'français' },
        { code: 'fr-CA', name: 'Canadian French', native: 'français canadien' },
        { code: 'ca-valencia', name: 'Valencian', native: 'valencià' },
    ];

    test.each([
        ['fr', 'both'],
        ['fr-CA', 'frontend'],
    ])('accepts %s for %s', (code, part) => {
        expect(refusal(languages, code, part)).toBeNull();
    });

    test.each([
        ['fr-BE', 'frontend', /not in .*Similar: fr \(French\), fr-CA/],
        ['fr-CA', 'admin', /two-letter codes only, not `fr-CA`\.$/],
        ['fr-CA', 'both', /`frontend` alone is possible/],
        ['ca-valencia', 'frontend', /at most 10 characters/],
        ['en', 'both', /reference/],
        ['fr', 'website', /Usage/],
    ])('refuses %s for %s', (code, part, reason) => {
        expect(refusal(languages, code, part)).toMatch(reason);
    });
});
