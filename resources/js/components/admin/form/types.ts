import type { ReactNode } from 'react';

/** A field of an admin form as its section declares it: see `FormField` in src/admin_form/fields.rs. */
export type FormField = {
    key: string;
    kind: FieldKind;
    /** A Label key such as `field.title`. */
    label: string;
    /** Only draws the asterisk: the server decides what is required. */
    required: boolean;
    requiredInSecondary?: boolean;
    perLocale: boolean;
    /** The control's grid width on the page; `null` takes the whole row after the label. */
    width: string | null;
    /** The control's grid width in a modal form. */
    modalWidth: string | null;
    /** CSS classes added to the control itself, inside its grid width. */
    class?: string;
    /** Explicit grid rows keep their identity when the server omits unreadable fields. */
    row?: number;
    span?: number;
    /** The tab of the form page holding the field. */
    tab: FormTab;
    /** Choices for a relation control. */
    options?: RelationOption<number | string>[];
    min?: number | null;
    max?: number | null;
    /** A `decimal` field's smallest difference between two values, such as `0.1`. */
    step?: string;
    /** A `countedText` field's length past which the counter warns. */
    recommendedLength?: number;
    /** A `countedText` field's rows: `null` is a one-line input. */
    lines?: number | null;
    /** A `password` field's shortest length, explained under it; `null` explains nothing. */
    minLength?: number | null;
    /** The Label key of the tip behind the info icon above the label. */
    tip?: string;
    /** The Label key of the hint in parentheses under the label, in place of the Field Kind's own. */
    extraMsg?: string;
    /** A `dateRange` field's key of its end date: the field's own key is its start. */
    end?: string;
    /** A `coordinates` field's key of its longitude: the field's own key is its latitude. */
    lng?: string;
    /** The browser key that loads a `coordinates` field's map. */
    mapsKey?: string | null;
    /** A `dateRange` field's Label key of its end date. */
    endLabel?: string;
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
    /** An `imageCrop` field's key of the new crop it posts: the field's own key keeps the stored crop's media id. */
    cropped?: string;
    /** An `imageCrop` field's crop box and the image it gives. */
    cropper?: { aspectRatio: number; width: number; height: number; fillColor: string };
};

/**
 * A file a record holds. With a `thumbnail` it is an image whose `url` is its preview; without one `url` is the
 * file itself.
 */
export type StoredFile = { name: string; url: string | null; thumbnail: string | null };

/** A warning above a form, translated with its Label key and parameters. */
export type FormWarning = { key: 'form.noAddress'; params: { locale: string } };

export type FormTab = 'content' | 'seo';

export type FieldKind =
    | 'readOnly'
    | 'textarea'
    | 'input'
    | 'email'
    | 'password'
    | 'multipleSelect'
    | 'textSelect'
    | 'copyableInput'
    | 'clearableInput'
    | 'codeGenerator'
    | 'passwordGenerator'
    | 'colour'
    | 'link'
    | 'integer'
    | 'decimal'
    | 'checkbox'
    | 'select'
    | 'searchableSelect'
    | 'parentTree'
    | 'relationCheckboxes'
    | 'richText'
    | 'countedText'
    | 'switch'
    | 'date'
    | 'dateRange'
    | 'time'
    | 'coordinates'
    | 'documentUpload'
    | 'imageUpload'
    | 'imageCrop';

export type RelationOption<T = number> = {
    value: T | null;
    label: string;
    disabled?: boolean;
};

export type FieldValue = string | number | boolean | number[] | null;

/** What every Field Kind component receives: the ids tie it to its label and error. */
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
    /** The id of the screen reader copy of the field's tip. */
    tipId?: string;
    /** The field's error, drawn by a control that places it itself (`ownsError`). */
    error?: ReactNode;
    /** The second control of a `dateRange` field, posted under its `end` key, a `coordinates` field's longitude, or an
     * `imageCrop` field's new crop. */
    paired?: PairedControl;
};

/** A control drawn beside the field's own, with its own name, value and error. */
export type PairedControl = {
    name: string;
    id: string;
    value: FieldValue;
    onChange: (value: FieldValue) => void;
    invalid: boolean;
    errorId?: string;
    /** The drawn error message, under the control. */
    error: ReactNode;
};

/** The attributes of a control the field label points at. */
export function controlAttributes({ name, id, required, invalid, errorId, tipId }: FieldProps) {
    return {
        id,
        name,
        'aria-required': required || undefined,
        'aria-invalid': invalid || undefined,
        'aria-describedby': [tipId, errorId].filter(Boolean).join(' ') || undefined,
    };
}

/** The classes of a field's control: its component's own and those the field declares. */
export function controlClass(field: FormField, own: string): string {
    return field.class ? `${own} ${field.class}` : own;
}

export function text(value: FieldValue): string {
    return value === null || value === undefined ? '' : String(value);
}
