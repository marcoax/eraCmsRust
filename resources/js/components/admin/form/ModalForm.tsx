// A record created, edited or copied in a modal over the page, any record whose handler answers a `ModalForm` (src/admin_form/mod.rs). It
// keeps its own values and saves by itself: the form of the page beneath never sees them.
import { type FormEvent, useState } from 'react';
import { flushSync } from 'react-dom';
import { useTranslation } from 'react-i18next';
import { notifyAdmin } from '../AdminNotifier';
import { leaveIfSessionEnded } from '../leaveIfSessionEnded';
import ModalDialog from '../ModalDialog';
import { xsrfToken } from '../xsrfToken';
import { type AdminFormValues, type Errors, firstError } from './AdminForm';
import ModalFields, { MODAL_ID_PREFIX } from './ModalFields';
import type { FieldValue, FormField } from './types';

export type ModalFormData = {
    fields: FormField[];
    values: AdminFormValues;
    /** The Website Locales, the Primary Locale first. */
    locales: string[];
};

/** What the modal does with the record: a copy is saved as a new one. */
export type ModalFormAction = 'create' | 'edit' | 'copy';

const HEADINGS = {
    create: { titled: 'form.modalCreateTitle', untitled: 'form.modalCreateTitle' },
    edit: { titled: 'form.modalRecordTitle', untitled: 'form.modalTitle' },
    copy: { titled: 'form.modalCopyTitle', untitled: 'form.modalCopyTitle' },
} as const;

const FORM_ID = `${MODAL_ID_PREFIX}form`;

/** Reads the form at `url`; `null` when it cannot be opened. */
export async function loadModalForm(url: string): Promise<ModalFormData | null> {
    try {
        const response = await fetch(url, { headers: { Accept: 'application/json' } });
        if (leaveIfSessionEnded(response.status) || !response.ok) return null;
        return (await response.json()) as ModalFormData;
    } catch {
        return null;
    }
}

function withValue(values: AdminFormValues, name: string, value: FieldValue): AdminFormValues {
    const [key, locale, nested] = name.split('.');
    if (nested === undefined) return { ...values, [key]: value };
    const panels = values[key] as Record<string, Record<string, FieldValue>> | undefined;

    return { ...values, [key]: { ...panels, [locale]: { ...panels?.[locale], [nested]: value } } };
}

export default function ModalForm<Saved>({
    form,
    url,
    action = 'edit',
    model,
    recordTitle,
    onSaved,
    onClose,
}: {
    form: ModalFormData;
    /** Where the form saves. */
    url: string;
    action?: ModalFormAction;
    /** What is edited, before the record's title in the heading. */
    model: string;
    /** The title of the record in the list, or of the source of a copy. Without it the heading follows the form's own. */
    recordTitle?: string;
    /** Receives what the server answered; the modal stays open until `onClose`. */
    onSaved: (saved: Saved) => void;
    onClose: () => void;
}) {
    const { t } = useTranslation('admin');
    const { fields, locales } = form;
    const [values, setValues] = useState(form.values);
    const [errors, setErrors] = useState<Errors>({});
    const [locale, setLocale] = useState(locales[0]);
    const [saving, setSaving] = useState(false);

    function refuse(refused: Errors) {
        const first = firstError(fields, locales, refused);
        // The field must be enabled, and its locale shown, before it can take the focus.
        flushSync(() => {
            setSaving(false);
            setErrors(refused);
            if (first?.locale) setLocale(first.locale);
        });
        if (first) document.getElementById(`${MODAL_ID_PREFIX}${first.id}`)?.focus();
    }

    async function save() {
        setSaving(true);
        setErrors({});
        try {
            const response = await fetch(url, {
                method: action === 'edit' ? 'PUT' : 'POST',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': xsrfToken(),
                },
                body: JSON.stringify(values),
            });
            if (leaveIfSessionEnded(response.status)) return;
            if (response.ok) {
                onSaved((await response.json()) as Saved);
            } else if (response.status === 422) {
                const { errors: refused } = (await response.json()) as { errors: Record<string, string[]> };
                refuse(Object.fromEntries(Object.entries(refused).map(([name, [message]]) => [name, message])));
            } else {
                notifyAdmin(t('list.requestFailed'), 'error');
            }
        } catch {
            notifyAdmin(t('list.requestFailed'), 'error');
        } finally {
            setSaving(false);
        }
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        // React bubbles the event through the portal, up to the form of the page.
        event.stopPropagation();
        if (!saving) void save();
    }

    const title = recordTitle ?? (typeof values.title === 'string' ? values.title : '');

    return (
        <ModalDialog
            title={t(HEADINGS[action][title ? 'titled' : 'untitled'], { model, title })}
            locked={saving}
            onClose={onClose}
            footer={
                <>
                    <button
                        type="button"
                        className="btn btn-outline max-md:h-[48px] max-md:flex-1"
                        disabled={saving}
                        onClick={onClose}
                    >
                        {t('list.cancel')}
                    </button>
                    <button
                        type="submit"
                        form={FORM_ID}
                        className="btn btn-primary h-[38px] gap-2 px-[18px] font-medium tracking-normal normal-case max-md:h-[48px] max-md:flex-1"
                        disabled={saving}
                    >
                        {t('form.save')}
                    </button>
                </>
            }
        >
            <form id={FORM_ID} noValidate aria-busy={saving} inert={saving} onSubmit={submit}>
                <ModalFields
                    fields={fields}
                    values={values}
                    errors={errors}
                    locales={locales}
                    active={locale}
                    onLocaleChange={setLocale}
                    onChange={(name, value) => setValues((current) => withValue(current, name, value))}
                />
            </form>
        </ModalDialog>
    );
}
