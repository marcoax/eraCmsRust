// Port of eraCmsPhp TimePickerObject as TimeComponent draws it with admin/inputs/input.blade.php. PHP writes
// `type="time"`, which flatpickr turns into text; React would put the type back, so the input starts as text.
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
