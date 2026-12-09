// Port of eraCmsPhp Tools/ValueObject/Form/SortObject.php as NumberComponent draws it: a number input from 0, step 1.
import { controlAttributes, text, type FieldProps, type FieldValue } from './types';

export default function SortField(props: FieldProps) {
    return (
        <input
            type="number"
            className="form-control"
            autoComplete="off"
            min={0}
            step={1}
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={(event) => props.onChange(sortValue(event.target.value))}
        />
    );
}

/** A whole number posts as a number, an empty input as nothing, anything else as typed for the server to refuse. */
function sortValue(typed: string): FieldValue {
    const sort = typed.trim();
    if (sort === '') return null;
    return /^\d+$/.test(sort) ? Number(sort) : sort;
}
