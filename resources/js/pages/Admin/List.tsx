// Port of eraCmsPhp resources/views/admin/list.blade.php and components/admin/AdminList*.vue: one page draws the list of
// every Admin Section from the props of AdminListData::toArray, built from the section's entry in the central list
// configuration (src/config/admin_list.rs). The server filters, sorts and pages: the page only builds the addresses.
// An action without a url (export, copy, view) is drawn as in the PHP list but stays disabled until it exists.
// "Nuovo" and "Modifica" carry the list's query string, for the form's "Torna alla lista" to come back to it.
import { Link, router, usePage } from '@inertiajs/react';
import { useState, type CSSProperties, type FormEvent, type KeyboardEvent, type MouseEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { notifyAdmin, useAdminConfirm } from '../../components/admin/AdminNotifier';
import AdminLayout from '../../layouts/AdminLayout';

type Direction = 'asc' | 'desc';
type Sort = { key: string; direction: Direction };

type Column = {
    key: string;
    /** A Label key. */
    label: string;
    type: 'text' | 'relation' | 'boolean' | 'editable' | 'date';
    class: string;
    /** Where the column sits in the card a row becomes below 768px (ListMobileRole.php). */
    mobile: 'title' | 'meta' | 'control' | 'hidden';
    orderable: boolean;
    sortDirection: Direction | null;
    sortRank: number | null;
};

type SearchField = {
    key: string;
    type: 'text' | 'number' | 'select' | 'relation';
    /** A Label key. */
    label: string;
    value: string | number | null;
    /** The labels of a select are Label keys, those of a relation are record titles. */
    options: { value: string; label: string }[];
};

type Action = { key: string; url: string | null; method: 'GET' | 'DELETE' };

type Cell = {
    column: string;
    value: string | number | boolean | null;
    edit: { url: string; field: string } | null;
};

type Row = { id: number; label: string; cells: Cell[]; actions: Action[] };

type Props = {
    section: { key: string; label: string };
    columns: Column[];
    search: { fields: SearchField[]; activeCount: number };
    selectable: boolean;
    actions: Action[];
    rows: Row[];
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

const ROW_ACTION_ICONS: Record<string, string> = {
    edit: 'fa-edit',
    view: 'fa-eye',
    copy: 'fa-copy',
    delete: 'fa-trash',
};

/** Laravel's default window: three pages on each side and two at each end, as AdminListPagination.vue. */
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
    const exportAction = actions.find((action) => action.key === 'export');
    const cellOf = (row: Row, key: string) => row.cells.find((cell) => cell.column === key);
    const mobileColumns = (role: Column['mobile']) => columns.filter((column) => column.mobile === role);

    function visit(url: URL | string) {
        const target = typeof url === 'string' ? url : listUrl + url.search;
        router.get(
            target,
            {},
            {
                preserveScroll: true,
                onStart: () => setLoading(true),
                onFinish: () => setLoading(false),
                onSuccess: () => setSelected([]),
            },
        );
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
        if (event.key === 'Enter' && (event.target as HTMLElement).tagName === 'INPUT') {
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

    function follow(event: MouseEvent<HTMLAnchorElement>, url: string) {
        if (event.button !== 0 || event.metaKey || event.ctrlKey || event.altKey) return;
        event.preventDefault();
        visit(url);
    }

    function save(cell: Cell, value: boolean | string) {
        if (!cell.edit) return;
        router.patch(
            cell.edit.url,
            { [cell.edit.field]: value },
            {
                preserveScroll: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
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
                : t('list.recordAction', { action: t('list.delete'), record: record?.label }),
            yes: t('list.delete'),
            no: t('list.cancel'),
            destructive: true,
        });
        if (!isConfirmed) return;

        const options = {
            preserveScroll: true,
            onStart: () => setBusy(true),
            onFinish: () => setBusy(false),
            onSuccess: () => setSelected([]),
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
        if (current.edit && column.type === 'boolean') {
            return (
                <button
                    type="button"
                    role="switch"
                    className="list-switch"
                    aria-label={column.label}
                    aria-checked={current.value === true}
                    data-pending={busy || undefined}
                    disabled={busy}
                    onClick={() => save(current, !current.value)}
                />
            );
        }
        if (current.edit) {
            const saved = String(current.value ?? '');
            return (
                <input
                    key={`${row.id}-${saved}-${revision}`}
                    type="text"
                    className="form-control"
                    autoComplete="off"
                    aria-label={column.label}
                    defaultValue={saved}
                    disabled={busy}
                    onBlur={(event) => {
                        if (event.target.value !== saved) {
                            save(current, event.target.value.trim());
                        }
                    }}
                    onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
                />
            );
        }
        if (column.type === 'boolean') {
            const status = t(current.value ? 'list.activeOn' : 'list.activeOff');
            return (
                <span className="bool-status">
                    <span className={current.value ? 'bool-on' : 'bool-off'} role="img" aria-label={status}>
                        <i className={`fa-solid fa-${current.value ? 'check' : 'times'}`} aria-hidden="true" />
                    </span>
                </span>
            );
        }
        return current.value;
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
                            {exportAction && (
                                <div className="btn-group">
                                    <button
                                        type="button"
                                        className="btn btn-outline dropdown-toggle"
                                        aria-label={t('list.export')}
                                        disabled
                                    >
                                        <i className="fa-solid fa-file-excel" aria-hidden="true" />
                                        <span className="max-md:sr-only">{t('list.export')}</span>
                                    </button>
                                </div>
                            )}
                            {createAction?.url && (
                                <Link
                                    href={createAction.url + appliedUrl.search}
                                    className="btn btn-primary btn-new"
                                    aria-label={t('list.new')}
                                >
                                    <i className="fa-solid fa-plus" aria-hidden="true" />
                                    <span className="max-md:sr-only">{t('list.new')}</span>
                                </Link>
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
                                    <div key={field.key} className="col-span-12 min-w-0 sm:col-span-1">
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
                                        <a
                                            key={column.key}
                                            href={sortUrl(addedSorts(column.key))}
                                            aria-label={sortLabel(column, addedSorts(column.key))}
                                            className={`relative inline-flex h-9 min-w-11 shrink-0 items-center justify-center gap-1.5 rounded-full border px-3.5 text-[13.5px] font-medium whitespace-nowrap before:absolute before:inset-x-0 before:-inset-y-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring ${sortOf(column.key) ? 'border-accent bg-accent text-accent-foreground' : 'border-border bg-card text-foreground'}`}
                                            onClick={(event) => follow(event, sortUrl(addedSorts(column.key)))}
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
                                        </a>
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
                                                                <a
                                                                    href={sortUrl(singleSorts(column.key))}
                                                                    aria-label={sortLabel(
                                                                        column,
                                                                        singleSorts(column.key),
                                                                    )}
                                                                    className={`-mx-2 inline-flex h-[26px] items-center gap-1.5 rounded-md px-2 whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring ${sortOf(column.key) ? 'bg-accent text-accent-foreground' : 'hover:text-foreground'}`}
                                                                    onClick={(event) =>
                                                                        follow(
                                                                            event,
                                                                            sortUrl(
                                                                                event.shiftKey
                                                                                    ? addedSorts(column.key)
                                                                                    : singleSorts(column.key),
                                                                            ),
                                                                        )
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
                                                                </a>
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
                                                        <div className="min-w-0 flex-1">
                                                            {mobileColumns('title')
                                                                .slice(0, 1)
                                                                .map((column) => (
                                                                    <div
                                                                        key={column.key}
                                                                        className="truncate font-medium"
                                                                    >
                                                                        {cellOf(row, column.key)?.value}
                                                                    </div>
                                                                ))}
                                                            <div className="truncate font-mono text-[12px] text-muted-foreground">
                                                                {mobileColumns('meta')
                                                                    .map(
                                                                        (column) =>
                                                                            [
                                                                                column.key,
                                                                                cellOf(row, column.key)?.value,
                                                                            ] as const,
                                                                    )
                                                                    .filter(
                                                                        ([, value]) =>
                                                                            value !== null &&
                                                                            value !== undefined &&
                                                                            value !== '',
                                                                    )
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
                                                                        action: label(`list.${action.key}`),
                                                                        record: row.label,
                                                                    })}
                                                                    onDelete={() => remove([row.id], false)}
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
                                                follow={follow}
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
                                                        <a
                                                            key={index}
                                                            className="list-page-link hidden sm:inline-flex"
                                                            href={pageUrl(item)}
                                                            aria-label={t('list.goToPage', { page: item })}
                                                            onClick={(event) => follow(event, pageUrl(item))}
                                                        >
                                                            {item}
                                                        </a>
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
                                                follow={follow}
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
    follow: (event: MouseEvent<HTMLAnchorElement>, url: string) => void;
}) {
    if (!props.url) {
        return (
            <span className="list-page-link" aria-disabled="true">
                <i className={`fas ${props.icon}`} aria-hidden="true" />
                <span className="sr-only">{props.label}</span>
            </span>
        );
    }
    const url = props.url;

    return (
        <a
            className="list-page-link"
            href={url}
            rel={props.rel}
            aria-label={props.label}
            onClick={(event) => props.follow(event, url)}
        >
            <i className={`fas ${props.icon}`} aria-hidden="true" />
        </a>
    );
}

function SearchInput({ field, label }: { field: SearchField; label: (key: string) => string }) {
    const caption = label(field.label);
    const value = field.value === null ? '' : String(field.value);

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

function RowAction(props: { action: Action; search: string; label: string; onDelete: () => void }) {
    const { action } = props;
    const icon = <i className={`fa-solid ${ROW_ACTION_ICONS[action.key] ?? 'fa-circle'}`} aria-hidden="true" />;

    if (action.url && action.method === 'GET') {
        return (
            <Link href={action.url + props.search} className="btn btn-outline" aria-label={props.label}>
                {icon}
            </Link>
        );
    }

    return (
        <button
            type="button"
            className={action.key === 'delete' ? 'btn btn-outline-danger' : 'btn btn-outline'}
            aria-label={props.label}
            disabled={!action.url}
            onClick={action.url ? props.onDelete : undefined}
        >
            {icon}
        </button>
    );
}

List.layout = AdminLayout;
