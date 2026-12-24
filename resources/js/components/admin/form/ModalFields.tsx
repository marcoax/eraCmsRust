// Port of eraCmsPhp BaseComponent/BaseForm.vue with ModalMenu, ModalForm/ModalFormField.vue and ModalTranslatableField.vue:
// the fields of a modal form in one 12-column grid, each label above its control. The language selector swaps the
// translated fields in place; the others stay.
import {
    type AdminFormValues,
    type Errors,
    FIELD_KINDS,
    type KindDrawing,
    LocaleSelector,
    nameIn,
    useFieldDrawing,
} from './AdminForm';
import { controlClass, type FieldKind, type FieldProps, type FieldValue, type FormField } from './types';
import { useTranslation } from 'react-i18next';

/** Tells the modal's ids apart from those of the page beneath it. */
export const MODAL_ID_PREFIX = 'modal-';
const PANEL_ID = `${MODAL_ID_PREFIX}locale-panel`;
const tabId = (locale: string) => `${MODAL_ID_PREFIX}locale-tab-${locale}`;

/** The Field Kinds a modal draws in its own way. */
const MODAL_KINDS: Partial<Record<FieldKind, KindDrawing>> = {
    checkbox: { component: ModalSwitch, labelFor: true, fullRow: true },
};

export default function ModalFields({
    fields,
    values,
    errors,
    locales,
    active,
    onLocaleChange,
    onChange,
}: {
    fields: FormField[];
    values: AdminFormValues;
    errors: Errors;
    /** The Website Locales, the Primary Locale first. */
    locales: string[];
    active: string;
    onLocaleChange: (locale: string) => void;
    onChange: (name: string, value: FieldValue) => void;
}) {
    const { t } = useTranslation('admin');
    const draw = useFieldDrawing({ values, errors, onChange }, MODAL_ID_PREFIX);
    const hasLocales = locales.length > 1 && fields.some((field) => field.perLocale);
    const localeIndex = hasLocales ? locales.indexOf(active) : 0;

    return (
        <>
            {hasLocales && (
                <div className="flex flex-wrap items-start justify-end gap-4 pb-4">
                    <LocaleSelector
                        locales={locales}
                        active={active}
                        tabId={tabId}
                        panelId={() => PANEL_ID}
                        onLocaleChange={onLocaleChange}
                    />
                </div>
            )}
            <div
                className="grid grid-cols-12 gap-4"
                {...(hasLocales && { role: 'tabpanel', id: PANEL_ID, 'aria-labelledby': tabId(active) })}
            >
                {fields.map((declared) => {
                    const isSecondary = declared.perLocale && localeIndex > 0;
                    const field = isSecondary
                        ? { ...declared, required: declared.requiredInSecondary ?? false }
                        : declared;
                    const name = nameIn(isSecondary ? localeIndex : 0, field.key);
                    const label = String(t(field.label as 'form.save'));
                    const { fullRow, ...drawn } = draw(
                        { field, name, locale: declared.perLocale ? active : null },
                        MODAL_KINDS[field.kind] ?? FIELD_KINDS[field.kind],
                        isSecondary ? `${label} - ${active.toUpperCase()}` : label,
                    );

                    return (
                        <div
                            key={name}
                            className={field.modalWidth ?? field.width ?? 'col-span-12'}
                            lang={declared.perLocale && hasLocales ? active : undefined}
                        >
                            {!fullRow && drawn.label}
                            {drawn.control}
                            {drawn.error}
                        </div>
                    );
                })}
            </div>
        </>
    );
}

/** A yes or no field as BaseSwitch.vue: the switch, then its label. */
function ModalSwitch(props: FieldProps) {
    return (
        <label className="flex cursor-pointer items-center gap-3" id={props.labelId}>
            <input
                type="checkbox"
                role="switch"
                className={controlClass(props.field, 'form-switch')}
                id={props.id}
                name={props.name}
                checked={props.value === true}
                aria-invalid={props.invalid || undefined}
                aria-describedby={props.errorId}
                onChange={(event) => props.onChange(event.target.checked)}
            />
            <span className="min-w-0 truncate">{props.label}</span>
        </label>
    );
}
