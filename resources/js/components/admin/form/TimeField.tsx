// The input starts as text: flatpickr turns `type="time"` into text, and React would put the type back.
import { controlAttributes, controlClass, text, type FieldProps } from './types';
import { TIME_PICKER, useDatePicker } from './useDatePicker';

export default function TimeField(props: FieldProps) {
    const picker = useDatePicker(TIME_PICKER, text(props.value), (value) => props.onChange(value));

    return (
        <input
            type="text"
            className={controlClass(props.field, 'form-control timepicker')}
            autoComplete="off"
            {...controlAttributes(props)}
            {...picker}
        />
    );
}
