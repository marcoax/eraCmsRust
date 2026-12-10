import { controlAttributes, text, type FieldProps } from './types';

export default function TextareaField(props: FieldProps) {
    return (
        <textarea
            rows={4}
            className="form-control"
            autoComplete="off"
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={(event) => props.onChange(event.target.value)}
        />
    );
}
