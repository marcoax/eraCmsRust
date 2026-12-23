// Port of eraCmsPhp resources/js/components/BaseComponent/BaseInputColor.vue, as admin/color-fields.ts mounts it in the form:
// a hex text input, its preview, the native picker and the clear button.
import { useState, type ChangeEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { controlAttributes, controlClass, text, type FieldProps } from './types';

const isHexColor = (color: string) => /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.test(color);

/** The `#rrggbb` form of a hex colour, the only one the Article keeps: `#abc` is typed as in PHP, then saved as `#aabbcc`. */
function sixDigits(color: string): string {
    const digits = color.slice(1).toLowerCase();
    return digits.length === 3 ? `#${digits.replace(/./g, '$&$&')}` : `#${digits}`;
}

/** `<input type="color">` only takes `#rrggbb` and cannot be empty, so it falls back to black. */
function nativeColor(color: string): string {
    return isHexColor(color) ? sixDigits(color) : '#000000';
}

export default function ColourField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const value = text(props.value);
    // What the text input shows, which may be a colour still being typed.
    const [typed, setTyped] = useState(value);
    const isTypedInvalid = typed.trim() !== '' && !isHexColor(typed.trim());

    function onText(event: ChangeEvent<HTMLInputElement>) {
        const color = event.target.value;
        setTyped(color);
        if (color.trim() === '') props.onChange('');
        else if (isHexColor(color.trim())) props.onChange(sixDigits(color.trim()));
    }

    function commit(color: string) {
        setTyped(color);
        props.onChange(color);
    }

    return (
        <div>
            <div className="input-group">
                <input
                    type="text"
                    className={controlClass(props.field, `form-control${isTypedInvalid ? ' is-invalid' : ''}`)}
                    autoComplete="off"
                    {...controlAttributes(props)}
                    aria-invalid={props.invalid || isTypedInvalid || undefined}
                    value={typed}
                    onChange={onText}
                    onBlur={() => setTyped(value)}
                />
                <span
                    className="input-group-text color-field-preview w-[44px]"
                    style={{ backgroundColor: isHexColor(value) ? value : undefined }}
                />
                <input
                    type="color"
                    className="color-field-native h-auto w-[45px] border border-input p-1"
                    aria-label={props.label}
                    value={nativeColor(value)}
                    onChange={(event) => commit(event.target.value)}
                />
                <button
                    type="button"
                    className="input-group-text"
                    title={t('form.clear')}
                    aria-label={t('form.clear')}
                    onClick={() => commit('')}
                >
                    <i className="fas fa-eraser" aria-hidden="true" />
                </button>
            </div>
        </div>
    );
}
