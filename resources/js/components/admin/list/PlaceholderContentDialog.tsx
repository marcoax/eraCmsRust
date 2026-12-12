import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { generateItems } from './placeholderContent';

type Props = {
    url: string;
    label: string;
    icon: string;
    disabled: boolean;
    onGenerated: () => void;
};

export default function PlaceholderContentDialog({ url, label, icon, disabled, onGenerated }: Props) {
    const { t } = useTranslation('admin');
    const dialog = useRef<HTMLDialogElement>(null);
    const [quantity, setQuantity] = useState(5);
    const [size, setSize] = useState('medium');
    const [pending, setPending] = useState(false);
    const [progress, setProgress] = useState<{ done: number; total: number }>();
    const [error, setError] = useState<string>();

    function open() {
        setError(undefined);
        setProgress(undefined);
        dialog.current?.showModal();
    }

    async function generate() {
        if (pending) return;
        setPending(true);
        setError(undefined);
        let completed = 0;
        setProgress({ done: 0, total: quantity });
        try {
            const failure = await generateItems(url, size, quantity, (done) => {
                completed = done;
                setProgress({ done, total: quantity });
            });
            if (failure) setError(t(`placeholderContent.${failure}`));
            else dialog.current?.close();
        } catch {
            setError(t('placeholderContent.failed'));
        } finally {
            setPending(false);
            if (completed) onGenerated();
        }
    }

    return (
        <>
            <button
                type="button"
                className="btn btn-outline"
                data-role="placeholder-content"
                disabled={disabled}
                aria-label={label}
                onClick={open}
            >
                <i className={`fa-solid ${icon}`} aria-hidden="true" />
                <span className="max-md:sr-only">{label}</span>
            </button>
            <dialog
                ref={dialog}
                className="modal-dialog modal-content top-1/2 max-w-md -translate-y-1/2 not-open:hidden"
                aria-labelledby="placeholder-title"
                onCancel={(event) => {
                    if (pending) event.preventDefault();
                }}
                onClick={(event) => {
                    if (!pending && event.target === event.currentTarget) dialog.current?.close();
                }}
            >
                <div className="modal-header">
                    <h2 className="modal-title" id="placeholder-title">
                        {t('placeholderContent.title')}
                    </h2>
                    <button
                        type="button"
                        className="btn-close size-[44px]"
                        disabled={pending}
                        aria-label={t('list.close')}
                        onClick={() => dialog.current?.close()}
                    />
                </div>
                <div className="modal-body flex flex-col gap-3">
                    <p className="m-0 text-sm text-muted-foreground">{t('placeholderContent.intro')}</p>
                    <label htmlFor="placeholder-quantity">{t('placeholderContent.quantity')}</label>
                    <select
                        id="placeholder-quantity"
                        className="form-select"
                        disabled={pending}
                        value={quantity}
                        onChange={(event) => setQuantity(Number(event.target.value))}
                    >
                        {[5, 10, 15].map((value) => (
                            <option key={value}>{value}</option>
                        ))}
                    </select>
                    <label htmlFor="placeholder-size">{t('placeholderContent.size')}</label>
                    <select
                        id="placeholder-size"
                        className="form-select"
                        disabled={pending}
                        value={size}
                        onChange={(event) => setSize(event.target.value)}
                    >
                        {(['small', 'medium', 'large'] as const).map((value) => (
                            <option key={value} value={value}>
                                {t(`placeholderContent.sizes.${value}`)}
                            </option>
                        ))}
                    </select>
                    {progress && (
                        <p className="m-0" role="status">
                            {t('placeholderContent.progress', progress)}
                        </p>
                    )}
                    {error && (
                        <p className="alert alert-danger m-0" role="alert">
                            {error}
                        </p>
                    )}
                </div>
                <div className="modal-footer p-4">
                    <button type="button" className="btn btn-primary" disabled={pending} onClick={generate}>
                        {t('placeholderContent.generate')}
                    </button>
                </div>
            </dialog>
        </>
    );
}
