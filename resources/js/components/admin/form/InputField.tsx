// Port of eraCmsPhp resources/views/admin/inputs/input.blade.php as StringComponent draws it.
import { controlAttributes, text, type FieldProps } from './types';

export default function InputField(props: FieldProps) {
    const { kind } = props.field;
    return (
        <input
            type={kind === 'email' || kind === 'password' ? kind : 'text'}
            className="form-control"
            autoComplete={kind === 'password' ? 'new-password' : 'off'}
            {...controlAttributes(props)}
            value={text(props.value)}
            onChange={(event) => props.onChange(event.target.value)}
        />
    );
}
