// Port of eraCmsPhp resources/js/components/admin/AdminImagePreview.vue with ui/dialog/DialogContent.vue: an image
// previewed in a dialog without leaving the edit page, opened from its thumbnail or from the eye. The native <dialog>
// keeps the focus inside, closes on Escape and gives the focus back; a click on its backdrop closes it too. It lives
// in <body>, out of reach of the styles of the field that opens it.
import { type MouseEvent, type ReactNode, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

/** The thumbnail only decorates the button, which `label` names. */
const DECORATIVE = '';

type Props = {
    src: string;
    title: string;
    label: string;
    closeLabel: string;
    /** Shows this image as the trigger instead of the eye icon. */
    thumbnail?: string;
    /** A trigger drawn as a button of a toolbar, its content in place of the eye icon. */
    trigger?: { className: string; content: ReactNode };
};

export default function AdminImagePreview({ src, title, label, closeLabel, thumbnail, trigger }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <>
            <button
                type="button"
                aria-label={label}
                title={trigger ? undefined : label}
                className={trigger?.className ?? (thumbnail ? 'shrink-0 cursor-zoom-in rounded-md' : undefined)}
                onClick={() => setOpen(true)}
            >
                {trigger ? (
                    trigger.content
                ) : thumbnail ? (
                    <img
                        src={thumbnail}
                        alt={DECORATIVE}
                        className="block size-10 rounded-md border border-input object-cover"
                    />
                ) : (
                    <i className="fa-solid fa-eye" aria-hidden="true" />
                )}
            </button>
            {open &&
                createPortal(
                    <PreviewDialog src={src} title={title} closeLabel={closeLabel} onClose={() => setOpen(false)} />,
                    document.body,
                )}
        </>
    );
}

function PreviewDialog({
    src,
    title,
    closeLabel,
    onClose,
}: Pick<Props, 'src' | 'title' | 'closeLabel'> & { onClose: () => void }) {
    const dialog = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        dialog.current?.showModal();
    }, []);

    /** The dialog box fills the element, so a click landing on the element itself is on the backdrop. */
    function closeOnBackdrop(event: MouseEvent<HTMLDialogElement>) {
        if (event.target === event.currentTarget) dialog.current?.close();
    }

    return (
        <dialog
            ref={dialog}
            aria-label={title}
            className="modal-dialog modal-content top-1/2 max-w-5xl -translate-y-1/2"
            onClick={closeOnBackdrop}
            onClose={onClose}
        >
            <div className="modal-header">
                <h2 className="modal-title min-w-0 truncate">{title}</h2>
                <button
                    type="button"
                    className="btn-close size-[44px]"
                    aria-label={closeLabel}
                    onClick={() => dialog.current?.close()}
                />
            </div>
            <div className="modal-body">
                <img
                    src={src}
                    alt={title}
                    className="mx-auto block max-h-[calc(100dvh-10rem)] max-w-full object-contain"
                />
            </div>
        </dialog>
    );
}
