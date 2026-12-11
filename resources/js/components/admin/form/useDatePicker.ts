// Port of eraCmsPhp resources/js/admin/date-fields.ts: flatpickr on a text input, which keeps the text the Admin User types.
import flatpickr from 'flatpickr';
import type { Options } from 'flatpickr/dist/types/options';
import 'flatpickr/dist/flatpickr.css';
import { useEffect, useRef, type FormEvent } from 'react';

/**
 * `allowInput` keeps the input editable: flatpickr otherwise marks it readonly, which empties it only through the
 * picker.
 */
const BASE_OPTIONS: Options = { allowInput: true, time_24hr: true };

/** `DateObject::pickerConfig('d-m-Y')`. */
export const DATE_PICKER: Options = { dateFormat: 'd-m-Y' };
/** `DateObject::pickerConfig('H:i')`. */
export const TIME_PICKER: Options = { dateFormat: 'H:i', enableTime: true, noCalendar: true };

/**
 * Attaches flatpickr to the returned input ref. The input is left uncontrolled, as flatpickr writes to it: what it
 * picks and what is typed both reach `onChange` as text, and a `value` changed from outside is written back.
 */
/** `options` should be one of the constants above, so that the picker is built once. */
export function useDatePicker(options: Options, value: string, onChange: (value: string) => void) {
    const input = useRef<HTMLInputElement>(null);
    const picker = useRef<flatpickr.Instance | null>(null);
    const report = useRef(onChange);
    useEffect(() => {
        report.current = onChange;
    });

    useEffect(() => {
        if (!input.current) return;
        const instance = flatpickr(input.current, {
            ...BASE_OPTIONS,
            ...options,
            onChange: (_dates, text) => report.current(text),
        });
        picker.current = instance;
        return () => {
            instance.destroy();
            picker.current = null;
        };
    }, [options]);

    useEffect(() => {
        const element = input.current;
        if (!element || element.value === value) return;
        if (picker.current) picker.current.setDate(value, false);
        else element.value = value;
    }, [value]);

    return {
        ref: input,
        defaultValue: value,
        onInput: (event: FormEvent<HTMLInputElement>) => report.current(event.currentTarget.value),
    };
}
