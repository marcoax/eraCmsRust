import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from '../AdminTooltip';
import ClearableInputField from './ClearableInputField';
import { text, type FieldProps } from './types';

const LETTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';

function generateCode() {
    const letters = Array.from({ length: 10 }, () => LETTERS.charAt(Math.floor(Math.random() * LETTERS.length)));
    const code = letters.join('');
    if (!/[A-Z]/.test(code)) return code.toUpperCase().slice(0, 1) + code.slice(1);
    if (!/[a-z]/.test(code)) return code.toLowerCase().slice(0, 1) + code.slice(1);
    return code;
}

export default function CodeGeneratorField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const label = t('form.generate');
    const { triggerProps, tooltip } = useAdminTooltip(label, { side: 'left' });

    return (
        <ClearableInputField {...props}>
            <button
                type="button"
                className="input-group-text"
                aria-label={label}
                {...triggerProps}
                onClick={() => props.onChange(text(props.value) + generateCode())}
            >
                <i className="fas fa-cogs" aria-hidden="true" />
            </button>
            {tooltip}
        </ClearableInputField>
    );
}
