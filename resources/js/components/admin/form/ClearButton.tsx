// Port of eraCmsPhp resources/js/components/admin/partial/ClearInputBtnComponent.vue.
import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from '../AdminTooltip';

/** The eraser button that empties a text input, its tooltip on the left. */
export default function ClearButton(props: { className: string; onClear: () => void }) {
    const { t } = useTranslation('admin');
    const label = t('form.clear');
    const { triggerProps, tooltip } = useAdminTooltip(label, { side: 'left' });

    return (
        <>
            <button
                type="button"
                className={`ms-auto ${props.className}`}
                aria-label={label}
                {...triggerProps}
                onClick={props.onClear}
            >
                <i className="fas fa-eraser" aria-hidden="true" />
            </button>
            {tooltip}
        </>
    );
}
