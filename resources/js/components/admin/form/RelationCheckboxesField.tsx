import { useTranslation } from 'react-i18next';
import { controlClass, type FieldProps } from './types';

// Port of eraCms PHP CheckBoxesGrid: a bulk selection followed by a responsive grid of related records.
export default function RelationCheckboxesField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const options = props.field.options ?? [];
    const ids = options.flatMap(({ value }) => (typeof value === 'number' ? [value] : []));
    const selected = new Set(Array.isArray(props.value) ? props.value : []);
    const allSelected = ids.length > 0 && ids.every((id) => selected.has(id));

    return (
        <fieldset
            id={props.id}
            tabIndex={-1}
            aria-labelledby={props.labelId}
            aria-invalid={props.invalid || undefined}
            aria-describedby={props.errorId}
            className={controlClass(props.field, 'rounded border border-border bg-muted p-3')}
        >
            <label className="btn btn-outline mb-2">
                {t('form.select')}
                <input
                    type="checkbox"
                    aria-label={t('form.selectAllOptions')}
                    disabled={ids.length === 0}
                    checked={allSelected}
                    onChange={(event) => props.onChange(event.target.checked ? ids.toSorted((a, b) => a - b) : [])}
                />
            </label>
            <div className="grid gap-x-4 sm:grid-cols-2 lg:grid-cols-3">
                {options.map(
                    ({ value, label }) =>
                        typeof value === 'number' && (
                            <label className="block" key={value}>
                                <input
                                    type="checkbox"
                                    name={props.name}
                                    value={value}
                                    checked={selected.has(value)}
                                    onChange={(event) => {
                                        if (event.target.checked) selected.add(value);
                                        else selected.delete(value);
                                        props.onChange([...selected].sort((a, b) => a - b));
                                    }}
                                    className="me-1"
                                />
                                {label}
                            </label>
                        ),
                )}
            </div>
        </fieldset>
    );
}
