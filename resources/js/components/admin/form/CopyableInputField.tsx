// Port of eraCmsPhp resources/js/components/admin/CopyableInputComponent.vue: the input and its copy button.
import CopyToClipboardButton from '../CopyToClipboardButton';
import { controlAttributes, controlClass, text, type FieldProps } from './types';

export default function CopyableInputField(props: FieldProps) {
    return (
        <div>
            <div className="input-group">
                <input
                    type="text"
                    className={controlClass(props.field, 'form-control')}
                    autoComplete="off"
                    {...controlAttributes(props)}
                    value={text(props.value)}
                    onChange={(event) => props.onChange(event.target.value)}
                    onBlur={(event) => props.onChange(event.target.value.trim())}
                />
                <CopyToClipboardButton text={text(props.value)} />
            </div>
        </div>
    );
}
