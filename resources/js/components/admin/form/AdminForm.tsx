// Port of eraCmsPhp Admin/AdminForm.php `initForm` with admin/inputs/container.blade.php and label.blade.php:
// any section's field declaration drawn in rows of a 12-column grid, a label beside each control and its error below it.
import type { ComponentType } from 'react';
import { useTranslation } from 'react-i18next';
import CheckboxField from './CheckboxField';
import ClearableInputField from './ClearableInputField';
import ColourField from './ColourField';
import InputField from './InputField';
import LinkField from './LinkField';
import ParentTreeField from './ParentTreeField';
import ReadOnlyField from './ReadOnlyField';
import RichTextField from './RichTextField';
import SortField from './SortField';
import type { FieldKind, FieldProps, FieldValue, FormField } from './types';

type KindDrawing = {
    component: ComponentType<FieldProps>;
    /** Whether the control carries the field id, so the label can point at it; the others are named by the label. */
    labelFor: boolean;
    /** The hint under the label (`extraMsg`). */
    hint?: 'form.linkHelp';
};

/** One React component per Field Kind: a new kind adds its entry here and its variant to `FieldKind` in src/admin_form.rs. */
const FIELD_KINDS: Record<FieldKind, KindDrawing> = {
    readOnly: { component: ReadOnlyField, labelFor: true },
    input: { component: InputField, labelFor: true },
    clearableInput: { component: ClearableInputField, labelFor: true },
    colour: { component: ColourField, labelFor: true },
    link: { component: LinkField, labelFor: true, hint: 'form.linkHelp' },
    sort: { component: SortField, labelFor: true },
    checkbox: { component: CheckboxField, labelFor: false },
    parentTree: { component: ParentTreeField, labelFor: true },
    richText: { component: RichTextField, labelFor: false },
};

const REQUIRED_MARK = '*';
const SPACE = ' ';
const inParentheses = (text: string) => `(${text})`;

const LABEL_CLASS =
    'col-span-12 sm:col-span-3 lg:col-span-2 sm:flex sm:flex-col sm:items-end sm:justify-center sm:text-right';
const CONTROL_CLASS = 'col-span-12 sm:col-span-9 lg:col-span-10';

export type AdminFormValues = Record<string, FieldValue>;

/** Fields sharing a row: all but a closing field open one, all but an opening field close it, as the container does. */
function rowsOf(fields: FormField[]): FormField[][] {
    const rows: FormField[][] = [];
    let open: FormField[] | null = null;
    for (const field of fields) {
        if (open === null || field.rowItem !== 'stop') {
            open = [];
            rows.push(open);
        }
        open.push(field);
        if (field.rowItem !== 'start') open = null;
    }
    return rows;
}

export default function AdminForm({
    fields,
    values,
    errors,
    onChange,
}: {
    fields: FormField[];
    values: AdminFormValues;
    errors: Partial<Record<string, string>>;
    onChange: (key: string, value: FieldValue) => void;
}) {
    const { t, i18n } = useTranslation('admin');
    const message = (error: string) => (i18n.exists(error, { ns: 'admin' }) ? String(t(error as 'form.save')) : error);

    return rowsOf(fields).map((row) => (
        <div key={row[0].key} className="grid grid-cols-12 gap-x-6 cssRow mb-3">
            {row.map((field) => {
                const { component: Field, labelFor, hint } = FIELD_KINDS[field.kind];
                const id = `field-${field.key}`;
                const label = String(t(field.label as 'form.save'));
                const error = errors[field.key];
                const errorId = error ? `${field.key}-error` : undefined;

                return [
                    <div key={`${field.key}-label`} className={LABEL_CLASS}>
                        <label id={`${id}-label`} htmlFor={labelFor ? id : undefined} className="form-label sm:mb-0">
                            {label}
                            {field.required && SPACE}
                            {field.required && <mark aria-hidden="true">{REQUIRED_MARK}</mark>}
                            {hint && (
                                <>
                                    <br />
                                    <span className="text-[0.875em] extraMsg">{inParentheses(t(hint))}</span>
                                </>
                            )}
                        </label>
                    </div>,
                    <div key={`${field.key}-control`} className={field.width ?? CONTROL_CLASS}>
                        <Field
                            field={field}
                            name={field.key}
                            id={id}
                            labelId={`${id}-label`}
                            label={label}
                            value={values[field.key] ?? null}
                            onChange={(value) => onChange(field.key, value)}
                            required={field.required}
                            invalid={Boolean(error)}
                            errorId={errorId}
                        />
                        {error && (
                            <p id={errorId} className="mt-1 text-[13px] text-destructive">
                                {message(error)}
                            </p>
                        )}
                    </div>,
                ];
            })}
        </div>
    ));
}
