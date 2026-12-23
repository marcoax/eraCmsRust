// Port of eraCmsPhp resources/js/components/admin/ClearableInputComponent.vue and partial/ClearInputBtnComponent.vue.
import type { ReactNode } from 'react';
import ClearButton from './ClearButton';
import { controlAttributes, controlClass, text, type FieldProps } from './types';

export default function ClearableInputField(props: FieldProps & { children?: ReactNode }) {
    return (
        <div>
            <div className="input-group mb-3">
                <input
                    type="text"
                    className={controlClass(props.field, 'form-control')}
                    autoComplete="off"
                    {...controlAttributes(props)}
                    value={text(props.value)}
                    onChange={(event) => props.onChange(event.target.value)}
                />
                {props.children}
                <ClearButton className="input-group-text" onClear={() => props.onChange('')} />
            </div>
        </div>
    );
}
