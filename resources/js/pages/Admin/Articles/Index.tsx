// Port of eraCmsPhp resources/views/admin/list.blade.php and components/admin/AdminList*.vue for the "articles" section
// (config/eraCms/admin/list.php). The server filters, sorts and pages: the page only builds the addresses that ask for it.
// "Esporta" and "Copia" are drawn as in the PHP list but stay disabled until the export and the copy exist.
// "Nuovo" and "Modifica" carry the list's query string, for the form's "Torna alla lista" to come back to it.
import { Link, router, usePage } from '@inertiajs/react';
import { useState, type CSSProperties, type FormEvent, type KeyboardEvent, type MouseEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { notifyAdmin, useAdminConfirm } from '../../../components/admin/AdminNotifier';
import AdminLayout from '../../../layouts/AdminLayout';

type ArticleRow = {
    id: number;
    parent: string | null;
    title: string;
    slug: string | null;
    isActive: boolean;
    sort: number;
    createdAt: string;
    updatedAt: string;
    url: string;
    editUrl: string;
};

type Paginated<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    from: number | null;
    to: number | null;
    total: number;
};

type ColumnKey = 'id' | 'parent' | 'title' | 'slug' | 'is_active' | 'sort' | 'created_at' | 'updated_at';
type Direction = 'asc' | 'desc';
type Sort = { key: ColumnKey; direction: Direction };

type Filters = {
    parent_id: number | null;
    is_active: number | null;
    title: string | null;
    slug: string | null;
    sort: number | null;
};

type Props = {
    articles: Paginated<ArticleRow>;
    filters: Filters;
    sorts: Sort[];
    perPage: number;
    pageSizes: number[];
    parents: { value: number; label: string }[];
    listUrl: string;
    createUrl: string;
    selectionUrl: string;
};

type Column = {
    key: ColumnKey;
    label: string;
    type: 'text' | 'relation' | 'boolean' | 'editable' | 'date';
    orderable: boolean;
    className?: string;
    /** Where the column sits in the card a row becomes below 768px (ListMobileRole.php). */
    mobile: 'title' | 'meta' | 'control' | 'hidden';
};

const FILTER_KEYS = ['parent_id', 'is_active', 'title', 'slug', 'sort'] as const;

/** Laravel's default window: three pages on each side and two at each end, as AdminListPagination.vue. */
function pagesWindow(currentPage: number, lastPage: number): (number | '…')[] {
    const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => from + index);
    if (lastPage < 14) return range(1, lastPage);
    if (currentPage <= 7) return [...range(1, 10), '…', lastPage - 1, lastPage];
    if (currentPage > lastPage - 7) return [1, 2, '…', ...range(lastPage - 9, lastPage)];
    return [1, 2, '…', ...range(currentPage - 3, currentPage + 3), '…', lastPage - 1, lastPage];
}

export default function Index({
    articles,
    filters,
    sorts,
    perPage,
    pageSizes,
    parents,
    listUrl,
    createUrl,
    selectionUrl,
}: Props) {
    const { t } = useTranslation('admin');
    const confirm = useAdminConfirm();
    const page = usePage();
    const [selected, setSelected] = useState<number[]>([]);
    const [filtersOpen, setFiltersOpen] = useState(false);
    const [busy, setBusy] = useState(false);
    const [loading, setLoading] = useState(false);
    // Remounts the Ordinamento inputs, so a refused value gives way to the saved one.
    const [revision, setRevision] = useState(0);

    const columns: Column[] = [
        { key: 'id', label: t('column.id'), type: 'text', orderable: true, mobile: 'meta' },
        { key: 'parent', label: t('column.parent'), type: 'relation', orderable: false, mobile: 'meta' },
        { key: 'title', label: t('column.title'), type: 'text', orderable: true, className: 'w-2/12', mobile: 'title' },
        { key: 'slug', label: t('column.slug'), type: 'text', orderable: true, mobile: 'hidden' },
        { key: 'is_active', label: t('column.isActive'), type: 'boolean', orderable: true, mobile: 'control' },
        {
            key: 'sort',
            label: t('column.sort'),
            type: 'editable',
            orderable: true,
            className: 'w-20',
            mobile: 'control',
        },
        { key: 'created_at', label: t('column.createdAt'), type: 'date', orderable: true, mobile: 'hidden' },
        { key: 'updated_at', label: t('column.updatedAt'), type: 'date', orderable: true, mobile: 'hidden' },
    ];
    const rows = articles.data;
    const activeFilters = FILTER_KEYS.filter((key) => filters[key] !== null && filters[key] !== '').length;
    const showsRank = sorts.length > 1;
    const appliedUrl = new URL(page.url, 'http://admin.invalid');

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

    const sortOf = (key: ColumnKey) => sorts.find((sort) => sort.key === key);
    const rankOf = (key: ColumnKey) => sorts.findIndex((sort) => sort.key === key) + 1;
    const nextDirection = (direction?: Direction): Direction | null =>
        direction === undefined ? 'asc' : direction === 'asc' ? 'desc' : null;

    /** A plain click: the only sorted column cycles asc → desc → default; one among several becomes the only sort, flipped. */
    function singleSorts(key: ColumnKey): Sort[] {
        const current = sortOf(key);
        if (current && sorts.length > 1) {
            return [{ key, direction: current.direction === 'asc' ? 'desc' : 'asc' }];
        }
        const direction = nextDirection(current?.direction);
        return direction ? [{ key, direction }] : [];
    }

    /** Shift+click and the mobile chips: an unsorted column joins at asc, a sorted one flips, then drops out. */
    function addedSorts(key: ColumnKey): Sort[] {
        const current = sortOf(key);
        if (!current) return [...sorts, { key, direction: 'asc' }];
        const direction = nextDirection(current.direction);
        return direction
            ? sorts.map((sort) => (sort.key === key ? { key, direction } : sort))
            : sorts.filter((sort) => sort.key !== key);
    }

    function sortLabel(column: Column, next: Sort[]): string {
        const direction = next.find((sort) => sort.key === column.key)?.direction;
        if (direction) {
            return t(direction === 'asc' ? 'list.sortAscending' : 'list.sortDescending', { column: column.label });
        }
        return t(next.length ? 'list.sortRemove' : 'list.sortClear', { column: column.label });
    }

    const sortIcon = (key: ColumnKey) => {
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

    function save(row: ArticleRow, change: { is_active: boolean } | { sort: string }) {
        router.patch(row.url, change, {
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
        });
    }

    async function remove(ids: number[], bulk: boolean) {
        const record = rows.find((row) => row.id === ids[0]);
        const isConfirmed = await confirm({
            title: t(bulk ? 'dialog.deleteItems' : 'dialog.deleteItem'),
            text: bulk
                ? t('dialog.deleteItemsCount', { count: ids.length })
                : t('list.recordAction', { action: t('list.delete'), record: record?.title }),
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
        } else if (record) {
            router.delete(record.url, options);
        }
    }

    function toggle(id: number) {
        setSelected(selected.includes(id) ? selected.filter((selectedId) => selectedId !== id) : [...selected, id]);
    }

    function toggleAll() {
        setSelected(selected.length === rows.length ? [] : rows.map((row) => row.id));
    }

    function cell(row: ArticleRow, column: Column) {
        switch (column.key) {
            case 'is_active':
                return (
                    <button
                        type="button"
                        role="switch"
                        className="list-switch"
                        aria-label={column.label}
                        aria-checked={row.isActive}
                        data-pending={busy || undefined}
                        disabled={busy}
                        onClick={() => save(row, { is_active: !row.isActive })}
                    />
                );
            case 'sort':
                return (
                    <input
                        key={`${row.id}-${row.sort}-${revision}`}
                        type="text"
                        className="form-control"
                        autoComplete="off"
                        aria-label={column.label}
                        defaultValue={row.sort}
                        disabled={busy}
                        onBlur={(event) => {
                            if (event.target.value !== String(row.sort)) {
                                save(row, { sort: event.target.value.trim() });
                            }
                        }}
                        onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()}
                    />
                );
            case 'id':
                return row.id;
            case 'parent':
                return row.parent;
            case 'title':
                return row.title;
            case 'slug':
                return row.slug;
            case 'created_at':
                return row.createdAt;
            case 'updated_at':
                return row.updatedAt;
        }
    }

    const isBlocked = busy || loading;

    return (
        <main id="main-list" className="px-page pb-12">
            <section className="relative" aria-busy={isBlocked}>
                <div inert={isBlocked}>
                    <div className="action-bar flex items-center gap-3 py-[1em]">
                        <h1 className="m-0 text-[22px] font-semibold text-foreground">{t('section.articles')}</h1>
                        <span className="list-count shrink-0" role="status">
                            {articles.total}
                        </span>
                        <div className="actions ml-auto flex shrink-0 items-center gap-2">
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
                            <Link
                                href={createUrl + appliedUrl.search}
                                className="btn btn-primary btn-new"
                                aria-label={t('list.new')}
                            >
                                <i className="fa-solid fa-plus" aria-hidden="true" />
                                <span className="max-md:sr-only">{t('list.new')}</span>
                            </Link>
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
                                style={{ '--search-cells': FILTER_KEYS.length + 1 } as CSSProperties}
                            >
                                <div className="col-span-12 sm:col-span-1">
                                    <select
                                        name="per_page"
                                        className="form-select"
                                        aria-label={t('list.pageSize')}
                                        defaultValue={perPage}
                                    >
                                        {pageSizes.map((size) => (
                                            <option key={size} value={size}>
                                                {t('list.itemsPerPage', { items: size })}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="col-span-12 min-w-0 sm:col-span-1">
                                    <select
                                        name="parent_id"
                                        className="form-select"
                                        aria-label={t('column.parent')}
                                        defaultValue={filters.parent_id ?? ''}
                                    >
                                        <option value="">{t('column.parent')}</option>
                                        {parents.map((parent) => (
                                            <option key={parent.value} value={parent.value}>
                                                {parent.label}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div className="col-span-12 min-w-0 sm:col-span-1">
                                    <select
                                        name="is_active"
                                        className="form-select"
                                        aria-label={t('column.isActive')}
                                        defaultValue={filters.is_active ?? ''}
                                    >
                                        <option value="">{t('column.isActive')}</option>
                                        <option value="0">{t('list.no')}</option>
                                        <option value="1">{t('list.yes')}</option>
                                    </select>
                                </div>
                                {(['title', 'slug'] as const).map((key) => (
                                    <div key={key} className="col-span-12 min-w-0 sm:col-span-1">
                                        <input
                                            name={key}
                                            type="text"
                                            defaultValue={filters[key] ?? ''}
                                            placeholder={t(`column.${key}`)}
                                            aria-label={t(`column.${key}`)}
                                            className="form-control"
                                            autoComplete="off"
                                        />
                                    </div>
                                ))}
                                <div className="col-span-12 min-w-0 sm:col-span-1">
                                    <input
                                        name="sort"
                                        type="number"
                                        defaultValue={filters.sort ?? ''}
                                        placeholder={t('column.sort')}
                                        aria-label={t('column.sort')}
                                        className="form-control"
                                        autoComplete="off"
                                    />
                                </div>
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
                                                        <label className="form-check-label" htmlFor="list-select-all">
                                                            <span className="sr-only">{t('list.selectAll')}</span>
                                                        </label>
                                                    </div>
                                                </th>
                                                {columns.map((column) => (
                                                    <th
                                                        key={column.key}
                                                        className={`align-middle ${column.className ?? ''}`}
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
                                                                    {t('list.selectRecord', { record: row.title })}
                                                                </span>
                                                            </label>
                                                        </div>
                                                    </td>
                                                    <td className="list-mobile-summary">
                                                        <div className="min-w-0 flex-1">
                                                            <div className="truncate font-medium">{row.title}</div>
                                                            <div className="truncate font-mono text-[12px] text-muted-foreground">
                                                                {[`#${row.id}`, row.parent].filter(Boolean).join(' · ')}
                                                            </div>
                                                        </div>
                                                    </td>
                                                    {columns.map((column) => (
                                                        <td
                                                            key={column.key}
                                                            className={`${column.className ?? ''} ${column.type === 'boolean' ? 'md:text-center' : ''}`}
                                                            data-list-column={column.key}
                                                            data-list-mobile={column.mobile}
                                                            data-list-label={column.label}
                                                        >
                                                            {cell(row, column)}
                                                        </td>
                                                    ))}
                                                    <td className="list-actions">
                                                        <div className="inline-flex items-center gap-0.5">
                                                            <Link
                                                                href={row.editUrl + appliedUrl.search}
                                                                className="btn btn-outline"
                                                                aria-label={t('list.recordAction', {
                                                                    action: t('list.edit'),
                                                                    record: row.title,
                                                                })}
                                                            >
                                                                <i className="fa-solid fa-edit" aria-hidden="true" />
                                                            </Link>
                                                            <button
                                                                type="button"
                                                                className="btn btn-outline"
                                                                aria-label={t('list.recordAction', {
                                                                    action: t('list.copy'),
                                                                    record: row.title,
                                                                })}
                                                                disabled
                                                            >
                                                                <i className="fa-solid fa-copy" aria-hidden="true" />
                                                            </button>
                                                            <button
                                                                type="button"
                                                                className="btn btn-outline-danger"
                                                                aria-label={t('list.recordAction', {
                                                                    action: t('list.delete'),
                                                                    record: row.title,
                                                                })}
                                                                onClick={() => remove([row.id], false)}
                                                            >
                                                                <i className="fa-solid fa-trash" aria-hidden="true" />
                                                            </button>
                                                        </div>
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                                {articles.last_page > 1 && (
                                    <nav
                                        aria-label={t('list.pagination')}
                                        className="flex flex-wrap items-center gap-3 border-t px-4 py-2 text-[13px] text-muted-foreground"
                                    >
                                        <p>
                                            {t('list.pageRange', {
                                                from: articles.from ?? 0,
                                                to: articles.to ?? 0,
                                                total: articles.total,
                                            })}
                                        </p>
                                        <div className="ml-auto flex items-center gap-1">
                                            <PageStep
                                                url={
                                                    articles.current_page > 1
                                                        ? pageUrl(articles.current_page - 1)
                                                        : null
                                                }
                                                rel="prev"
                                                icon="fa-chevron-left"
                                                label={t('list.previous')}
                                                follow={follow}
                                            />
                                            {pagesWindow(articles.current_page, articles.last_page).map((item, index) =>
                                                item === '…' ? (
                                                    <span
                                                        key={index}
                                                        className="hidden px-1 sm:inline-flex"
                                                        aria-disabled="true"
                                                    >
                                                        {item}
                                                    </span>
                                                ) : item === articles.current_page ? (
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
                                                    articles.current_page < articles.last_page
                                                        ? pageUrl(articles.current_page + 1)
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
                            {selected.length > 0 && (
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

Index.layout = AdminLayout;
