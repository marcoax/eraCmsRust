// The "Esporta" menu of the list header: one download link per format, with the list's filters and sort.
import { useTranslation } from 'react-i18next';
import { useDropdownMenu } from '../useDropdownMenu';

export type ExportFormatLink = { key: string; label: string; url: string };

/** The list's query string without the paging: a download holds every matching row. */
function exportQuery(listSearch: string): string {
    const query = new URLSearchParams(listSearch);
    query.delete('page');
    query.delete('per_page');
    return query.size > 0 ? `?${query}` : '';
}

export default function ExportMenu({
    label,
    icon,
    formats,
    listSearch,
    disabled,
}: {
    label: string;
    icon: string;
    formats: ExportFormatLink[];
    /** The query string of the list as shown, not of the filters still being typed. */
    listSearch: string;
    disabled: boolean;
}) {
    const { t } = useTranslation('admin');
    const { open, setOpen, close, navigate, root, trigger, content } = useDropdownMenu();
    const isOpen = open && !disabled;

    return (
        <div ref={root} className="btn-group" onKeyDown={navigate}>
            <button
                ref={trigger}
                type="button"
                className="btn btn-outline dropdown-toggle"
                aria-label={label}
                aria-haspopup="menu"
                aria-expanded={isOpen}
                disabled={disabled}
                onClick={() => setOpen(!open)}
            >
                <i className={`fa-solid ${icon}`} aria-hidden="true" />
                <span className="max-md:sr-only">{label}</span>
            </button>
            {isOpen && (
                <div ref={content} role="menu" className="dropdown-menu absolute top-full right-0 mt-[4px]">
                    {formats.map((format) => (
                        <a
                            key={format.key}
                            href={format.url + exportQuery(listSearch)}
                            role="menuitem"
                            className="dropdown-item"
                            onClick={close}
                        >
                            {t(format.label as 'list.exportCsv')}
                        </a>
                    ))}
                </div>
            )}
        </div>
    );
}
