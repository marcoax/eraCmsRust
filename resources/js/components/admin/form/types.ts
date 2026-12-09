/** A field of an admin form as its section declares it: see `FormField` in src/admin_form.rs. */
export type FormField = {
    key: string;
    kind: FieldKind;
    /** A Label key such as `field.title`. */
    label: string;
    /** Only draws the asterisk: the server decides what is required. */
    required: boolean;
    perLocale: boolean;
    /** The control's grid width on the page; `null` takes the whole row after the label. */
    width: string | null;
    /** The control's grid width in a modal form. */
    modalWidth: string | null;
    rowItem: 'start' | 'stop' | null;
};

export type FieldKind = 'readOnly' | 'input' | 'clearableInput' | 'colour' | 'link' | 'sort' | 'checkbox';

export type FieldValue = string | number | boolean | null;

/** What every Field Kind component receives: the ids tie it to its label and error, as `AdminForm::accessibilityIds` in PHP. */
export type FieldProps = {
    name: string;
    id: string;
    labelId: string;
    label: string;
    value: FieldValue;
    onChange: (value: FieldValue) => void;
    required: boolean;
    invalid: boolean;
    errorId?: string;
};

/** The attributes of a control the field label points at. */
export function controlAttributes({ name, id, required, invalid, errorId }: FieldProps) {
    return {
        id,
        name,
        'aria-required': required || undefined,
        'aria-invalid': invalid || undefined,
        'aria-describedby': errorId,
    };
}

export function text(value: FieldValue): string {
    return value === null || value === undefined ? '' : String(value);
}
