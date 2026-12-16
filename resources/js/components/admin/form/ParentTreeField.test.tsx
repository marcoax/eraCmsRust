// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { expect, it } from 'vite-plus/test';
import ParentTreeField from './ParentTreeField';
import type { FieldValue, FormField } from './types';

function choose(kind: FormField['kind'], values: (number | string)[], initial: FieldValue) {
    const container = document.createElement('div');
    const root = createRoot(container);
    let result: FieldValue = initial;
    const field: FormField = {
        key: 'choice',
        label: 'choice',
        kind,
        required: true,
        perLocale: false,
        width: null,
        modalWidth: null,
        rowItem: null,
        tab: 'content',
        options: values.map((value) => ({ value, label: String(value) })),
    };
    flushSync(() =>
        root.render(
            <ParentTreeField
                field={field}
                name="choice"
                id="choice"
                labelId="label"
                label={field.label}
                value={initial}
                onChange={(value) => {
                    result = value;
                }}
                required
                invalid={false}
            />,
        ),
    );
    try {
        const select = container.querySelector('select')!;
        select.options[select.options.length - 1].selected = true;
        select.dispatchEvent(new Event('change', { bubbles: true }));
        return result;
    } finally {
        root.unmount();
    }
}

it('keeps domain values as text and relation IDs numeric', () => {
    expect(choose('textSelect', ['en', 'it'], 'en')).toBe('it');
    expect(choose('textSelect', ['01', '02'], '01')).toBe('02');
    expect(choose('select', [1, 2], 1)).toBe(2);
});

it('keeps the previous selection when adding a second role', () => {
    expect(choose('multipleSelect', [2, 3], [2])).toEqual([2, 3]);
});
