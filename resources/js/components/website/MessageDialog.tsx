import { useEffect, useId, useRef } from 'react';
import { useTranslation } from 'react-i18next';

export interface DialogMessage {
    kind: 'success' | 'error';
    text: string;
}

const ICONS = {
    success: 'fa-circle-check text-feedback-success-foreground',
    error: 'fa-circle-xmark text-accent',
};

/** eraCms PHP `notifyAlert`: the outcome of an action, over the page until the visitor closes it. */
export default function MessageDialog({ message, onClose }: { message: DialogMessage; onClose: () => void }) {
    const { t } = useTranslation('website');
    const id = useId();
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    return (
        <dialog
            ref={dialog}
            role="alertdialog"
            aria-labelledby={id}
            onClose={onClose}
            className="m-auto w-[calc(100%-2rem)] max-w-md rounded-card bg-surface p-6 text-center text-base text-surface-foreground shadow-menu backdrop:bg-[#111]/45 md:p-8"
        >
            <i className={`fa-solid text-4xl ${ICONS[message.kind]}`} aria-hidden="true" />
            <p id={id} className="my-5">
                {message.text}
            </p>
            <button
                type="button"
                className="min-h-11 cursor-pointer rounded-xs bg-primary px-6 py-2 font-bold text-white uppercase hover:bg-accent"
                onClick={() => dialog.current?.close()}
            >
                {t('form.close')}
            </button>
        </dialog>
    );
}
