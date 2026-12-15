// A whole number input with the bounds its field declares, as PHP SortObject and NumberObject draw it.
import { controlAttributes, text, type FieldProps, type FieldValue } from './types';

export default function SortField(props: FieldProps) {
    return (
        <input
            type="number"
            className="form-control"
            autoComplete="off"
            min={props.field.min ?? undefined}
            max={props.field.max ?? undefined}
            step={1}
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={(event) => props.onChange(integerValue(event.target.value))}
        />
    );
}

/** A whole number posts as a number, an empty input as nothing, anything else as typed for the server to refuse. */
function integerValue(typed: string): FieldValue {
    const value = typed.trim();
    if (value === '') return null;
    return /^\d+$/.test(value) ? Number(value) : value;
}
