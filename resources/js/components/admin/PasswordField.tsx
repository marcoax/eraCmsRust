// Port of eraCmsPhp's BasePassword field: the input and the button that shows what was typed.
import { useState } from 'react';

type PasswordFieldProps = {
    id: string;
    /** Without one the field is named by its placeholder, as on the PHP reset page. */
    label?: string;
    name?: string;
    required?: boolean;
    placeholder?: string;
    autoComplete: 'current-password' | 'new-password';
    value: string;
    onChange: (value: string) => void;
    error?: string;
};

export default function PasswordField(props: PasswordFieldProps) {
    const [visible, setVisible] = useState(false);
    const name = props.label ?? props.placeholder;
    const errorId = `${props.id}-error`;

    return (
        <>
            {props.label && (
                <div className="form-label-wrapper flex justify-between">
                    <label className="form-label" htmlFor={props.id}>
                        {props.label}
                    </label>
                </div>
            )}
            <div className="input-group">
                <input
                    id={props.id}
                    name={props.name ?? props.id}
                    required={props.required}
                    className={`form-control h-[44px]${props.error ? ' error' : ''}`}
                    type={visible ? 'text' : 'password'}
                    value={props.value}
                    placeholder={props.placeholder}
                    aria-label={props.label ? undefined : props.placeholder}
                    onChange={(event) => props.onChange(event.target.value)}
                    autoComplete={props.autoComplete}
                    aria-invalid={props.error ? true : false}
                    aria-describedby={props.error ? errorId : undefined}
                />
                <button
                    type="button"
                    className="input-group-text"
                    aria-label={name}
                    aria-controls={props.id}
                    aria-pressed={visible}
                    onClick={() => setVisible(!visible)}
                >
                    <i className={`fa-solid ${visible ? 'fa-eye-slash' : 'fa-eye'}`} aria-hidden="true" />
                </button>
            </div>
            {props.error && (
                <div>
                    <div id={errorId} aria-live="assertive" className="text-destructive">
                        {props.error}
                    </div>
                </div>
            )}
        </>
    );
}
