// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { toast } from 'sonner';
import { expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import CopyableInputField from './CopyableInputField';

it('copies the title and shows the notice of eraCms PHP', async () => {
    const i18n = createAdminI18n();
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
    const success = vi.spyOn(toast, 'success');
    try {
        flushSync(() =>
            root.render(
                <I18nextProvider i18n={i18n}>
                    <CopyableInputField
                        field={{
                            key: 'title',
                            kind: 'copyableInput',
                            label: 'field.title',
                            required: true,
                            perLocale: true,
                            width: null,
                            modalWidth: null,
                            rowItem: null,
                            tab: 'content',
                        }}
                        name="title"
                        id="field-title"
                        labelId="label-title"
                        label={i18n.t('admin:field.title')}
                        value="Example title"
                        onChange={vi.fn()}
                        required
                        invalid={false}
                    />
                </I18nextProvider>,
            ),
        );
        expect(container.querySelector<HTMLInputElement>('#field-title')!.value).toBe('Example title');
        flushSync(() =>
            container.querySelector<HTMLButtonElement>('button[aria-label="Copy content to clipboard"]')!.click(),
        );
        await vi.waitFor(() => expect(success).toHaveBeenCalledWith('Text copied: Example title'));
        expect(writeText).toHaveBeenCalledWith('Example title');
    } finally {
        success.mockRestore();
        vi.unstubAllGlobals();
        root.unmount();
        container.remove();
    }
});
