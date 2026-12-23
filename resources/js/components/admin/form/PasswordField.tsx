// Port of eraCmsPhp admin/inputs/password.blade.php with BasePassword.vue: a password the eye shows, the Password Policy
// under it.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { controlAttributes, controlClass, text, type FieldProps } from './types';

export default function PasswordField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const [visible, setVisible] = useState(false);
    const { minLength } = props.field;

    return (
        <>
            <div className="input-group">
                <input
                    type={visible ? 'text' : 'password'}
                    className={controlClass(props.field, 'form-control')}
                    autoComplete="new-password"
                    placeholder={props.label}
                    {...controlAttributes(props)}
                    value={text(props.value)}
                    onChange={(event) => props.onChange(event.target.value)}
                />
                <button
                    type="button"
                    className="input-group-text"
                    aria-label={props.label}
                    aria-controls={props.id}
                    aria-pressed={visible}
                    onClick={() => setVisible(!visible)}
                >
                    <i className={`fa-solid ${visible ? 'fa-eye-slash' : 'fa-eye'}`} aria-hidden="true" />
                </button>
            </div>
            {minLength != null && t('form.passwordPolicy', { min: minLength })}
        </>
    );
}
