// @vitest-environment jsdom
import { useState } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import CodeGeneratorField from './CodeGeneratorField';
import type { FieldValue } from './types';

const i18n = createAdminI18n();

function CodeInput() {
    const [value, setValue] = useState<FieldValue>(null);
    return (
        <CodeGeneratorField
            field={{
                key: 'code',
                kind: 'codeGenerator',
                label: 'field.code',
                required: false,
                perLocale: false,
                width: null,
                modalWidth: null,
                rowItem: null,
                tab: 'content',
            }}
            name="code"
            id="field-code"
            labelId="label-code"
            label={i18n.t('admin:field.code')}
            value={value}
            onChange={setValue}
            required={false}
            invalid={false}
        />
    );
}

it('appends mixed-case codes to the current text and clears it without submitting', () => {
    const form = document.body.appendChild(document.createElement('form'));
    const submit = vi.fn((event: Event) => event.preventDefault());
    form.addEventListener('submit', submit);
    const root = createRoot(form);
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <CodeInput />
            </I18nextProvider>,
        ),
    );
    const input = form.querySelector('input')!;
    const generate = form.querySelector<HTMLButtonElement>('button[aria-label="Generate"]')!;
    const clear = form.querySelector<HTMLButtonElement>('button[aria-label="Clear"]')!;
    const suffix = /^(?=.*[a-z])(?=.*[A-Z])[a-zA-Z]{10}$/;
    const random = vi.spyOn(Math, 'random').mockReturnValue(0);
    try {
        generate.getBoundingClientRect = () => new DOMRect(200, 100, 40, 30);
        flushSync(() => generate.focus());
        expect(document.querySelector<HTMLElement>('[role="tooltip"]')!.dataset.side).toBe('left');
        flushSync(() => generate.click());
        expect(document.querySelector('[role="tooltip"]')).toBeNull();
        expect(input.value).toMatch(suffix);
        random.mockReturnValue(0.99);
        const prefix = ' 42-è ';
        input.setRangeText(prefix, 0, input.value.length);
        flushSync(() => input.dispatchEvent(new Event('input', { bubbles: true })));
        flushSync(() => generate.click());
        const first = input.value;
        expect(first.startsWith(prefix)).toBe(true);
        expect(first.slice(prefix.length)).toMatch(suffix);
        flushSync(() => generate.click());
        expect(input.value.startsWith(first)).toBe(true);
        expect(input.value.slice(first.length)).toMatch(suffix);
        flushSync(() => clear.click());
        expect(input.value).toBe('');
        expect(submit).not.toHaveBeenCalled();
    } finally {
        random.mockRestore();
        root.unmount();
        form.remove();
    }
});
