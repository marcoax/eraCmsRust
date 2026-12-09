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
    /** Opens, continues or closes a row shared with its neighbours; `null` is a row of its own. */
    rowItem: 'start' | 'column' | 'stop' | null;
    /** The entries of a `parentTree` field. */
    options?: TreeOption[];
};

export type FieldKind =
    | 'readOnly'
    | 'input'
    | 'clearableInput'
    | 'colour'
    | 'link'
    | 'sort'
    | 'checkbox'
    | 'parentTree'
    | 'richText';

/** An entry of the parent tree, its label already indented; `value: null` puts the record at the root. */
export type TreeOption = {
    value: number | null;
    label: string;
    disabled: boolean;
};

export type FieldValue = string | number | boolean | null;

/** What every Field Kind component receives: the ids tie it to its label and error, as `AdminForm::accessibilityIds` in PHP. */
export type FieldProps = {
    /** The declaration the control draws, with its kind-specific options. */
    field: FormField;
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
