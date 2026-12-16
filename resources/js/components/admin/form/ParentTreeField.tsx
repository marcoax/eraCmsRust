// Native relation select, as eraCms PHP SelectBaseComponent draws both flat and tree choices.
import { controlAttributes, text, type FieldProps } from './types';

export default function ParentTreeField(props: FieldProps) {
    const { kind, options = [] } = props.field;
    const multiple = kind === 'multipleSelect';
    const value = multiple && Array.isArray(props.value) ? props.value.map(String) : text(props.value);

    return (
        <select
            className="form-select"
            {...controlAttributes(props)}
            multiple={multiple}
            value={value}
            onChange={({ currentTarget }) => {
                if (multiple) {
                    props.onChange(Array.from(currentTarget.selectedOptions, (option) => Number(option.value)));
                } else if (kind === 'textSelect') {
                    props.onChange(currentTarget.value);
                } else {
                    props.onChange(currentTarget.value === '' ? null : Number(currentTarget.value));
                }
            }}
        >
            {(kind === 'select' || kind === 'textSelect') && <option value="" />}
            {options.map((option) => (
                <option key={option.value ?? ''} value={option.value ?? ''} disabled={option.disabled}>
                    {option.label}
                </option>
            ))}
        </select>
    );
}
