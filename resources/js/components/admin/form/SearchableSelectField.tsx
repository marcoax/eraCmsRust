import SearchableSelect from '../SearchableSelect';
import { controlAttributes, type FieldProps, type RelationOption } from './types';

export default function SearchableSelectField(props: FieldProps) {
    const options = (props.field.options ?? []).filter(
        (option): option is RelationOption => typeof option.value !== 'string',
    );
    return (
        <SearchableSelect
            attributes={controlAttributes(props)}
            labelId={props.labelId}
            options={options}
            selected={options.find(({ value }) => value === props.value)}
            onChange={(option) => props.onChange(option?.value ?? null)}
        />
    );
}
