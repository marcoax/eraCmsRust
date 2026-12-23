import { useTranslation } from 'react-i18next';
import SearchableSelect from '../SearchableSelect';
import { controlAttributes, type FieldProps, type RelationOption } from './types';

export default function SearchableSelectField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const options = (props.field.options ?? []).filter(
        (option): option is RelationOption => typeof option.value !== 'string',
    );
    const shared = { attributes: controlAttributes(props), labelId: props.labelId, className: props.field.class };

    if (props.field.kind === 'multipleSelect') {
        const ids = Array.isArray(props.value) ? props.value : [];
        return (
            <SearchableSelect
                {...shared}
                placeholder={t('form.selectOptions')}
                options={options.toSorted((a, b) => a.label.localeCompare(b.label))}
                chosen={options.filter(({ value }) => value !== null && ids.includes(value))}
                onChange={(option) => {
                    if (option?.value == null) return;
                    const { value } = option;
                    props.onChange(ids.includes(value) ? ids.filter((id) => id !== value) : [...ids, value]);
                }}
            />
        );
    }

    return (
        <SearchableSelect
            {...shared}
            options={options}
            selected={options.find(({ value }) => value === props.value)}
            onChange={(option) => props.onChange(option?.value ?? null)}
        />
    );
}
