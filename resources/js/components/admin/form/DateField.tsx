// Port of eraCmsPhp DatePickerObject as DateComponent draws it with admin/inputs/input.blade.php.
import { controlAttributes, text, type FieldProps } from './types';
import { DATE_PICKER, useDatePicker } from './useDatePicker';

export default function DateField(props: FieldProps) {
    const picker = useDatePicker(DATE_PICKER, text(props.value), (value) => props.onChange(value));

    return (
        <input
            type="text"
            className="form-control datepicker"
            autoComplete="off"
            {...controlAttributes(props)}
            {...picker}
        />
    );
}
