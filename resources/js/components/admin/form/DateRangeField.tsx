// Port of eraCmsPhp resources/views/admin/inputs/date_range.blade.php (DateRangeObject): the start date, the end date's
// label and the end date in one row, each date with its error under it.
import { useTranslation } from 'react-i18next';
import { controlAttributes, controlClass, text, type FieldProps } from './types';
import { DATE_PICKER, useDatePicker } from './useDatePicker';

export default function DateRangeField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const end = props.paired!;
    const startDate = text(props.value);
    const start = useDatePicker(DATE_PICKER, startDate, (value) => props.onChange(value));
    const finish = useDatePicker(DATE_PICKER, text(end.value), (value) => end.onChange(value), startDate);

    return (
        <div className="grid grid-cols-12 gap-x-6 cssRow">
            <div className="col-span-12 md:col-span-3 lg:col-span-5">
                <input
                    type="text"
                    className={controlClass(props.field, 'form-control datetime-range')}
                    autoComplete="off"
                    {...controlAttributes(props)}
                    {...start}
                />
                {props.error}
            </div>
            <div className="col-span-12 md:col-span-3 lg:col-span-2 md:flex md:flex-col md:items-end md:justify-center md:text-right">
                <label htmlFor={end.id} className="form-label md:mb-0">
                    {t((props.field.endLabel ?? '') as 'form.save')}
                </label>
            </div>
            <div className="col-span-12 md:col-span-3 lg:col-span-5">
                <input
                    type="text"
                    className={controlClass(props.field, 'form-control datetime-range')}
                    autoComplete="off"
                    id={end.id}
                    name={end.name}
                    aria-invalid={end.invalid || undefined}
                    aria-describedby={end.errorId}
                    {...finish}
                />
                {end.error}
            </div>
        </div>
    );
}
