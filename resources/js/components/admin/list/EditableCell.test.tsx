// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vite-plus/test';
import { CELL_KINDS } from './cells';

it('preserves description line breaks and saves only intentional edits', () => {
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    const EditableCell = CELL_KINDS.editable;
    const cell = {
        column: 'description',
        value: 'First\r\nSecond',
        edit: { field: 'description', url: '/admin-era/list/settings/1' },
    };
    const onSave = vi.fn();
    try {
        flushSync(() =>
            root.render(
                <EditableCell
                    rowId={1}
                    cell={cell}
                    label={cell.column}
                    customTitles=""
                    controlClass="w-20"
                    busy={false}
                    revision={0}
                    onSave={onSave}
                />,
            ),
        );
        const field = container.querySelector<HTMLInputElement | HTMLTextAreaElement>('.form-control')!;
        expect(field.classList).toContain('w-20');
        field.focus();
        field.blur();
        expect(onSave).not.toHaveBeenCalled();

        field.focus();
        field.value += '\nThird';
        field.blur();
        expect(onSave).toHaveBeenCalledWith(cell, 'First\nSecond\nThird');
    } finally {
        root.unmount();
        container.remove();
    }
});
