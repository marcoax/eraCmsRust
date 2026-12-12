// Port of eraCmsPhp components/admin/partial/CopyInputBtnComponent.vue with the copy of CopyableInputComponent.vue: the
// button beside a copyable input in a list cell and in a form, and the notice it shows.
import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from './AdminTooltip';
import { notifyAdmin } from './AdminNotifier';

export default function CopyToClipboardButton({ text }: { text: string }) {
    const { t } = useTranslation('admin');
    const label = t('list.copyToClipboard');
    const { triggerProps, tooltip } = useAdminTooltip(label, { side: 'left' });

    async function copy() {
        try {
            await navigator.clipboard.writeText(text);
            notifyAdmin(t('list.copied', { text }));
        } catch {
            notifyAdmin(t('list.copyFailed'), 'error');
        }
    }

    return (
        <>
            <button
                type="button"
                className="btn-gray input-group-text"
                aria-label={label}
                {...triggerProps}
                onClick={copy}
            >
                <i className="fas fa-clipboard" aria-hidden="true" />
            </button>
            {tooltip}
        </>
    );
}
