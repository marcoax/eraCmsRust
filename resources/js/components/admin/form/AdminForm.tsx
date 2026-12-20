// Port of eraCmsPhp Admin/AdminForm.php `initForm` with admin/inputs/container.blade.php and label.blade.php:
// any section's field declaration drawn in rows of a 12-column grid, a label beside each control and its error below it.
// With more than one Website Locale the per-locale fields go into one panel per locale behind a selector, as
// AdminFormLanguageSection with admin/inputs/locale_tabs.blade.php and components/admin/LocaleTabs.vue.
import type { ComponentType, CSSProperties, KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import CheckboxField from './CheckboxField';
import ClearableInputField from './ClearableInputField';
import CodeGeneratorField from './CodeGeneratorField';
import ColourField from './ColourField';
import CopyableInputField from './CopyableInputField';
import CoordinatesField from './CoordinatesField';
import CountedTextField from './CountedTextField';
import DateField from './DateField';
import DateRangeField from './DateRangeField';
import FieldTip from './FieldTip';
import ImageCropField from './ImageCropField';
import MediaUploadField from './MediaUploadField';
import TextareaField from './TextareaField';
import InputField from './InputField';
import LinkField from './LinkField';
import ParentTreeField from './ParentTreeField';
import PasswordField from './PasswordField';
import PasswordGeneratorField from './PasswordGeneratorField';
import ReadOnlyField from './ReadOnlyField';
import RelationCheckboxesField from './RelationCheckboxesField';
import RichTextField from './RichTextField';
import SearchableSelectField from './SearchableSelectField';
import SortField from './SortField';
import SwitchField from './SwitchField';
import TimeField from './TimeField';
import type { FieldKind, FieldProps, FieldValue, FormField, FormTab } from './types';

type KindDrawing = {
    component: ComponentType<FieldProps>;
    /** Whether the control carries the field id, so the label can point at it; the others are named by the label. */
    labelFor: boolean;
    /** The hint under the label, unless the field declares its own `extraMsg`. */
    hint?: 'form.linkHelp' | 'form.codeHelp';
    /** Draws its own label across the whole row (`is_full_component`). */
    fullRow?: boolean;
    /** Places its errors under its own controls. */
    ownsErrors?: boolean;
};

/** One React component per Field Kind: a new kind adds its entry here and its variant to `FieldKind` in src/admin_form/fields.rs. */
const FIELD_KINDS: Record<FieldKind, KindDrawing> = {
    readOnly: { component: ReadOnlyField, labelFor: true },
    textarea: { component: TextareaField, labelFor: true },
    email: { component: InputField, labelFor: true },
    password: { component: PasswordField, labelFor: true },
    multipleSelect: { component: SearchableSelectField, labelFor: true },
    textSelect: { component: ParentTreeField, labelFor: true },
    input: { component: InputField, labelFor: true },
    copyableInput: { component: CopyableInputField, labelFor: true },
    codeGenerator: { component: CodeGeneratorField, labelFor: true, hint: 'form.codeHelp' },
    passwordGenerator: { component: PasswordGeneratorField, labelFor: true },
    clearableInput: { component: ClearableInputField, labelFor: true },
    colour: { component: ColourField, labelFor: true },
    link: { component: LinkField, labelFor: true, hint: 'form.linkHelp' },
    integer: { component: SortField, labelFor: true },
    decimal: { component: SortField, labelFor: true },
    checkbox: { component: CheckboxField, labelFor: false },
    select: { component: ParentTreeField, labelFor: true },
    searchableSelect: { component: SearchableSelectField, labelFor: true },
    parentTree: { component: ParentTreeField, labelFor: true },
    relationCheckboxes: { component: RelationCheckboxesField, labelFor: false },
    richText: { component: RichTextField, labelFor: false },
    countedText: { component: CountedTextField, labelFor: true },
    switch: { component: SwitchField, labelFor: true, fullRow: true },
    documentUpload: { component: MediaUploadField, labelFor: false },
    imageUpload: { component: MediaUploadField, labelFor: false },
    imageCrop: { component: ImageCropField, labelFor: false, ownsErrors: true },
    date: { component: DateField, labelFor: true },
    dateRange: { component: DateRangeField, labelFor: true, ownsErrors: true },
    time: { component: TimeField, labelFor: true },
    coordinates: { component: CoordinatesField, labelFor: false, ownsErrors: true },
};

/** The key of the second control a field posts beside its own: a range's end date, a position's longitude or a new
 * crop. */
function pairedKey(field: FormField): string | undefined {
    return field.end ?? field.lng ?? field.cropped;
}

/** The tabs of the form page in their order, as edit-form.blade.php. */
export const FORM_TABS: FormTab[] = ['content', 'seo'];

const REQUIRED_MARK = '*';
const SPACE = ' ';
const inParentheses = (text: string) => `(${text})`;

const LABEL_CLASS =
    'col-span-12 sm:col-span-3 lg:col-span-2 sm:flex sm:flex-col sm:items-end sm:justify-center sm:text-right';
const CONTROL_CLASS = 'col-span-12 sm:col-span-9 lg:col-span-10';

/** A form's values as they are posted: the Secondary Locale panel nests its fields under `secondary`. */
export type AdminFormValues = Record<string, FieldValue | Record<string, FieldValue>>;

type Errors = Partial<Record<string, string>>;

/** The display names of the Website Locales, as `app.locales` in eraCms PHP. */
const LOCALE_NAMES: Record<string, string> = { en: 'English', it: 'Italiano' };

/** The classes of reka-ui's tabs in eraCmsPhp components/admin/ui/tabs (segmented variant) merged with LocaleTabs.vue's. */
/** The language selector with its panels, in a card of its own when it has a heading. */
const LOCALE_SECTION = {
    plain: { root: 'flex flex-col gap-4', selector: 'flex min-w-0', panels: 'flex min-w-0 flex-col gap-4' },
    card: {
        root: 'flex flex-col gap-0 rounded-lg border border-input bg-card',
        selector: 'flex min-w-0 border-b border-input px-4 py-3',
        panels: 'flex min-w-0 flex-col gap-4 p-4',
    },
};
const LOCALE_LIST_CLASS =
    'flex items-center gap-0.5 rounded-md border border-input bg-card p-[3px] max-w-full overflow-x-auto';
const LOCALE_TRIGGER_CLASS =
    'flex cursor-pointer items-center justify-center gap-2 rounded-sm font-medium whitespace-nowrap text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring disabled:cursor-wait disabled:opacity-60 data-[state=active]:bg-accent data-[state=active]:font-semibold data-[state=active]:text-accent-foreground min-w-[44px] shrink-0 px-3 text-xs h-[44px] sm:h-9 sm:min-w-0 md:h-9 any-pointer-coarse:h-[44px] any-pointer-coarse:min-w-[44px]';
const LOCALE_PANEL_CLASS =
    'flex-1 [.card>&]:p-0 data-[state=inactive]:hidden focus-visible:outline-2 focus-visible:outline-ring p-0';

/** The posted name of a field in the `index`-th locale panel: the Primary Locale's keeps its key. */
function nameIn(index: number, key: string): string {
    return index === 0 ? key : `secondary.${key}`;
}

function valueAt(values: AdminFormValues, name: string): FieldValue {
    const [key, nested] = name.split('.');
    const value = values[key];
    if (nested === undefined) return (value as FieldValue) ?? null;
    return value !== null && typeof value === 'object' && !Array.isArray(value) ? (value[nested] ?? null) : null;
}

function rowsOf(fields: FormField[]): FormField[][] {
    const rows: FormField[][] = [];
    let open: FormField[] | null = null;
    for (const field of fields) {
        if (field.row !== undefined) {
            const previous = rows.at(-1);
            if (previous?.[0].row === field.row) previous.push(field);
            else rows.push([field]);
            open = null;
            continue;
        }
        // Older forms delimit a shared row with start, column and stop.
        if (open === null || (field.rowItem !== 'stop' && field.rowItem !== 'column')) {
            open = [];
            rows.push(open);
        }
        open.push(field);
        if (field.rowItem !== 'start' && field.rowItem !== 'column') open = null;
    }
    return rows;
}

/** A row holding both panel fields and other fields would lose half of itself to the panels, so each of its fields takes a row of its own. */
function withoutSplitRows(fields: FormField[], inPanels: (field: FormField) => boolean): FormField[] {
    const split = new Set<string>();
    let row: FormField[] = [];
    for (const field of fields) {
        if (field.rowItem === null) continue;
        row = field.rowItem === 'start' ? [field] : [...row, field];
        if (field.rowItem !== 'stop') continue;
        const inside = row.filter(inPanels).length;
        if (inside > 0 && inside < row.length) row.forEach((rowField) => split.add(rowField.key));
    }
    return fields.map((field) => (split.has(field.key) ? { ...field, rowItem: null } : field));
}

/** A field as drawn: its posted name and the locale panel holding it, if any. */
type Placed = { field: FormField; name: string; locale: string | null };

type Part = { kind: 'fields'; fields: Placed[] } | { kind: 'panels'; panels: { locale: string; fields: Placed[] }[] };

/** The form in page order: the panels take the place of the first per-locale field, the other fields keep theirs. */
function partsOf(fields: FormField[], locales: string[]): Part[] {
    if (locales.length < 2)
        return [{ kind: 'fields', fields: fields.map((field) => ({ field, name: field.key, locale: null })) }];

    const spec = withoutSplitRows(fields, (field) => field.perLocale);
    const inPanels = spec.filter((field) => field.perLocale);
    const parts: Part[] = [];
    for (const field of spec) {
        if (field.perLocale) {
            if (field !== inPanels[0]) continue;
            parts.push({
                kind: 'panels',
                panels: locales.map((locale, index) => ({
                    locale,
                    fields: inPanels.map((panelField) => ({
                        field:
                            index === 0
                                ? panelField
                                : { ...panelField, required: panelField.requiredInSecondary ?? false },
                        name: nameIn(index, panelField.key),
                        locale,
                    })),
                })),
            });
            continue;
        }
        const last = parts.at(-1);
        const placed = { field, name: field.key, locale: null };
        if (last?.kind === 'fields') last.fields.push(placed);
        else parts.push({ kind: 'fields', fields: [placed] });
    }
    return parts;
}

function placedIn(parts: Part[]): Placed[] {
    return parts.flatMap((part) =>
        part.kind === 'fields' ? part.fields : part.panels.flatMap((panel) => panel.fields),
    );
}

/**
 * Where a refused save sends the Admin User, as eraCms PHP `showFieldErrors` with `revealField` in admin/field-errors.ts:
 * the first refused field in page order takes the focus, its locale panel shown first when it sits in one.
 */
export function firstError(
    fields: FormField[],
    locales: string[],
    errors: Errors,
): { tab: FormTab; locale: string | null; id: string } | null {
    for (const tab of FORM_TABS) {
        const inTab = fields.filter((field) => field.tab === tab);
        for (const placed of placedIn(partsOf(inTab, locales))) {
            const { end, lng, cropped } = placed.field;
            // A position has one control to focus, its address search, whichever coordinate is refused; a crop, its dropzone.
            const refused =
                [placed.name, end].find((name) => name && errors[name]) ??
                ([lng, cropped].some((name) => name && errors[name]) ? placed.name : undefined);
            if (refused) return { tab, locale: placed.locale, id: `field-${refused}` };
        }
    }
    return null;
}

export default function AdminForm({
    tab,
    heading,
    fields,
    values,
    errors,
    locales,
    active,
    onLocaleChange,
    onChange,
}: {
    /** The form page's tab drawn: it tells apart the ids of each tab's language selector. */
    tab: FormTab;
    /** The title and description of the card that holds the language selector, as LocaleTabs.vue's `heading`. */
    heading?: { title: string; description: string };
    fields: FormField[];
    values: AdminFormValues;
    errors: Errors;
    /** The Website Locales, the Primary Locale first. */
    locales: string[];
    /** The locale whose panel is shown. */
    active: string;
    onLocaleChange: (locale: string) => void;
    onChange: (name: string, value: FieldValue) => void;
}) {
    const { t } = useTranslation('admin');
    const parts = partsOf(fields, locales);
    const drawn = parts.map((part) =>
        part.kind === 'fields' ? (
            <FieldRows
                key={part.fields[0].name}
                fields={part.fields}
                values={values}
                errors={errors}
                onChange={onChange}
            />
        ) : (
            part.panels.map(({ locale, fields: panelFields }) => (
                <div
                    key={locale}
                    role="tabpanel"
                    id={`locale-panel-${tab}-${locale}`}
                    aria-labelledby={`locale-tab-${tab}-${locale}`}
                    data-state={locale === active ? 'active' : 'inactive'}
                    data-slot="tabs-content"
                    data-tab-value={locale}
                    lang={locale}
                    tabIndex={0}
                    className={LOCALE_PANEL_CLASS}
                >
                    <FieldRows fields={panelFields} values={values} errors={errors} onChange={onChange} />
                </div>
            ))
        ),
    );

    if (!parts.some((part) => part.kind === 'panels')) return drawn;

    function onSelectorKey(event: KeyboardEvent<HTMLDivElement>) {
        const index = locales.indexOf(active);
        const next = {
            ArrowRight: index + 1,
            ArrowLeft: index - 1,
            Home: 0,
            End: locales.length - 1,
        }[event.key];
        if (next === undefined) return;
        event.preventDefault();
        const locale = locales[(next + locales.length) % locales.length];
        onLocaleChange(locale);
        document.getElementById(`locale-tab-${tab}-${locale}`)?.focus();
    }

    const section = heading ? LOCALE_SECTION.card : LOCALE_SECTION.plain;

    return (
        <div data-slot="tabs" className={section.root}>
            {heading && (
                <div className="flex min-w-0 flex-wrap items-start justify-between gap-3 px-4 pt-4">
                    <div className="flex min-w-0 flex-col gap-1">
                        <h2 className="m-0 text-base font-semibold text-foreground">{heading.title}</h2>
                        <p className="m-0 text-sm text-muted-foreground">{heading.description}</p>
                    </div>
                </div>
            )}
            <div className={section.selector}>
                <div
                    role="tablist"
                    aria-label={t('form.locale')}
                    aria-orientation="horizontal"
                    data-slot="tabs-list"
                    className={LOCALE_LIST_CLASS}
                    onKeyDown={onSelectorKey}
                >
                    {locales.map((locale) => (
                        <button
                            key={locale}
                            type="button"
                            role="tab"
                            id={`locale-tab-${tab}-${locale}`}
                            aria-selected={locale === active}
                            aria-controls={`locale-panel-${tab}-${locale}`}
                            data-state={locale === active ? 'active' : 'inactive'}
                            data-slot="tabs-trigger"
                            data-tab-value={locale}
                            tabIndex={locale === active ? 0 : -1}
                            title={LOCALE_NAMES[locale] ?? locale}
                            className={LOCALE_TRIGGER_CLASS}
                            onClick={() => onLocaleChange(locale)}
                        >
                            <span className="font-mono uppercase">{locale}</span>
                        </button>
                    ))}
                </div>
            </div>
            <div className={section.panels}>{drawn}</div>
        </div>
    );
}

function FieldRows({
    fields,
    values,
    errors,
    onChange,
}: {
    fields: Placed[];
    values: AdminFormValues;
    errors: Errors;
    onChange: (name: string, value: FieldValue) => void;
}) {
    const { t, i18n } = useTranslation('admin');
    const message = (error: string) => (i18n.exists(error, { ns: 'admin' }) ? String(t(error as 'form.save')) : error);
    const placedBy = new Map(fields.map((placed) => [placed.field, placed]));

    return rowsOf(fields.map((placed) => placed.field)).map((row) => (
        <div
            key={placedBy.get(row[0])!.name}
            className={
                row[0].row === undefined
                    ? 'grid grid-cols-12 gap-x-6 cssRow mb-3'
                    : 'grid grid-cols-12 gap-x-6 gap-y-3 items-start cssRow mb-3'
            }
        >
            {row.map((field) => {
                const { name } = placedBy.get(field)!;
                const { component: Field, labelFor, hint, fullRow, ownsErrors } = FIELD_KINDS[field.kind];
                const id = `field-${name}`;
                const label = String(t(field.label as 'form.save'));
                const extraMsg = field.extraMsg ?? hint;
                const error = errors[name];
                const errorId = error ? `${name}-error` : undefined;
                const tipId = field.tip ? `${id}-help` : undefined;
                const drawError = (text: string | undefined, messageId: string | undefined) =>
                    text && (
                        <p id={messageId} className="mt-1 text-[13px] text-destructive">
                            {message(text)}
                        </p>
                    );
                const errorMessage = drawError(error, errorId);
                const paired = pairedKey(field);
                const pairedError = paired ? errors[paired] : undefined;
                const pairedControl = paired
                    ? {
                          name: paired,
                          id: `field-${paired}`,
                          value: valueAt(values, paired),
                          onChange: (value: FieldValue) => onChange(paired, value),
                          invalid: Boolean(pairedError),
                          errorId: pairedError ? `${paired}-error` : undefined,
                          error: drawError(pairedError, pairedError ? `${paired}-error` : undefined),
                      }
                    : undefined;
                const control = (
                    <Field
                        field={field}
                        name={name}
                        id={id}
                        labelId={`${id}-label`}
                        label={label}
                        value={valueAt(values, name)}
                        onChange={(value) => onChange(name, value)}
                        required={field.required}
                        invalid={Boolean(error)}
                        errorId={errorId}
                        tipId={tipId}
                        error={errorMessage}
                        paired={pairedControl}
                    />
                );

                const content = fullRow ? (
                    <div key={`${name}-control`} className="col-span-12">
                        {control}
                        {errorMessage}
                    </div>
                ) : (
                    [
                        <div
                            key={`${name}-label`}
                            className={
                                field.row === undefined ? LABEL_CLASS : 'col-span-12 md:col-span-4 md:text-right'
                            }
                        >
                            {field.tip && tipId && <FieldTip id={tipId} text={String(t(field.tip as 'form.save'))} />}
                            <label
                                id={`${id}-label`}
                                htmlFor={labelFor ? id : undefined}
                                className="form-label sm:mb-0"
                            >
                                {label}
                                {field.required && SPACE}
                                {field.required && <mark aria-hidden="true">{REQUIRED_MARK}</mark>}
                                {extraMsg && (
                                    <>
                                        <br />
                                        <span className="text-[0.875em] extraMsg">
                                            {inParentheses(t(extraMsg as 'form.save'))}
                                        </span>
                                    </>
                                )}
                            </label>
                        </div>,
                        <div
                            key={`${name}-control`}
                            className={
                                field.row === undefined ? (field.width ?? CONTROL_CLASS) : 'col-span-12 md:col-span-8'
                            }
                        >
                            {control}
                            {!ownsErrors && errorMessage}
                        </div>,
                    ]
                );
                if (field.row === undefined) return content;
                return (
                    <div
                        key={name}
                        className="col-span-12 grid min-w-0 grid-cols-12 content-start gap-x-3 break-words md:col-span-(--span)"
                        style={{ '--span': field.span ?? 12 } as CSSProperties}
                    >
                        {content}
                    </div>
                );
            })}
        </div>
    ));
}
