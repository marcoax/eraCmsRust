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
    /** The tab of the form page holding the field. */
    tab: FormTab;
    /** The entries of a `parentTree` field. */
    options?: TreeOption[];
    /** A `countedText` field's length past which the counter warns. */
    recommendedLength?: number;
    /** A `countedText` field's rows: `null` is a one-line input. */
    lines?: number | null;
    /** A `countedText` field's Label key of the hint beside the counter. */
    hint?: string;
    /** Where an upload field sends the chosen file, answered with the media id the form saves. */
    uploadUrl?: string;
    /** The MIME types an upload dropzone lets through. */
    accept?: string[];
    /** The types an upload field accepts, checked by the server on the file's content. */
    extensions?: string[];
    maxKilobytes?: number;
    /** The longest side, in pixels, an `imageUpload` field accepts. */
    maxDimension?: number | null;
    /** The file an upload field's record holds now. */
    stored?: StoredFile | null;
};

/**
 * A file a record holds, as eraCmsPhp saved-file.blade.php shows it. With a `thumbnail` it is an image whose `url` is
 * its preview; without one `url` is the file itself.
 */
export type StoredFile = { name: string; url: string | null; thumbnail: string | null };

export type FormTab = 'content' | 'seo';

export type FieldKind =
    | 'readOnly'
    | 'textarea'
    | 'input'
    | 'clearableInput'
    | 'colour'
    | 'link'
    | 'sort'
    | 'checkbox'
    | 'parentTree'
    | 'richText'
    | 'countedText'
    | 'switch'
    | 'documentUpload'
    | 'imageUpload';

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
