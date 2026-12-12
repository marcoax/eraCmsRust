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

/** Port of eraCmsPhp GeneratorInputComponent.vue: the input, the cogs button named `buttonLabel` and the clear button. */
export function GeneratorField({
    buttonLabel,
    generate,
    ...props
}: FieldProps & { buttonLabel: string; generate: () => string }) {
    const { triggerProps, tooltip } = useAdminTooltip(buttonLabel, { side: 'left' });

    return (
        <ClearableInputField {...props}>
            <button
                type="button"
                className="input-group-text"
                aria-label={buttonLabel}
                {...triggerProps}
                onClick={() => props.onChange(generate())}
            >
                <i className="fas fa-cogs" aria-hidden="true" />
            </button>
            {tooltip}
        </ClearableInputField>
    );
}

export default function CodeGeneratorField(props: FieldProps) {
    const { t } = useTranslation('admin');

    return (
        <GeneratorField
            {...props}
            buttonLabel={t('form.generate')}
            generate={() => text(props.value) + generateCode()}
        />
    );
}
