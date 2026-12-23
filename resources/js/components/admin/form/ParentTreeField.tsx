// Native relation select, as eraCms PHP SelectBaseComponent draws both flat and tree choices.
import { controlAttributes, controlClass, text, type FieldProps } from './types';

export default function ParentTreeField(props: FieldProps) {
    const { kind, options = [] } = props.field;

    return (
        <select
            className={controlClass(props.field, 'form-select')}
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={({ currentTarget }) => {
                if (kind === 'textSelect') {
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
