// Port of eraCmsPhp resources/js/components/admin/ClearableInputComponent.vue and partial/ClearInputBtnComponent.vue.
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from '../AdminTooltip';
import { controlAttributes, text, type FieldProps } from './types';

export default function ClearableInputField(props: FieldProps & { children?: ReactNode }) {
    const { t } = useTranslation('admin');
    const { triggerProps, tooltip } = useAdminTooltip(t('form.clear'), false);

    return (
        <div>
            <div className="input-group mb-3">
                <input
                    type="text"
                    className="form-control"
                    autoComplete="off"
                    {...controlAttributes(props)}
                    value={text(props.value)}
                    onChange={(event) => props.onChange(event.target.value)}
                />
                {props.children}
                <button
                    type="button"
                    className="input-group-text ms-auto"
                    aria-label={t('form.clear')}
                    {...triggerProps}
                    onClick={() => props.onChange('')}
                >
                    <i className="fas fa-eraser" aria-hidden="true" />
                </button>
                {tooltip}
            </div>
        </div>
    );
}
