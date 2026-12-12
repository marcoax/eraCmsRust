// @vitest-environment jsdom
import { useState } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import CountedTextField from './CountedTextField';
import type { FieldValue } from './types';

const i18n = createAdminI18n();

function SeoInput(props: { lines: number | null; onValue: (value: FieldValue) => void }) {
    const [value, setValue] = useState<FieldValue>('Meta title');
    return (
        <CountedTextField
            field={{
                key: 'seo_title',
                kind: 'countedText',
                label: 'seo.title',
                required: false,
                perLocale: false,
                width: null,
                modalWidth: null,
                rowItem: null,
                tab: 'seo',
                recommendedLength: 60,
                lines: props.lines,
            }}
            name="seo_title"
            id="field-seo-title"
            labelId="label-seo-title"
            label={i18n.t('admin:seo.title')}
            value={value}
            onChange={(next) => {
                setValue(next);
                props.onValue(next);
            }}
            required={false}
            invalid={false}
        />
    );
}

it.each([
    ['single-line input', null, 'input-group-text'],
    ['textarea', 3, 'size-11'],
])('clears the %s to null with the shared Clear button', (_, lines, buttonClass) => {
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    const values: FieldValue[] = [];
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <SeoInput lines={lines} onValue={(value) => values.push(value)} />
            </I18nextProvider>,
        ),
    );
    const clear = container.querySelector<HTMLButtonElement>('button[aria-label="Clear"]')!;
    expect(clear.classList).toContain(buttonClass);
    clear.getBoundingClientRect = () => new DOMRect(200, 100, 40, 30);
    flushSync(() => clear.focus());
    expect(document.querySelector<HTMLElement>('[role="tooltip"]')!.dataset.side).toBe('left');
    flushSync(() => clear.click());
    expect(document.querySelector('[role="tooltip"]')).toBeNull();
    expect(values).toEqual([null]);
    expect(container.querySelector<HTMLInputElement | HTMLTextAreaElement>('.form-control')!.value).toBe('');
    root.unmount();
    container.remove();
});
