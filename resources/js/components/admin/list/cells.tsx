// Port of eraCmsPhp components/admin/AdminListCell.vue, with the Blade views admin/list/readonly.blade.php (through
// CopyableInputComponent.vue) and admin/list/custom.blade.php that PHP renders on the server: here the server sends the
// raw value, and one component per Column Kind draws it. A new Column Kind adds an entry to CELL_KINDS.
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { useAdminTooltip } from '../AdminTooltip';
import { notifyAdmin } from '../AdminNotifier';

export type ColumnKind =
    | 'text'
    | 'relation'
    | 'boolean'
    | 'editable'
    | 'date'
    | 'image'
    | 'color'
    | 'readonly'
    | 'custom';

type Image = { thumbnail: string; url: string };

export type ListCell = {
    column: string;
    value: string | number | boolean | null | Image;
    edit: { url: string; field: string } | null;
    /** The field and model an extension Column Kind (readonly, custom) receives with the raw value. */
    field?: string;
    model?: string;
};

export type CellProps = {
    rowId: number;
    cell: ListCell;
    /** The column's translated header, the cell's accessible name. */
    label: string;
    customTitles: string;
    busy: boolean;
    /** Remounts the editable input, so a refused value gives way to the saved one. */
    revision: number;
    onSave: (cell: ListCell, value: boolean | string) => void;
};

export const CELL_KINDS: Record<ColumnKind, (props: CellProps) => ReactNode> = {
    text: PlainCell,
    relation: PlainCell,
    date: PlainCell,
    boolean: BooleanCell,
    editable: EditableCell,
    image: ImageCell,
    color: ColorCell,
    readonly: ReadonlyCell,
    custom: CustomCell,
};

/** The cell's value as plain text: empty for none, and for a value that is not text. */
export function cellText(value: ListCell['value']): string {
    return value === null || typeof value === 'object' ? '' : String(value);
}

function PlainCell({ cell }: CellProps) {
    return cellText(cell.value);
}

function BooleanCell({ cell, label, busy, onSave }: CellProps) {
    const { t } = useTranslation('admin');
    if (cell.edit) {
        return (
            <button
                type="button"
                role="switch"
                className="list-switch"
                aria-label={label}
                aria-checked={cell.value === true}
                data-pending={busy || undefined}
                disabled={busy}
                onClick={() => onSave(cell, !cell.value)}
            />
        );
    }
    const status = t(cell.value ? 'list.activeOn' : 'list.activeOff');
    return (
        <span className="bool-status">
            <span className={cell.value ? 'bool-on' : 'bool-off'} role="img" aria-label={status}>
                <i className={`fa-solid fa-${cell.value ? 'check' : 'times'}`} aria-hidden="true" />
            </span>
        </span>
    );
}

function EditableCell({ rowId, cell, label, busy, revision, onSave }: CellProps) {
    const saved = cellText(cell.value);
    if (!cell.edit) return saved;
    return (
        <input
            key={`${rowId}-${saved}-${revision}`}
            type="text"
            className="form-control"
            autoComplete="off"
            aria-label={label}
            defaultValue={saved}
            disabled={busy}
            onBlur={(event) => {
                if (event.target.value !== saved) {
                    onSave(cell, event.target.value.trim());
                }
            }}
            onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
        />
    );
}

function ImageCell({ cell, label }: CellProps) {
    const image = cell.value as Image | null;
    if (!image) return null;
    return (
        <a href={image.url} target="_blank" rel="noopener">
            <img className="img-thumb" src={image.thumbnail} alt={label} />
        </a>
    );
}

function ColorCell({ cell }: CellProps) {
    const colour = cellText(cell.value);
    if (!colour) return null;
    return (
        <span className="inline-flex items-center gap-2">
            <span className="color inline-block" style={{ backgroundColor: colour }} title={colour} />
            {colour}
        </span>
    );
}

function ReadonlyCell({ rowId, cell }: CellProps) {
    const { t } = useTranslation('admin');
    const value = cellText(cell.value);

    const label = t('list.copyToClipboard');
    const { triggerProps, tooltip } = useAdminTooltip(label, { side: 'left' });

    async function copy() {
        try {
            await navigator.clipboard.writeText(value);
            notifyAdmin(t('list.copied', { text: value }));
        } catch {
            notifyAdmin(t('list.copyFailed'), 'error');
        }
    }

    return (
        <div className="input-group">
            <input
                id={`${cell.model}_${cell.field}_${rowId}`}
                type="text"
                className="form-control"
                name={`${cell.field}[]`}
                readOnly
                value={value}
                data-list-value={`${cell.model}_${rowId}`}
                data-list-name={cell.field}
            />
            <button
                type="button"
                className="btn-gray input-group-text"
                aria-label={label}
                {...triggerProps}
                onClick={copy}
            >
                <i className="fas fa-clipboard" aria-hidden="true" />
            </button>
            {tooltip}
        </div>
    );
}

/** The untranslated lines of the PHP demo view, spaced as it spaces them. */
const DEMO_LINES: [string, (cell: ListCell) => string][] = [
    ['value : ', (cell) => cellText(cell.value)],
    ['field :', (cell) => cell.field ?? ''],
    ['model :', (cell) => cell.model ?? ''],
];

function CustomCell({ cell, customTitles }: CellProps) {
    return (
        <ul className="list-unstyled">
            {DEMO_LINES.map(([caption, read]) => (
                <li key={caption}>{caption + read(cell)}</li>
            ))}
            {customTitles}
        </ul>
    );
}
