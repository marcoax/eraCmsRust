// @vitest-environment jsdom
import { useState } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import PasswordGeneratorField, { generatePassword } from './PasswordGeneratorField';
import type { FieldValue } from './types';

const i18n = createAdminI18n();
/** eraCmsPhp CodeGeneratorHelper's `password` recipe: 15 characters, at least one of each class, nothing else. */
const PASSWORD =
    /^(?=.*[0-9])(?=.*[A-Z])(?=.*[a-z])(?=.*[!?$*#^\-_~()[\]{}.,:;<>&%@])[0-9A-Za-z!?$*#^\-_~()[\]{}.,:;<>&%@]{15}$/;

it('draws passwords of 15 characters holding every character class', () => {
    for (let draw = 0; draw < 200; draw++) expect(generatePassword()).toMatch(PASSWORD);
});

function PasswordInput() {
    const [value, setValue] = useState<FieldValue>('typed');
    return (
        <PasswordGeneratorField
            field={{
                key: 'password',
                kind: 'passwordGenerator',
                label: 'field.password',
                required: true,
                perLocale: false,
                width: null,
                modalWidth: null,
                rowItem: null,
                tab: 'content',
            }}
            name="password"
            id="field-password"
            labelId="label-password"
            label={i18n.t('admin:field.password')}
            value={value}
            onChange={setValue}
            required
            invalid={false}
        />
    );
}

it('replaces the text with a new password and clears it', () => {
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <PasswordInput />
            </I18nextProvider>,
        ),
    );
    try {
        const input = container.querySelector('input')!;
        const generate = container.querySelector<HTMLButtonElement>('button[aria-label="Generate password"]')!;
        flushSync(() => generate.click());
        const first = input.value;
        expect(first).toMatch(PASSWORD);
        flushSync(() => generate.click());
        expect(input.value).toMatch(PASSWORD);
        expect(input.value).not.toBe(first);
        flushSync(() => container.querySelector<HTMLButtonElement>('button[aria-label="Clear"]')!.click());
        expect(input.value).toBe('');
    } finally {
        root.unmount();
        container.remove();
    }
});
