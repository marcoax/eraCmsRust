// @vitest-environment jsdom
import { useState } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import SearchableSelectField from './SearchableSelectField';
import type { FieldValue } from './types';

const i18n = createAdminI18n();

it('adds and removes roles without losing the others', () => {
    let posted: FieldValue = null;
    function Roles() {
        const [value, setValue] = useState<FieldValue>([2]);
        posted = value;
        return (
            <SearchableSelectField
                field={{
                    key: 'role',
                    kind: 'multipleSelect',
                    label: 'field.role',
                    required: true,
                    perLocale: false,
                    width: null,
                    modalWidth: null,
                    rowItem: null,
                    tab: 'content',
                    options: [
                        { value: 2, label: 'Admin' },
                        { value: 3, label: 'Editor' },
                    ],
                }}
                name="role"
                id="field-role"
                labelId="label-role"
                label={i18n.t('admin:field.role')}
                value={value}
                onChange={setValue}
                required
                invalid={false}
            />
        );
    }
    Element.prototype.scrollIntoView = () => {};
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <Roles />
            </I18nextProvider>,
        ),
    );
    try {
        const input = container.querySelector('input')!;
        flushSync(() => input.click());
        const options = container.querySelectorAll<HTMLElement>('[role="option"]');
        expect([...options].map((option) => option.getAttribute('aria-selected'))).toEqual(['true', 'false']);
        flushSync(() => options[1].click());
        expect(posted).toEqual([2, 3]);
        flushSync(() => container.querySelector<HTMLButtonElement>('button[aria-label="Remove Admin"]')!.click());
        expect(posted).toEqual([3]);
        flushSync(() => input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Backspace', bubbles: true })));
        expect(posted).toEqual([]);
    } finally {
        flushSync(() => root.unmount());
        container.remove();
    }
});
