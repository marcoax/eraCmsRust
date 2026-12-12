// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import { CELL_KINDS } from './cells';

it('shows Copy on the left and dismisses it when copying the readonly value', () => {
    const i18n = createAdminI18n();
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    const ReadonlyCell = CELL_KINDS.readonly;
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
    try {
        flushSync(() =>
            root.render(
                <I18nextProvider i18n={i18n}>
                    <ReadonlyCell
                        rowId={1}
                        cell={{
                            column: 'readonly',
                            field: 'title',
                            model: 'examples',
                            value: 'Example title',
                            edit: null,
                        }}
                        label={i18n.t('admin:column.readonly')}
                        customTitles=""
                        busy={false}
                        revision={0}
                        onSave={vi.fn()}
                    />
                </I18nextProvider>,
            ),
        );
        const button = container.querySelector<HTMLButtonElement>('button[aria-label="Copy content to clipboard"]')!;
        expect(button.hasAttribute('title')).toBe(false);
        button.getBoundingClientRect = () => new DOMRect(200, 100, 40, 30);
        flushSync(() => button.focus());
        expect(document.querySelector<HTMLElement>('[role="tooltip"]')!.dataset.side).toBe('left');
        flushSync(() => button.click());
        expect(writeText).toHaveBeenCalledWith('Example title');
        expect(document.querySelector('[role="tooltip"]')).toBeNull();
    } finally {
        vi.unstubAllGlobals();
        root.unmount();
        container.remove();
    }
});
