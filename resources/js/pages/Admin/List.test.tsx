// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, expect, it, vi } from 'vite-plus/test';
import type { ComponentProps, ReactNode } from 'react';
import { createAdminI18n } from '../../i18n/admin';
import List from './List';

type ListProps = ComponentProps<typeof List>;
type VisitOptions = {
    onStart?: () => void;
    onHttpException?: (response: { status: number }) => boolean | void;
    onNetworkError?: (error: Error) => boolean | void;
};

const inertia = vi.hoisted(() => ({
    router: { get: vi.fn(), patch: vi.fn(), delete: vi.fn(), post: vi.fn(), reload: vi.fn() },
    url: '/admin-era/list/articles?page=2',
}));
const ask = vi.hoisted(() => vi.fn());
const notify = vi.hoisted(() => vi.fn());

vi.mock('@inertiajs/react', async () => {
    const { createElement } = await import('react');
    return {
        router: inertia.router,
        usePage: () => ({ url: inertia.url, flash: {}, props: {} }),
        Link: ({
            children,
            href,
            onClick,
        }: {
            children?: ReactNode;
            href?: string;
            onClick?: (event: { preventDefault: () => void }) => void;
        }) =>
            createElement(
                'a',
                {
                    href,
                    onClick: (event: { preventDefault: () => void }) => {
                        event.preventDefault();
                        onClick?.(event);
                    },
                },
                children,
            ),
    };
});

vi.mock('../../components/admin/AdminNotifier', () => ({
    useAdminConfirm: () => ask,
    notifyAdmin: (...args: unknown[]) => notify(...args),
}));

vi.mock('../../layouts/AdminLayout', () => ({ default: () => null }));

function makeProps(): ListProps {
    return {
        section: { key: 'articles', label: 'section.articles' },
        columns: [
            {
                key: 'title',
                label: 'column.title',
                type: 'editable',
                class: '',
                controlClass: '',
                mobile: 'title',
                orderable: false,
                sortDirection: null,
                sortRank: null,
            },
        ],
        search: { fields: [], activeCount: 0 },
        selectable: false,
        actions: [],
        rows: [
            {
                id: 7,
                label: 'Saved title',
                cells: [
                    {
                        column: 'title',
                        value: 'Saved title',
                        edit: { url: '/admin-era/list/articles/7', field: 'title' },
                    },
                ],
                actions: [
                    {
                        key: 'delete',
                        label: 'list.delete',
                        icon: 'fa-trash',
                        mode: 'dialog',
                        url: '/admin-era/list/articles/7',
                        method: 'DELETE',
                    },
                ],
            },
        ],
        customTitles: [],
        pagination: { total: 1, perPage: 25, currentPage: 2, lastPage: 2, from: 1, to: 1, pageSizes: [25] },
        listUrl: '/admin-era/list/articles',
        selectionUrl: '/admin-era/list/articles/selection',
    };
}

let unmount = () => {};

afterEach(() => {
    unmount();
    unmount = () => {};
    inertia.router.get.mockReset();
    inertia.router.patch.mockReset();
    inertia.router.delete.mockReset();
    inertia.router.reload.mockReset();
    vi.unstubAllGlobals();
    inertia.url = '/admin-era/list/articles?page=2';
    ask.mockReset();
    notify.mockClear();
});

function renderList(props: ListProps = makeProps(), i18n = createAdminI18n()): HTMLElement {
    const container = document.body.appendChild(document.createElement('div'));
    const root = createRoot(container);
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <List {...props} />
            </I18nextProvider>,
        ),
    );
    unmount = () => {
        flushSync(() => root.unmount());
        container.remove();
    };
    return container;
}

function alertText(container: HTMLElement): string {
    return container.querySelector('[role="alert"]')?.textContent ?? '';
}

function refreshButton(container: HTMLElement): HTMLButtonElement | null {
    return (
        Array.from(container.querySelectorAll('button')).find((button) =>
            button.textContent?.includes('Refresh list'),
        ) ?? null
    );
}

function editableInput(container: HTMLElement): HTMLInputElement {
    return container.querySelector<HTMLInputElement>('input.form-control')!;
}

function deleteButton(container: HTMLElement): HTMLButtonElement {
    return Array.from(container.querySelectorAll('button')).find((button) =>
        button.getAttribute('aria-label')?.includes('«Saved title»'),
    )!;
}

function settle() {
    return new Promise((resolve) => setTimeout(resolve, 0));
}

function invoke(callback: () => boolean | void): boolean | void {
    let result: boolean | void = undefined;
    flushSync(() => {
        result = callback();
    });
    return result;
}

it('a failed load keeps the rows and shows the alert for an HTTP error and a lost connection', () => {
    const container = renderList();
    const submit = () => {
        const form = container.querySelector('form')!;
        flushSync(() => form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));
    };

    submit();
    expect(inertia.router.get).toHaveBeenCalledTimes(1);
    const first = inertia.router.get.mock.calls[0]![2] as VisitOptions;
    expect(invoke(() => first.onHttpException?.({ status: 404 }))).toBe(false);
    expect(alertText(container)).toContain('Something went wrong');
    expect(refreshButton(container)).toBeNull();
    expect(editableInput(container).value).toBe('Saved title');

    submit();
    const second = inertia.router.get.mock.calls[1]![2] as VisitOptions;
    expect(invoke(() => second.onNetworkError?.(new Error('offline')))).toBe(false);
    expect(alertText(container)).toContain('Something went wrong');
    expect(editableInput(container).value).toBe('Saved title');
});

it('a refused inline edit shows our key translated and a framework message as sent, colon included', () => {
    const container = renderList(makeProps(), createAdminI18n('it'));
    const input = editableInput(container);
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, 'Changed');
    flushSync(() => input.dispatchEvent(new Event('input', { bubbles: true })));
    flushSync(() => input.dispatchEvent(new Event('focusout', { bubbles: true })));
    const { onError } = inertia.router.patch.mock.calls[0]![2] as { onError: (errors: object) => void };

    flushSync(() => onError({ title: 'list.titleRequired' }));
    expect(notify).toHaveBeenLastCalledWith('Il campo titolo è richiesto.', 'error');

    flushSync(() => onError({ title: 'Titolo deve iniziare con uno dei seguenti: a, b.' }));
    expect(notify).toHaveBeenLastCalledWith('Titolo deve iniziare con uno dei seguenti: a, b.', 'error');
});

it('asks the delete question in both languages and a failed delete offers a refresh that reloads the list', async () => {
    ask.mockResolvedValue(true);
    const container = renderList();
    flushSync(() => deleteButton(container).click());
    await settle();
    expect(ask).toHaveBeenCalledWith(
        expect.objectContaining({ title: 'Delete item', text: 'Delete «Saved title»?', destructive: true }),
    );
    expect(inertia.router.delete).toHaveBeenCalledTimes(1);
    const [url, options] = inertia.router.delete.mock.calls[0] as [string, VisitOptions];
    expect(url).toBe('/admin-era/list/articles/7');
    expect(invoke(() => options.onHttpException?.({ status: 404 }))).toBe(false);
    expect(alertText(container)).toContain('Something went wrong');
    expect(refreshButton(container)).not.toBeNull();
    expect(editableInput(container).value).toBe('Saved title');

    flushSync(() => refreshButton(container)!.click());
    expect(inertia.router.get).toHaveBeenCalledTimes(1);
    expect(inertia.router.get.mock.calls[0]![0]).toBe('/admin-era/list/articles?page=2');
    const listOptions = inertia.router.get.mock.calls[0]![2] as VisitOptions;
    flushSync(() => listOptions.onStart?.());
    expect(container.querySelector('[role="alert"]')).toBeNull();
    expect(editableInput(container).value).toBe('Saved title');

    unmount();
    ask.mockReset();
    const italian = renderList(makeProps(), createAdminI18n('it'));
    flushSync(() => deleteButton(italian).click());
    await settle();
    expect(ask).toHaveBeenCalledWith(expect.objectContaining({ text: 'Eliminare «Saved title»?' }));
});

it('a failed inline edit shows the alert and puts the saved value back', () => {
    const container = renderList();
    const field = editableInput(container);
    field.focus();
    field.value = 'Changed title';
    field.blur();
    expect(inertia.router.patch).toHaveBeenCalledTimes(1);
    const [url, data, options] = inertia.router.patch.mock.calls[0] as [
        string,
        { field: string; value: string },
        VisitOptions,
    ];
    expect(url).toBe('/admin-era/list/articles/7');
    expect(data).toEqual({ field: 'title', value: 'Changed title' });
    expect(invoke(() => options.onHttpException?.({ status: 404 }))).toBe(false);
    expect(alertText(container)).toContain('Something went wrong');
    expect(refreshButton(container)).not.toBeNull();
    expect(editableInput(container).value).toBe('Saved title');
    expect(notify).not.toHaveBeenCalled();
});

it('the impersonate action posts to its address', () => {
    const props = makeProps();
    props.rows[0]!.actions = [
        {
            key: 'impersonate',
            label: 'list.impersonate',
            icon: 'fa-users',
            mode: 'link',
            url: '/admin-era/impersonate/adminusers/7',
            method: 'POST',
        },
    ];
    const container = renderList(props);

    const button = container.querySelector<HTMLButtonElement>('td.list-actions button')!;
    flushSync(() => button.click());

    expect(button.getAttribute('aria-label')).toContain('Impersonate');
    expect(inertia.router.post).toHaveBeenCalledWith('/admin-era/impersonate/adminusers/7');
});

it('the export menu downloads each format with the filters and the sort, without the paging', () => {
    inertia.url =
        '/admin-era/list/articles?title=A%26B&order_by[]=title&order_type[]=desc&order_by[]=sort&order_type[]=asc&per_page=50&page=2';
    const props = makeProps();
    props.actions = [
        {
            key: 'export',
            label: 'list.export',
            icon: 'fa-file-excel',
            mode: 'menu',
            url: null,
            method: 'GET',
            options: [
                { key: 'csv', label: 'list.exportCsv', url: '/admin-era/exportlist/articles/csv' },
                { key: 'xlsx', label: 'list.exportXlsx', url: '/admin-era/exportlist/articles/xlsx' },
            ],
        },
    ];
    const container = renderList(props, createAdminI18n('it'));
    const trigger = container.querySelector<HTMLButtonElement>('button[aria-label="Esporta"]')!;
    const entries = () => Array.from(container.querySelectorAll<HTMLAnchorElement>('[role="menuitem"]'));
    expect(entries()).toEqual([]);

    flushSync(() => trigger.click());

    expect(trigger.getAttribute('aria-expanded')).toBe('true');
    expect(entries().map((entry) => entry.textContent)).toEqual(['CSV', 'Excel (.xlsx)']);
    entries().forEach((entry, index) => {
        const url = new URL(entry.getAttribute('href')!, 'http://admin.invalid');
        expect(url.pathname).toBe(`/admin-era/exportlist/articles/${['csv', 'xlsx'][index]}`);
        expect([...url.searchParams]).toEqual([
            ['title', 'A&B'],
            ['order_by[]', 'title'],
            ['order_type[]', 'desc'],
            ['order_by[]', 'sort'],
            ['order_type[]', 'asc'],
        ]);
    });

    const entry = entries()[0]!;
    entry.addEventListener('click', (event) => event.preventDefault());
    flushSync(() => entry.click());
    expect(entries()).toEqual([]);
});

const COPY_URL = '/admin-era/create/settings?copy_from=7';

/** A list whose row can be copied in a modal, and the requests its modal makes. */
function renderCopyList(answers: Response[]) {
    const request = vi.fn<typeof fetch>(async () => answers.shift()!);
    vi.stubGlobal('fetch', request);
    const props = makeProps();
    props.rows[0]!.actions = [
        { key: 'copy', label: 'list.copy', icon: 'fa-copy', mode: 'modal', url: COPY_URL, method: 'GET' },
    ];
    const container = renderList(props);
    const link = container.querySelector<HTMLAnchorElement>('td.list-actions a')!;
    return { container, link, request };
}

const copyForm = () =>
    Response.json({
        fields: [
            {
                key: 'key',
                kind: 'input',
                label: 'field.key',
                required: true,
                perLocale: false,
                width: null,
                modalWidth: null,
                tab: 'content',
            },
        ],
        values: { key: '' },
        locales: ['en'],
    });
const openDialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
const dialogButton = (text: string) =>
    [...openDialog()!.querySelectorAll('button')].find((button) => button.textContent === text)!;

it('an ordinary click opens the modal and any other click keeps the link, which carries the list', async () => {
    const { link, request } = renderCopyList([copyForm(), copyForm()]);
    expect(link.getAttribute('href')).toBe(`${COPY_URL}&page=2`);

    flushSync(() => link.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ctrlKey: true })));
    await settle();
    expect(request).not.toHaveBeenCalled();

    flushSync(() => link.click());
    await settle();
    expect(request.mock.calls[0]![0]).toBe(COPY_URL);
    expect(openDialog()?.textContent).toContain('Saved title');

    flushSync(() => dialogButton('Cancel').click());
    expect(openDialog()).toBeNull();
    expect(inertia.router.reload).not.toHaveBeenCalled();

    flushSync(() => link.click());
    await settle();
    expect(request).toHaveBeenCalledTimes(2);
});

it('a save closes the modal and refreshes the list, and a failed refresh retries only the refresh', async () => {
    const { container, link, request } = renderCopyList([
        copyForm(),
        Response.json({ kind: 'success', label: 'message.itemCreated', params: { record: 'mail_to' } }),
    ]);
    flushSync(() => link.click());
    await settle();
    flushSync(() => dialogButton('Save').click());
    await settle();

    const [url, options] = request.mock.calls[1]!;
    expect([url, options?.method]).toEqual(['/admin-era/create/settings', 'POST']);
    expect(openDialog()).toBeNull();
    expect(notify).toHaveBeenCalledExactlyOnceWith('The item "mail_to" has been created!', 'success');
    expect(inertia.router.reload).toHaveBeenCalledOnce();

    const refresh = inertia.router.reload.mock.calls[0]![0] as VisitOptions;
    expect(invoke(() => refresh.onNetworkError?.(new Error('offline')))).toBe(false);
    expect(alertText(container)).toContain('The data has been saved, but the list could not be refreshed.');

    flushSync(() => refreshButton(container)!.click());
    expect(inertia.router.reload).toHaveBeenCalledTimes(2);
    expect(request).toHaveBeenCalledTimes(2);
});

it('a form that cannot be read opens nothing and says so', async () => {
    const { link } = renderCopyList([new Response(null, { status: 404 })]);
    flushSync(() => link.click());
    await settle();
    expect(openDialog()).toBeNull();
    expect(notify).toHaveBeenCalledWith('Something went wrong', 'error');
});
