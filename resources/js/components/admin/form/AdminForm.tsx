// Port of eraCmsPhp Admin/AdminForm.php `initForm` with admin/inputs/container.blade.php and label.blade.php:
// any section's field declaration drawn in rows of a 12-column grid, a label beside each control and its error below it.
// With more than one Website Locale the per-locale fields go into one panel per locale behind a selector, as
// AdminFormLanguageSection with admin/inputs/locale_tabs.blade.php and components/admin/LocaleTabs.vue.
import type { ComponentType, KeyboardEvent } from 'react';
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

/** A form's values as they are posted: the Secondary Locale panel nests its fields under `secondary`. */
export type AdminFormValues = Record<string, FieldValue | Record<string, FieldValue>>;

type Errors = Partial<Record<string, string>>;

/** The display names of the Website Locales, as `app.locales` in eraCms PHP. */
const LOCALE_NAMES: Record<string, string> = { en: 'English', it: 'Italiano' };

/** The classes of reka-ui's tabs in eraCmsPhp components/admin/ui/tabs (segmented variant) merged with LocaleTabs.vue's. */
const LOCALE_TABS_CLASS = 'flex flex-col gap-4';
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
    return value !== null && typeof value === 'object' ? (value[nested] ?? null) : null;
}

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
                        // A Secondary Locale text may be left entirely empty: its title is only required once something else is written.
                        field: index === 0 ? panelField : { ...panelField, required: false },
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
 * Where a refused save sends the Admin User: the panel holding an error becomes the active one when the active one
 * holds none, and the first error then in sight takes the focus, as eraCms PHP `revealField` in admin/field-errors.ts.
 */
export function firstError(
    fields: FormField[],
    locales: string[],
    errors: Errors,
    active: string,
): { locale: string; id: string } | null {
    const refused = placedIn(partsOf(fields, locales)).filter((placed) => errors[placed.name]);
    const inPanels = refused.filter((placed) => placed.locale !== null);
    const locale =
        inPanels.length === 0 || inPanels.some((placed) => placed.locale === active) ? active : inPanels[0].locale!;
    const first = refused.find((placed) => placed.locale === null || placed.locale === locale);

    return first ? { locale, id: `field-${first.name}` } : null;
}

export default function AdminForm({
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
                    id={`locale-panel-${locale}`}
                    aria-labelledby={`locale-tab-${locale}`}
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

    if (locales.length < 2) return drawn;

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
        document.getElementById(`locale-tab-${locale}`)?.focus();
    }

    return (
        <div data-slot="tabs" className={LOCALE_TABS_CLASS}>
            <div className="flex min-w-0">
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
                            id={`locale-tab-${locale}`}
                            aria-selected={locale === active}
                            aria-controls={`locale-panel-${locale}`}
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
            <div className="flex min-w-0 flex-col gap-4">{drawn}</div>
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
        <div key={placedBy.get(row[0])!.name} className="grid grid-cols-12 gap-x-6 cssRow mb-3">
            {row.map((field) => {
                const { name } = placedBy.get(field)!;
                const { component: Field, labelFor, hint } = FIELD_KINDS[field.kind];
                const id = `field-${name}`;
                const label = String(t(field.label as 'form.save'));
                const error = errors[name];
                const errorId = error ? `${name}-error` : undefined;

                return [
                    <div key={`${name}-label`} className={LABEL_CLASS}>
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
                    <div key={`${name}-control`} className={field.width ?? CONTROL_CLASS}>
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
