// Port of eraCmsPhp components/admin/ModalView/TheModalView.vue with composable/useModalSave.ts: a record edited in a
// modal over the page, any record whose handler answers a `ModalForm` (src/admin_form/mod.rs). It keeps its own values
// and saves by itself: the form of the page beneath never sees them.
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
    const [key, nested] = name.split('.');
    if (nested === undefined) return { ...values, [key]: value };
    return { ...values, [key]: { ...(values[key] as Record<string, FieldValue> | undefined), [nested]: value } };
}

export default function ModalForm<Saved>({
    form,
    url,
    model,
    onSaved,
    onClose,
}: {
    form: ModalFormData;
    /** Where the form saves. */
    url: string;
    /** What is edited, before the record's title in the heading. */
    model: string;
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
        // The field's locale must be shown before the field can take the focus.
        flushSync(() => {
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
                method: 'PUT',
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

    const title = typeof values.title === 'string' ? values.title : '';

    return (
        <ModalDialog
            title={t(title ? 'form.modalRecordTitle' : 'form.modalTitle', { model, title })}
            onClose={onClose}
            footer={
                <>
                    <button type="button" className="btn btn-outline max-md:h-[48px] max-md:flex-1" onClick={onClose}>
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
            <form id={FORM_ID} noValidate aria-busy={saving} onSubmit={submit}>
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
