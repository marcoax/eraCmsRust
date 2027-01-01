// One page draws the list of every Admin Section, built from the section's entry in the central list configuration
// (src/config/admin_list.rs). The server filters, sorts and pages: the page only builds the addresses. An action
// without a url (view, and copy of a section that cannot be copied yet) is drawn but stays disabled until it exists. The
// links to a form carry the list's query string, for its "Torna alla lista" to come back to it. Where the section opens
// the form in a modal, an ordinary click does so and a new tab gets the page.
import { Link, router, usePage } from '@inertiajs/react';
import {
    useRef,
    useState,
    type ComponentProps,
    type CSSProperties,
    type FormEvent,
    type KeyboardEvent,
    type MouseEvent,
    type ReactNode,
} from 'react';
import { useTranslation } from 'react-i18next';
import { leaveIfSessionEnded } from '../../components/admin/leaveIfSessionEnded';
import { type AdminNotice, notifyAdmin, useAdminConfirm } from '../../components/admin/AdminNotifier';
import ModalForm, {
    loadModalForm,
    type ModalFormAction,
    type ModalFormData,
} from '../../components/admin/form/ModalForm';
import { CELL_KINDS, cellText, type ColumnKind, type ListCell } from '../../components/admin/list/cells';
import ExportMenu, { type ExportFormatLink } from '../../components/admin/list/ExportMenu';
import PlaceholderContentDialog from '../../components/admin/list/PlaceholderContentDialog';
import SearchableSelect from '../../components/admin/SearchableSelect';
import AdminLayout from '../../layouts/AdminLayout';

type Direction = 'asc' | 'desc';
type Sort = { key: string; direction: Direction };

type Column = {
    key: string;
    /** A Label key. */
    label: string;
    type: ColumnKind;
    class: string;
    /** CSS classes for the input of an editable cell. */
    controlClass: string;
    /** Where the column sits in the card a row becomes below 768px. */
    mobile: 'media' | 'title' | 'meta' | 'control' | 'hidden';
    orderable: boolean;
    sortDirection: Direction | null;
    sortRank: number | null;
};

type SearchField = {
    key: string;
    type: 'text' | 'number' | 'select' | 'relation' | 'date_range' | 'suggest';
    suggestUrl?: string;
    /** A Label key. */
    label: string;
    value: string | number | null;
    /** The labels of a select are Label keys, those of a relation are record titles. */
    options: { value: string; label: string }[];
};

type Action = {
    key: string;
    label: string;
    icon: string;
    mode: 'link' | 'modal' | 'dialog' | 'menu';
    url: string | null;
    method: 'GET' | 'POST' | 'DELETE';
    /** The entries of a menu, their labels as Label keys. */
    options?: ExportFormatLink[];
};
type ListVisitOptions = Pick<
    ComponentProps<typeof Link>,
    'preserveScroll' | 'onStart' | 'onFinish' | 'onSuccess' | 'onHttpException' | 'onNetworkError'
>;
/** What failed: loading the list keeps the rows, an action may or may not have been applied, a refresh follows a save. */
type Failure = 'load' | 'action' | 'refresh';

type OpenForm = { action: ModalFormAction; url: string; form: ModalFormData; recordTitle?: string };

/** The address of a form with the list's query string, beside the source of a copy. */
function withListSearch(url: string, search: string): string {
    return url.includes('?') ? url + search.replace('?', '&') : url + search;
}

type Row = { id: number; label: string; cells: ListCell[]; actions: Action[] };

type Props = {
    section: { key: string; label: string };
    columns: Column[];
    search: { fields: SearchField[]; activeCount: number };
    selectable: boolean;
    actions: Action[];
    rows: Row[];
    customTitles: string[];
    pagination: {
        total: number;
        perPage: number;
        currentPage: number;
        lastPage: number;
        from: number | null;
        to: number | null;
        pageSizes: number[];
    };
    listUrl: string;
    selectionUrl: string;
};

/** Laravel's default window: three pages on each side and two at each end. */
function pagesWindow(currentPage: number, lastPage: number): (number | '…')[] {
    const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => from + index);
    if (lastPage < 14) return range(1, lastPage);
    if (currentPage <= 7) return [...range(1, 10), '…', lastPage - 1, lastPage];
    if (currentPage > lastPage - 7) return [1, 2, '…', ...range(lastPage - 9, lastPage)];
    return [1, 2, '…', ...range(currentPage - 3, currentPage + 3), '…', lastPage - 1, lastPage];
}

export default function List({
    section,
    columns: columnProps,
    search: searchProps,
    selectable,
    actions,
    rows,
    customTitles,
    pagination,
    listUrl,
    selectionUrl,
}: Props) {
    const { t } = useTranslation('admin');
    const label = (key: string) => String(t(key as 'list.new'));
    const confirm = useAdminConfirm();
    const page = usePage();
    const [selected, setSelected] = useState<number[]>([]);
    const [filtersOpen, setFiltersOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const [loading, setLoading] = useState(false);
    const [failure, setFailure] = useState<Failure | null>(null);
    const [openForm, setOpenForm] = useState<OpenForm | null>(null);
    const opening = useRef(false);
    // Remounts the editable inputs, so a refused value gives way to the saved one.
    const [revision, setRevision] = useState(0);

    const columns = columnProps.map((column) => ({ ...column, label: label(column.label) }));
    type ShownColumn = (typeof columns)[number];
    const sorts: Sort[] = columns
        .filter((column) => column.sortRank !== null && column.sortDirection !== null)
        .sort((first, second) => (first.sortRank ?? 0) - (second.sortRank ?? 0))
        .map((column) => ({ key: column.key, direction: column.sortDirection as Direction }));
    const activeFilters = searchProps.activeCount;
    const showsRank = sorts.length > 1;
    const appliedUrl = new URL(page.url, 'http://admin.invalid');
    const createAction = actions.find((action) => action.key === 'create');
    const placeholder = actions.find((action) => action.key === 'placeholderContent');
    const exportAction = actions.find((action) => action.key === 'export');
    const cellOf = (row: Row, key: string) => row.cells.find((cell) => cell.column === key);
    const mobileColumns = (role: Column['mobile']) => columns.filter((column) => column.mobile === role);
    const customTitleList = customTitles.join(' ');

    /** Shows the failure inside the list, in place of Inertia's error page, for an HTTP error or a lost connection. */
    const failureOptions = (kind: Failure) => ({
        onHttpException: (response: { status: number }) => {
            if (leaveIfSessionEnded(response.status)) return false;
            setFailure(kind);
            setRevision((current) => current + 1);
            return false;
        },
        onNetworkError: () => {
            setFailure(kind);
            setRevision((current) => current + 1);
            return false;
        },
    });

    const listVisitOptions: ListVisitOptions = {
        preserveScroll: true,
        onStart: () => {
            setFailure(null);
            setLoading(true);
        },
        onFinish: () => setLoading(false),
        onSuccess: () => setSelected([]),
        ...failureOptions('load'),
    };

    function visit(url: string) {
        router.get(url, {}, listVisitOptions);
    }

    async function openInModal({ key, url }: Action, recordTitle?: string) {
        if (!url || opening.current) return;
        opening.current = true;
        const form = await loadModalForm(url);
        opening.current = false;
        if (form) {
            // A copy saves where a new record does.
            setOpenForm({ action: key as ModalFormAction, url: url.split('?')[0], form, recordTitle });
        } else {
            notifyAdmin(t('list.requestFailed'), 'error');
        }
    }

    function saved(notice: AdminNotice) {
        setOpenForm(null);
        notifyAdmin(String(t(notice.label, notice.params)), notice.kind);
        refreshAfterSave();
    }

    /** Reloads the applied list. It never sends the save again, so a failure can be retried. */
    function refreshAfterSave() {
        router.reload({ ...listVisitOptions, ...failureOptions('refresh') });
    }

    function search(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const query = new URLSearchParams();
        for (const [name, value] of new FormData(event.currentTarget)) {
            if (value !== '') {
                query.append(name, value as string);
            }
        }
        visit(`${listUrl}?${query}`);
    }

    function searchWithEnter(event: KeyboardEvent<HTMLFormElement>) {
        if (!event.defaultPrevented && event.key === 'Enter' && (event.target as HTMLElement).tagName === 'INPUT') {
            event.preventDefault();
            event.currentTarget.requestSubmit();
        }
    }

    function sortUrl(next: Sort[]): string {
        const url = new URL(appliedUrl);
        for (const key of Array.from(url.searchParams.keys())) {
            if (/^order_(by|type)(\[\])?$/.test(key)) url.searchParams.delete(key);
        }
        for (const { key, direction } of next) {
            url.searchParams.append('order_by[]', key);
            url.searchParams.append('order_type[]', direction);
        }
        return listUrl + url.search;
    }

    const sortOf = (key: string) => sorts.find((sort) => sort.key === key);
    const rankOf = (key: string) => sorts.findIndex((sort) => sort.key === key) + 1;
    const nextDirection = (direction?: Direction): Direction | null =>
        direction === undefined ? 'asc' : direction === 'asc' ? 'desc' : null;

    /** A plain click: the only sorted column cycles asc → desc → default; one among several becomes the only sort, flipped. */
    function singleSorts(key: string): Sort[] {
        const current = sortOf(key);
        if (current && sorts.length > 1) {
            return [{ key, direction: current.direction === 'asc' ? 'desc' : 'asc' }];
        }
        const direction = nextDirection(current?.direction);
        return direction ? [{ key, direction }] : [];
    }

    /** Shift+click and the mobile chips: an unsorted column joins at asc, a sorted one flips, then drops out. */
    function addedSorts(key: string): Sort[] {
        const current = sortOf(key);
        if (!current) return [...sorts, { key, direction: 'asc' }];
        const direction = nextDirection(current.direction);
        return direction
            ? sorts.map((sort) => (sort.key === key ? { key, direction } : sort))
            : sorts.filter((sort) => sort.key !== key);
    }

    function sortLabel(column: ShownColumn, next: Sort[]): string {
        const direction = next.find((sort) => sort.key === column.key)?.direction;
        if (direction) {
            return t(direction === 'asc' ? 'list.sortAscending' : 'list.sortDescending', { column: column.label });
        }
        return t(next.length ? 'list.sortRemove' : 'list.sortClear', { column: column.label });
    }

    const sortIcon = (key: string) => {
        const current = sortOf(key);
        return current ? `fa-solid fa-arrow-${current.direction === 'asc' ? 'up' : 'down'}` : '';
    };

    function pageUrl(target: number): string {
        const url = new URL(appliedUrl);
        url.searchParams.set('page', String(target));
        return listUrl + url.search;
    }

    function sortWithShift(event: MouseEvent, key: string) {
        if (
            event.defaultPrevented ||
            !event.shiftKey ||
            event.button !== 0 ||
            event.metaKey ||
            event.ctrlKey ||
            event.altKey
        )
            return;

        event.preventDefault();
        visit(sortUrl(addedSorts(key)));
    }

    function save(cell: ListCell, value: boolean | string) {
        if (!cell.edit) return;
        router.patch(
            cell.edit.url,
            { field: cell.edit.field, value },
            {
                preserveScroll: true,
                onStart: () => {
                    setFailure(null);
                    setBusy(true);
                },
                onFinish: () => setBusy(false),
                ...failureOptions('action'),
                onError: (errors) => {
                    notifyAdmin(
                        Object.values(errors)
                            .map((error) => t(error as 'list.sortInvalid'))
                            .join(' '),
                        'error',
                    );
                    setRevision((current) => current + 1);
                },
            },
        );
    }

    async function remove(ids: number[], bulk: boolean) {
        const record = rows.find((row) => row.id === ids[0]);
        const deleteUrl = record?.actions.find((action) => action.key === 'delete')?.url;
        const isConfirmed = await confirm({
            title: t(bulk ? 'dialog.deleteItems' : 'dialog.deleteItem'),
            text: bulk
                ? t('dialog.deleteItemsCount', { count: ids.length })
                : t('list.deleteRecord', { record: record?.label }),
            yes: t('list.delete'),
            no: t('list.cancel'),
            destructive: true,
        });
        if (!isConfirmed) return;

        const options = {
            preserveScroll: true,
            onStart: () => {
                setFailure(null);
                setBusy(true);
            },
            onFinish: () => setBusy(false),
            onSuccess: () => setSelected([]),
            ...failureOptions('action'),
        };
        if (bulk) {
            router.delete(selectionUrl, { data: { ids }, ...options });
        } else if (deleteUrl) {
            router.delete(deleteUrl, options);
        }
    }

    function toggle(id: number) {
        setSelected(selected.includes(id) ? selected.filter((selectedId) => selectedId !== id) : [...selected, id]);
    }

    function toggleAll() {
        setSelected(selected.length === rows.length ? [] : rows.map((row) => row.id));
    }

    function cell(row: Row, column: ShownColumn) {
        const current = cellOf(row, column.key);
        if (!current) return null;
        const Cell = CELL_KINDS[column.type];
        return (
            <Cell
                rowId={row.id}
                cell={current}
                label={column.label}
                customTitles={customTitleList}
                controlClass={column.controlClass}
                busy={busy}
                revision={revision}
                onSave={save}
            />
        );
    }

    const isBlocked = busy || loading;

    return (
        <main id="main-list" className="px-page pb-12">
            <section className="relative" aria-busy={isBlocked}>
                <div inert={isBlocked}>
                    <div className="action-bar flex items-center gap-3 py-[1em]">
                        <h1 className="m-0 text-[22px] font-semibold text-foreground">{label(section.label)}</h1>
                        <span className="list-count shrink-0" role="status">
                            {pagination.total}
                        </span>
                        <div className="actions ml-auto flex shrink-0 items-center gap-2">
                            {placeholder?.url && (
                                <PlaceholderContentDialog
                                    url={placeholder.url}
                                    label={label(placeholder.label)}
                                    icon={placeholder.icon}
                                    disabled={busy || loading}
                                    onGenerated={() => router.reload(listVisitOptions)}
                                />
                            )}
                            {exportAction?.options && (
                                <ExportMenu
                                    label={label(exportAction.label)}
                                    icon={exportAction.icon}
                                    formats={exportAction.options}
                                    listSearch={appliedUrl.search}
                                    disabled={isBlocked}
                                />
                            )}
                            {createAction?.url && (
                                <FormLink
                                    action={createAction}
                                    search={appliedUrl.search}
                                    className="btn btn-primary btn-new"
                                    label={label(createAction.label)}
                                    onOpen={() => void openInModal(createAction)}
                                >
                                    <i className={`fa-solid ${createAction.icon}`} aria-hidden="true" />
                                    <span className="max-md:sr-only">{label(createAction.label)}</span>
                                </FormLink>
                            )}
                            {createAction && !createAction.url && (
                                <button
                                    type="button"
                                    className="btn btn-primary btn-new"
                                    aria-label={label(createAction.label)}
                                    disabled
                                >
                                    <i className={`fa-solid ${createAction.icon}`} aria-hidden="true" />
                                    <span className="max-md:sr-only">{label(createAction.label)}</span>
                                </button>
                            )}
                        </div>
                    </div>

                    <form key={page.url} className="search_form" onSubmit={search} onKeyDown={searchWithEnter}>
                        <button
                            type="button"
                            className="btn btn-outline mb-3 w-full sm:hidden"
                            aria-expanded={filtersOpen}
                            aria-controls="list-search-bar"
                            onClick={() => setFiltersOpen(!filtersOpen)}
                        >
                            <i className="fas fa-filter" aria-hidden="true" /> {t('list.filters')}
                            {activeFilters > 0 && (
                                <>
                                    <span className="badge bg-primary" aria-hidden="true">
                                        {activeFilters}
                                    </span>
                                    <span className="sr-only">{t('list.activeFilters', { count: activeFilters })}</span>
                                </>
                            )}
                        </button>
                        <div
                            id="list-search-bar"
                            className={`mb-3 grid grid-cols-12 gap-2 sm:flex sm:items-start ${filtersOpen ? '' : 'max-sm:hidden'}`}
                        >
                            <div
                                className="col-span-12 grid grid-cols-12 gap-2 sm:min-w-0 sm:flex-[0_1_calc(var(--search-cells)*16rem)] sm:grid-cols-[repeat(auto-fit,minmax(11rem,1fr))]"
                                style={{ '--search-cells': searchProps.fields.length + 1 } as CSSProperties}
                            >
                                <div className="col-span-12 sm:col-span-1">
                                    <select
                                        name="per_page"
                                        className="form-select"
                                        aria-label={t('list.pageSize')}
                                        defaultValue={pagination.perPage}
                                    >
                                        {pagination.pageSizes.map((size) => (
                                            <option key={size} value={size}>
                                                {t('list.itemsPerPage', { items: size })}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                {searchProps.fields.map((field) => (
                                    <div
                                        key={field.key}
                                        className={`min-w-0 sm:col-span-1 ${field.type === 'date_range' ? 'col-span-6' : 'col-span-12'}`}
                                    >
                                        <SearchInput field={field} label={label} />
                                    </div>
                                ))}
                            </div>
                            <div className="col-span-12 sm:flex-none">
                                <button type="submit" className="btn btn-outline max-lg:h-[44px]">
                                    <i className="fas fa-search" aria-hidden="true" /> {t('list.search')}
                                </button>
                            </div>
                        </div>
                    </form>

                    {failure && (
                        <div className="alert alert-danger mt-3 flex items-center justify-between gap-3" role="alert">
                            {t(failure === 'refresh' ? 'list.savedNotRefreshed' : 'list.requestFailed')}
                            {failure !== 'load' && (
                                <button
                                    type="button"
                                    className="btn btn-outline"
                                    onClick={() => (failure === 'refresh' ? refreshAfterSave() : visit(page.url))}
                                >
                                    {t('list.refresh')}
                                </button>
                            )}
                        </div>
                    )}

                    {rows.length === 0 ? (
                        <div className="alert alert-info mt-3 flex justify-center">{t('list.noItemFound')}</div>
                    ) : (
                        <>
                            <div
                                role="group"
                                aria-label={t('list.sortBy')}
                                className="mb-2 flex gap-2 overflow-x-auto px-1 py-1 [scrollbar-width:none] md:hidden"
                            >
                                {columns
                                    .filter((column) => column.orderable)
                                    .map((column) => (
                                        <Link
                                            key={column.key}
                                            href={sortUrl(addedSorts(column.key))}
                                            aria-label={sortLabel(column, addedSorts(column.key))}
                                            className={`relative inline-flex h-9 min-w-11 shrink-0 items-center justify-center gap-1.5 rounded-full border px-3.5 text-[13.5px] font-medium whitespace-nowrap before:absolute before:inset-x-0 before:-inset-y-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring ${sortOf(column.key) ? 'border-accent bg-accent text-accent-foreground' : 'border-border bg-card text-foreground'}`}
                                            {...listVisitOptions}
                                        >
                                            {showsRank && rankOf(column.key) > 0 && (
                                                <SortRank
                                                    rank={rankOf(column.key)}
                                                    label={t('list.sortPriority', { rank: rankOf(column.key) })}
                                                />
                                            )}
                                            {column.label}
                                            {sortOf(column.key) && (
                                                <i
                                                    className={`${sortIcon(column.key)} text-[11px]`}
                                                    aria-hidden="true"
                                                />
                                            )}
                                        </Link>
                                    ))}
                            </div>
                            <div className="table-container">
                                <div className="table-responsive">
                                    <table className="admin-table">
                                        <thead>
                                            <tr>
                                                {selectable && (
                                                    <th className="selectable-column">
                                                        <div className="form-check">
                                                            <input
                                                                id="list-select-all"
                                                                type="checkbox"
                                                                className="form-check-input"
                                                                autoComplete="off"
                                                                aria-label={t('list.selectAll')}
                                                                checked={selected.length === rows.length}
                                                                ref={(input) => {
                                                                    if (input) {
                                                                        input.indeterminate =
                                                                            selected.length > 0 &&
                                                                            selected.length < rows.length;
                                                                    }
                                                                }}
                                                                onChange={toggleAll}
                                                            />
                                                            <label
                                                                className="form-check-label"
                                                                htmlFor="list-select-all"
                                                            >
                                                                <span className="sr-only">{t('list.selectAll')}</span>
                                                            </label>
                                                        </div>
                                                    </th>
                                                )}
                                                {columns.map((column) => (
                                                    <th
                                                        key={column.key}
                                                        className={`align-middle ${column.class}`}
                                                        aria-sort={
                                                            rankOf(column.key) === 1
                                                                ? sortOf(column.key)?.direction === 'asc'
                                                                    ? 'ascending'
                                                                    : 'descending'
                                                                : undefined
                                                        }
                                                    >
                                                        <div
                                                            className={`flex items-center gap-1.5 ${column.type === 'boolean' ? 'justify-center' : ''}`}
                                                        >
                                                            {column.orderable ? (
                                                                <Link
                                                                    href={sortUrl(singleSorts(column.key))}
                                                                    aria-label={sortLabel(
                                                                        column,
                                                                        singleSorts(column.key),
                                                                    )}
                                                                    className={`-mx-2 inline-flex h-[26px] items-center gap-1.5 rounded-md px-2 whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring ${sortOf(column.key) ? 'bg-accent text-accent-foreground' : 'hover:text-foreground'}`}
                                                                    {...listVisitOptions}
                                                                    onClick={(event) =>
                                                                        sortWithShift(event, column.key)
                                                                    }
                                                                >
                                                                    {column.label}
                                                                    <i
                                                                        className={`${sortIcon(column.key) || 'fa-solid fa-sort text-muted-foreground opacity-40'} text-[10px]`}
                                                                        aria-hidden="true"
                                                                    />
                                                                    {showsRank && rankOf(column.key) > 0 && (
                                                                        <SortRank
                                                                            rank={rankOf(column.key)}
                                                                            label={t('list.sortPriority', {
                                                                                rank: rankOf(column.key),
                                                                            })}
                                                                        />
                                                                    )}
                                                                </Link>
                                                            ) : (
                                                                column.label
                                                            )}
                                                        </div>
                                                    </th>
                                                ))}
                                                <th className="list-actions">{t('list.actions')}</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {rows.map((row) => (
                                                <tr key={row.id} id={`row_${row.id}`}>
                                                    {selectable && (
                                                        <td className="selectable-column">
                                                            <div className="form-check">
                                                                <input
                                                                    id={`list-select-${row.id}`}
                                                                    type="checkbox"
                                                                    className="form-check-input"
                                                                    autoComplete="off"
                                                                    checked={selected.includes(row.id)}
                                                                    onChange={() => toggle(row.id)}
                                                                />
                                                                <label
                                                                    className="form-check-label text-start"
                                                                    htmlFor={`list-select-${row.id}`}
                                                                >
                                                                    <span className="sr-only">
                                                                        {t('list.selectRecord', { record: row.label })}
                                                                    </span>
                                                                </label>
                                                            </div>
                                                        </td>
                                                    )}
                                                    <td className="list-mobile-summary">
                                                        {mobileColumns('media')
                                                            .slice(0, 1)
                                                            .map((column) => (
                                                                <div key={column.key} className="list-mobile-media">
                                                                    {cell(row, column)}
                                                                </div>
                                                            ))}
                                                        <div className="min-w-0 flex-1">
                                                            {mobileColumns('title')
                                                                .slice(0, 1)
                                                                .map((column) => (
                                                                    <div
                                                                        key={column.key}
                                                                        className="truncate font-medium"
                                                                    >
                                                                        {cell(row, column)}
                                                                    </div>
                                                                ))}
                                                            <div className="truncate font-mono text-[12px] text-muted-foreground">
                                                                {mobileColumns('meta')
                                                                    .map(
                                                                        (column) =>
                                                                            [
                                                                                column.key,
                                                                                cellText(
                                                                                    cellOf(row, column.key)?.value ??
                                                                                        null,
                                                                                ),
                                                                            ] as const,
                                                                    )
                                                                    .filter(([, value]) => value !== '')
                                                                    .map(
                                                                        ([key, value]) =>
                                                                            `${key === 'id' ? '#' : ''}${value}`,
                                                                    )
                                                                    .join(' · ')}
                                                            </div>
                                                        </div>
                                                    </td>
                                                    {columns.map((column) => (
                                                        <td
                                                            key={column.key}
                                                            className={`${column.class} ${column.type === 'boolean' ? 'md:text-center' : ''}`}
                                                            data-list-column={column.key}
                                                            data-list-mobile={column.mobile}
                                                            data-list-label={column.label}
                                                        >
                                                            {cell(row, column)}
                                                        </td>
                                                    ))}
                                                    <td className="list-actions">
                                                        <div className="inline-flex items-center gap-0.5">
                                                            {row.actions.map((action) => (
                                                                <RowAction
                                                                    key={action.key}
                                                                    action={action}
                                                                    search={appliedUrl.search}
                                                                    label={t('list.recordAction', {
                                                                        action: label(action.label),
                                                                        record: row.label,
                                                                    })}
                                                                    onDelete={() => remove([row.id], false)}
                                                                    onPost={(url) => router.post(url)}
                                                                    onOpen={() => void openInModal(action, row.label)}
                                                                />
                                                            ))}
                                                        </div>
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                                {pagination.lastPage > 1 && (
                                    <nav
                                        aria-label={t('list.pagination')}
                                        className="flex flex-wrap items-center gap-3 border-t px-4 py-2 text-[13px] text-muted-foreground"
                                    >
                                        <p>
                                            {t('list.pageRange', {
                                                from: pagination.from ?? 0,
                                                to: pagination.to ?? 0,
                                                total: pagination.total,
                                            })}
                                        </p>
                                        <div className="ml-auto flex items-center gap-1">
                                            <PageStep
                                                url={
                                                    pagination.currentPage > 1
                                                        ? pageUrl(pagination.currentPage - 1)
                                                        : null
                                                }
                                                rel="prev"
                                                icon="fa-chevron-left"
                                                label={t('list.previous')}
                                                visitOptions={listVisitOptions}
                                            />
                                            {pagesWindow(pagination.currentPage, pagination.lastPage).map(
                                                (item, index) =>
                                                    item === '…' ? (
                                                        <span
                                                            key={index}
                                                            className="hidden px-1 sm:inline-flex"
                                                            aria-disabled="true"
                                                        >
                                                            {item}
                                                        </span>
                                                    ) : item === pagination.currentPage ? (
                                                        <span
                                                            key={index}
                                                            className="list-page-link hidden sm:inline-flex"
                                                            aria-current="page"
                                                        >
                                                            {item}
                                                        </span>
                                                    ) : (
                                                        <Link
                                                            key={index}
                                                            className="list-page-link hidden sm:inline-flex"
                                                            href={pageUrl(item)}
                                                            aria-label={t('list.goToPage', { page: item })}
                                                            {...listVisitOptions}
                                                        >
                                                            {item}
                                                        </Link>
                                                    ),
                                            )}
                                            <PageStep
                                                url={
                                                    pagination.currentPage < pagination.lastPage
                                                        ? pageUrl(pagination.currentPage + 1)
                                                        : null
                                                }
                                                rel="next"
                                                icon="fa-chevron-right"
                                                label={t('list.next')}
                                                visitOptions={listVisitOptions}
                                            />
                                        </div>
                                    </nav>
                                )}
                            </div>
                            {selectable && selected.length > 0 && (
                                <div className="list-bulk-bar">
                                    <span>
                                        {t('list.selectedRows')}
                                        <span className="font-mono">{selected.length}</span>
                                    </span>
                                    <button
                                        type="button"
                                        className="btn btn-outline-danger"
                                        disabled={isBlocked}
                                        onClick={() => remove(selected, true)}
                                    >
                                        <i className="fa-solid fa-trash" aria-hidden="true" />
                                        <span className="max-md:sr-only">{t('list.delete')}</span>
                                    </button>
                                </div>
                            )}
                        </>
                    )}
                </div>
                {loading && (
                    <div
                        className="absolute inset-0 z-30 flex items-center justify-center bg-card/70"
                        role="status"
                        aria-label={t('list.loading')}
                    >
                        <i className="fas fa-spinner fa-spin text-primary" aria-hidden="true" />
                    </div>
                )}
            </section>
            {openForm && (
                <ModalForm<AdminNotice>
                    {...openForm}
                    model={label(section.label)}
                    onSaved={saved}
                    onClose={() => setOpenForm(null)}
                />
            )}
        </main>
    );
}

function SortRank({ rank, label }: { rank: number; label: string }) {
    return (
        <>
            <span
                className="inline-flex size-[15px] items-center justify-center rounded-full bg-primary font-mono text-[10px] font-semibold text-primary-foreground"
                aria-hidden="true"
            >
                {rank}
            </span>
            <span className="sr-only">{label}</span>
        </>
    );
}

function PageStep(props: {
    url: string | null;
    rel: 'prev' | 'next';
    icon: string;
    label: string;
    visitOptions: ListVisitOptions;
}) {
    if (!props.url) {
        return (
            <span className="list-page-link" aria-disabled="true">
                <i className={`fas ${props.icon}`} aria-hidden="true" />
                <span className="sr-only">{props.label}</span>
            </span>
        );
    }
    return (
        <Link
            className="list-page-link"
            href={props.url}
            rel={props.rel}
            aria-label={props.label}
            {...props.visitOptions}
        >
            <i className={`fas ${props.icon}`} aria-hidden="true" />
        </Link>
    );
}

function SuggestFilter({ field, caption }: { field: SearchField; caption: string }) {
    const initial = field.options[0];
    const [selected, setSelected] = useState(
        initial ? { value: Number(initial.value), label: initial.label } : undefined,
    );
    return (
        <>
            <input type="hidden" name={field.key} value={selected?.value ?? ''} />
            <SearchableSelect
                attributes={{ id: `search-${field.key}`, 'aria-label': caption }}
                placeholder={caption}
                suggestUrl={field.suggestUrl}
                selected={selected}
                onChange={(option) =>
                    setSelected(option?.value == null ? undefined : { value: option.value, label: option.label })
                }
            />
        </>
    );
}

function SearchInput({ field, label }: { field: SearchField; label: (key: string) => string }) {
    const caption = label(field.label);
    const value = field.value === null ? '' : String(field.value);

    if (field.type === 'suggest') return <SuggestFilter field={field} caption={caption} />;
    if (field.type === 'date_range') {
        return (
            <input
                name={field.key}
                type="date"
                defaultValue={value}
                aria-label={caption}
                title={caption}
                className="form-control"
            />
        );
    }

    if (field.type === 'select' || field.type === 'relation') {
        return (
            <select name={field.key} className="form-select" aria-label={caption} defaultValue={value}>
                <option value="">{caption}</option>
                {field.options.map((option) => (
                    <option key={option.value} value={option.value}>
                        {field.type === 'select' ? label(option.label) : option.label}
                    </option>
                ))}
            </select>
        );
    }

    return (
        <input
            name={field.key}
            type={field.type === 'number' ? 'number' : 'text'}
            defaultValue={value}
            placeholder={caption}
            aria-label={caption}
            className="form-control"
            autoComplete="off"
        />
    );
}

/** A link to a form, which an ordinary click opens in a modal where the section asks for one. */
function FormLink({
    action,
    search,
    className,
    label,
    onOpen,
    children,
}: {
    action: Action;
    search: string;
    className: string;
    label: string;
    onOpen: () => void;
    children: ReactNode;
}) {
    function open(event: MouseEvent<Element>) {
        if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        onOpen();
    }

    return (
        <Link
            href={withListSearch(action.url ?? '', search)}
            className={className}
            aria-label={label}
            {...(action.mode === 'modal' && { 'aria-haspopup': 'dialog' as const, onClick: open })}
        >
            {children}
        </Link>
    );
}

function RowAction(props: {
    action: Action;
    search: string;
    label: string;
    onDelete: () => void;
    onPost: (url: string) => void;
    onOpen: () => void;
}) {
    const { action } = props;
    const icon = <i className={`fa-solid ${action.icon}`} aria-hidden="true" />;
    const canDelete = action.method === 'DELETE' && Boolean(action.url);

    if ((action.mode === 'link' || action.mode === 'modal') && action.method === 'GET' && action.url) {
        return (
            <FormLink
                action={action}
                search={props.search}
                className="btn btn-outline"
                label={props.label}
                onOpen={props.onOpen}
            >
                {icon}
            </FormLink>
        );
    }

    const { url } = action;
    if (action.mode === 'link' && action.method === 'POST' && url) {
        return (
            <button
                type="button"
                className="btn btn-outline"
                aria-label={props.label}
                onClick={() => props.onPost(url)}
            >
                {icon}
            </button>
        );
    }

    return (
        <button
            type="button"
            className={action.method === 'DELETE' ? 'btn btn-outline-danger' : 'btn btn-outline'}
            aria-label={props.label}
            disabled={!canDelete}
            onClick={canDelete ? props.onDelete : undefined}
        >
            {icon}
        </button>
    );
}

List.layout = AdminLayout;
