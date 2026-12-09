// Port of eraCmsPhp resources/js/components/admin/NotifierHost.vue, ui/alert-dialog/AlertDialogContent.vue and ui/sonner/AppToaster.vue:
// the toasts and the confirmation dialog of the admin.
import { usePage } from '@inertiajs/react';
import { createContext, useContext, useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Toaster, toast } from 'sonner';

/** What a write flashes: a Label key with its parameters, see `Notice` in src/http/handlers/admin/mod.rs. */
export type AdminNotice = {
    kind: 'success' | 'error';
    label:
        | 'message.dataUpdated'
        | 'message.itemCreated'
        | 'dialog.deletedItems'
        | 'dialog.deletedPartially'
        | 'list.hasChildren';
    params: Record<string, string | number>;
};

export type AdminConfirmation = { title: string; text: string; yes: string; no: string; destructive?: boolean };

type PendingConfirmation = AdminConfirmation & { settle: (isConfirmed: boolean) => void };

const ConfirmContext = createContext<((confirmation: AdminConfirmation) => Promise<boolean>) | null>(null);

/** Asks the Admin User in the notifier dialog; resolves `true` when they accept. */
export function useAdminConfirm() {
    const confirm = useContext(ConfirmContext);
    if (!confirm) {
        throw new Error('useAdminConfirm needs the AdminNotifier of AdminLayout');
    }
    return confirm;
}

export function notifyAdmin(message: string, kind: AdminNotice['kind'] = 'success') {
    if (kind === 'error') {
        toast.error(message);
    } else {
        toast.success(message);
    }
}

/** Rich colors read these variables: they point at the status tokens, as in the PHP admin. */
const statusColors = {
    '--success-bg': 'var(--success)',
    '--success-border': 'var(--success)',
    '--success-text': 'var(--success-foreground)',
    '--error-bg': 'var(--destructive)',
    '--error-border': 'var(--destructive)',
    '--error-text': 'var(--primary-foreground)',
    '--warning-bg': 'var(--warning)',
    '--warning-border': 'var(--warning)',
    '--warning-text': 'var(--warning-foreground)',
    '--info-bg': 'var(--info)',
    '--info-border': 'var(--info)',
    '--info-text': 'var(--info-foreground)',
} as CSSProperties;

export default function AdminNotifier({ children }: { children: ReactNode }) {
    const { t } = useTranslation('admin');
    const { flash } = usePage();
    const [dialog, setDialog] = useState<PendingConfirmation | null>(null);

    useEffect(() => {
        const notice = (flash as { notice?: AdminNotice }).notice;
        if (notice) {
            notifyAdmin(String(t(notice.label, notice.params)), notice.kind);
        }
    }, [flash, t]);

    function confirm(confirmation: AdminConfirmation) {
        return new Promise<boolean>((resolve) => {
            setDialog({
                ...confirmation,
                settle: (isConfirmed) => {
                    setDialog(null);
                    resolve(isConfirmed);
                },
            });
        });
    }

    return (
        <ConfirmContext value={confirm}>
            {children}
            <Toaster
                className="app-toaster"
                position="top-right"
                duration={5000}
                theme="light"
                richColors
                closeButton
                style={statusColors}
            />
            {dialog && <ConfirmDialog dialog={dialog} />}
        </ConfirmContext>
    );
}

function ConfirmDialog({ dialog }: { dialog: PendingConfirmation }) {
    const content = useRef<HTMLDivElement>(null);
    const cancel = useRef<HTMLButtonElement>(null);

    useEffect(() => {
        const opener = document.activeElement as HTMLElement | null;
        cancel.current?.focus();

        return () => opener?.focus();
    }, []);

    function keepFocusInside(event: React.KeyboardEvent) {
        if (event.key === 'Escape') {
            dialog.settle(false);
            return;
        }
        if (event.key !== 'Tab' || !content.current) {
            return;
        }
        const buttons = [...content.current.querySelectorAll<HTMLElement>('button')];
        const edge = event.shiftKey ? buttons[0] : buttons.at(-1);
        if (document.activeElement === edge) {
            event.preventDefault();
            (event.shiftKey ? buttons.at(-1) : buttons[0])?.focus();
        }
    }

    return (
        <>
            <div
                className="fixed inset-0 z-[20010] bg-primary/50 animate-in fade-in-0 motion-reduce:animate-none"
                onClick={() => dialog.settle(false)}
            />
            <div
                ref={content}
                role="alertdialog"
                aria-modal="true"
                aria-labelledby="notifier-title"
                aria-describedby="notifier-text"
                className="fixed top-1/2 left-1/2 z-[20011] flex max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 flex-col gap-4 overflow-y-auto rounded-sm border bg-card p-6 text-card-foreground shadow-lg animate-in fade-in-0 motion-reduce:animate-none"
                onKeyDown={keepFocusInside}
            >
                <h2 id="notifier-title" className="m-0 text-center text-xl">
                    {dialog.title}
                </h2>
                <div id="notifier-text" className="text-center">
                    {dialog.text}
                </div>
                <div className="flex flex-wrap justify-center gap-2">
                    <button
                        type="button"
                        className={`${dialog.destructive ? 'btn btn-danger' : 'btn btn-primary'} notifier-action`}
                        onClick={() => dialog.settle(true)}
                    >
                        {dialog.yes}
                    </button>
                    <button
                        type="button"
                        ref={cancel}
                        className="btn btn-secondary notifier-action"
                        onClick={() => dialog.settle(false)}
                    >
                        {dialog.no}
                    </button>
                </div>
            </div>
        </>
    );
}
