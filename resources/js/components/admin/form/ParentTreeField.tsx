// Port of eraCmsPhp Admin/Decorators/AdminForm/RelationTreeComponent.php as SelectBaseComponent draws it: a select of the
// section's records in tree order, the empty entry first. The record being edited and its descendants come disabled.
import { controlAttributes, type FieldProps } from './types';

const ROOT = '';

export default function ParentTreeField(props: FieldProps) {
    const value = props.value === null || props.value === undefined ? ROOT : String(props.value);

    return (
        <select
            className="form-select"
            {...controlAttributes(props)}
            value={value}
            onChange={(event) => props.onChange(event.target.value === ROOT ? null : Number(event.target.value))}
        >
            {(props.field.options ?? []).map((option) => (
                <option key={option.value ?? ROOT} value={option.value ?? ROOT} disabled={option.disabled}>
                    {option.label}
                </option>
            ))}
        </select>
    );
}
