// Port of eraCmsPhp resources/views/admin/inputs/switch.blade.php: a boolean field as a row with a switch, its label beside it.
import { controlClass, type FieldProps } from './types';

export default function SwitchField(props: FieldProps) {
    const isChecked = props.value === true || props.value === 1 || props.value === '1';

    return (
        <label className={controlClass(props.field, 'switch-row')} id={props.labelId}>
            <span className="min-w-0">{props.label}</span>
            <input
                type="checkbox"
                role="switch"
                className="form-switch"
                id={props.id}
                name={props.name}
                checked={isChecked}
                aria-invalid={props.invalid || undefined}
                aria-describedby={props.errorId}
                onChange={(event) => props.onChange(event.target.checked)}
            />
        </label>
    );
}
