// Port of eraCmsPhp Admin/Decorators/AdminForm/ReadonlyComponent.php: the input template, read-only.
import { controlAttributes, text, type FieldProps } from './types';

export default function ReadOnlyField(props: FieldProps) {
    return (
        <input
            type="text"
            className="form-control"
            autoComplete="off"
            {...controlAttributes(props)}
            readOnly
            value={text(props.value)}
        />
    );
}
