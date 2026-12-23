// Port of eraCmsPhp resources/views/components/admin/form/check-box.blade.php: "Sì" and "No" toggle buttons named by the field label.
import { Fragment } from 'react';
import { useTranslation } from 'react-i18next';
import { controlClass, type FieldProps } from './types';

export default function CheckboxField(props: FieldProps) {
    const { t } = useTranslation('admin');
    const isChecked = props.value === true || props.value === 1 || props.value === '1';

    return (
        <div
            className={controlClass(props.field, 'btn-group')}
            role="radiogroup"
            aria-labelledby={props.labelId}
            aria-required={props.required || undefined}
            aria-describedby={props.errorId}
        >
            {[true, false].map((choice) => (
                <Fragment key={String(choice)}>
                    <input
                        type="radio"
                        className="btn-check"
                        name={props.name}
                        id={`${props.id}_${choice ? 1 : 2}`}
                        autoComplete="off"
                        checked={isChecked === choice}
                        onChange={() => props.onChange(choice)}
                    />
                    <label className="btn btn-outline-toggle" htmlFor={`${props.id}_${choice ? 1 : 2}`}>
                        {t(choice ? 'form.yes' : 'form.no')}
                    </label>
                </Fragment>
            ))}
        </div>
    );
}
