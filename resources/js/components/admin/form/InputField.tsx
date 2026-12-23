// Port of eraCmsPhp resources/views/admin/inputs/input.blade.php as StringComponent draws it.
import { controlAttributes, controlClass, text, type FieldProps } from './types';

export default function InputField(props: FieldProps) {
    return (
        <input
            type={props.field.kind === 'email' ? 'email' : 'text'}
            className={controlClass(props.field, 'form-control')}
            autoComplete="off"
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={(event) => props.onChange(event.target.value)}
        />
    );
}
