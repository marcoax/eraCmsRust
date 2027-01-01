// The dialog of the admin's modal forms, a sheet at the bottom of a phone's screen. It lives in <body>, out of the form
// of the page that opens it. Not a native <dialog>: that would cover the toasts and the calendars, which are drawn in
// <body> too.
import { type MouseEvent, type ReactNode, useEffect, useEffectEvent, useId, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';

const FOCUSABLE = ':is(a[href], button, input:not([type="hidden"]), select, textarea, [tabindex="0"]):not(:disabled)';

type Props = {
    title: string;
    footer: ReactNode;
    /** Keeps the dialog open while it saves: Escape, the backdrop and its X do nothing. */
    locked?: boolean;
    onClose: () => void;
    children: ReactNode;
};

export default function ModalDialog({ title, footer, locked = false, onClose, children }: Props) {
    const { t } = useTranslation('admin');
    const titleId = useId();
    const dialog = useRef<HTMLDivElement>(null);
    const pressedBackdrop = useRef(false);
    const [enlarged, setEnlarged] = useState(false);

    function close() {
        if (!locked) onClose();
    }

    const onKey = useEffectEvent((event: KeyboardEvent) => {
        if (event.defaultPrevented) return;
        if (event.key === 'Escape') close();
        if (event.key === 'Tab') keepFocusInside(event, dialog.current);
    });

    useEffect(() => {
        const opener = document.activeElement as HTMLElement | null;
        const { overflow } = document.body.style;
        const listener = (event: KeyboardEvent) => onKey(event);
        document.addEventListener('keydown', listener);
        document.body.style.overflow = 'hidden';
        dialog.current?.focus();

        return () => {
            document.removeEventListener('keydown', listener);
            document.body.style.overflow = overflow;
            opener?.focus();
        };
    }, []);

    /** A text selection that ends on the backdrop did not start there, and closes nothing. */
    function closeOnBackdrop(event: MouseEvent) {
        if (pressedBackdrop.current && event.target === event.currentTarget) close();
    }

    return createPortal(
        <div
            className="vue-modal-backdrop"
            onMouseDown={(event) => {
                pressedBackdrop.current = event.target === event.currentTarget;
            }}
            onClick={closeOnBackdrop}
        >
            <div
                ref={dialog}
                role="dialog"
                aria-modal="true"
                aria-labelledby={titleId}
                tabIndex={-1}
                className={`vue-modal outline-none ${enlarged ? 'w-full max-w-full' : 'modal-md'}`}
            >
                <div className="vue-modal-handle" aria-hidden="true" />
                <div className="vue-modal-header">
                    <h5 id={titleId} className="vue-modal-header-caption">
                        {title}
                    </h5>
                </div>
                <div className="vue-modal-body gap-3 text-sm">{children}</div>
                <div className="vue-modal-footer grid gap-2">
                    <div className="flex justify-end gap-2">{footer}</div>
                </div>
                <button
                    type="button"
                    className="vue-modal-close"
                    aria-label={t('list.close')}
                    disabled={locked}
                    onClick={close}
                >
                    <i className="fas fa-times" aria-hidden="true" />
                </button>
                <button
                    type="button"
                    className="vue-modal-enlarge"
                    aria-label={t(enlarged ? 'form.collapseModal' : 'form.expandModal')}
                    onClick={() => setEnlarged((current) => !current)}
                >
                    <i className={`fa-solid ${enlarged ? 'fa-minimize' : 'fa-maximize'}`} aria-hidden="true" />
                </button>
            </div>
        </div>,
        document.body,
    );
}

/** Tab goes round the dialog, and comes back to it when the focus was lost to the page. */
function keepFocusInside(event: KeyboardEvent, dialog: HTMLElement | null) {
    if (!dialog) return;
    const controls = [...dialog.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((control) => control.tabIndex >= 0);
    const [first, last] = [controls[0], controls.at(-1)];
    const focused = document.activeElement;
    const isOutside = focused === dialog || (focused !== null && !dialog.contains(focused));
    if (event.shiftKey ? isOutside || focused === first : isOutside || focused === last) {
        event.preventDefault();
        (event.shiftKey ? last : first)?.focus();
    }
}
