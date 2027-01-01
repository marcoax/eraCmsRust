// @vitest-environment jsdom
import { act, type ComponentProps } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import AdminUserMenu from './AdminUserMenu';
import { AdminSidebarContext } from './useAdminSidebar';

const PROFILE = 'http://localhost/admin-era/edit/adminusers/7';
const inertia = vi.hoisted(() => ({ reload: vi.fn(), url: '' }));

vi.mock('@inertiajs/react', () => ({
    router: { reload: inertia.reload },
    usePage: () => ({ url: inertia.url, props: {} }),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    Form: (props: ComponentProps<'form'>) => <form {...props} />,
}));

const request = vi.fn<typeof fetch>();
const profileForm = () =>
    Response.json({
        fields: [
            {
                key: 'first_name',
                kind: 'input',
                label: 'column.firstName',
                required: true,
                perLocale: false,
                width: null,
                modalWidth: null,
                tab: 'content',
            },
        ],
        values: { first_name: 'Ada' },
        locales: ['en'],
    });
const saved = () => Response.json({ kind: 'success', label: 'message.dataUpdated', params: {} });

let root: Root;
const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
const trigger = () => document.querySelector<HTMLButtonElement>('[aria-label="Ada Byron"]')!;
const profileLink = () => document.querySelector<HTMLAnchorElement>('a[role="menuitem"]')!;
const click = (element: HTMLElement, init: MouseEventInit = {}) =>
    act(async () => {
        element.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ...init }));
    });
const save = () => click([...dialog()!.querySelectorAll('button')].find((button) => button.textContent === 'Save')!);

beforeEach(() => {
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.stubGlobal('fetch', request);
    inertia.url = '/admin-era/edit/articles/3?page=2';
    root = createRoot(document.body.appendChild(document.createElement('div')));
});

afterEach(() => {
    act(() => root.unmount());
    document.body.replaceChildren();
    vi.resetAllMocks();
    vi.unstubAllGlobals();
});

async function openMenu(profileOpensModal = true) {
    act(() =>
        root.render(
            <I18nextProvider i18n={createAdminI18n()}>
                <AdminSidebarContext value={{ isDesktop: true } as ComponentProps<typeof AdminSidebarContext>['value']}>
                    <AdminUserMenu
                        adminUser={{ fullName: 'Ada Byron', initials: 'AB' }}
                        profileUrl={PROFILE}
                        profileOpensModal={profileOpensModal}
                        logoutUrl="/admin-era/logout"
                        tools={[]}
                    />
                </AdminSidebarContext>
            </I18nextProvider>,
        ),
    );
    await click(trigger());
}

it('an ordinary click opens the Profile in the modal, and closing it gives the focus back to the menu button', async () => {
    request.mockResolvedValueOnce(profileForm());
    await openMenu();
    await click(profileLink());

    expect(request.mock.calls[0]![0]).toBe(PROFILE);
    expect(dialog()!.textContent).toContain('EDIT - Profile: Ada Byron');

    act(() => {
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    expect(dialog()).toBeNull();
    expect(document.activeElement).toBe(trigger());
    expect(inertia.reload).not.toHaveBeenCalled();
});

it('a click for a new tab, or a section that opens its forms as pages, follows the link', async () => {
    // jsdom cannot navigate: what matters is that the menu did not stop the click.
    const stopped = vi.fn<(isStopped: boolean) => void>();
    const listener = (event: Event) => {
        stopped(event.defaultPrevented);
        event.preventDefault();
    };
    window.addEventListener('click', listener);

    await openMenu();
    expect(profileLink().getAttribute('href')).toBe(PROFILE);
    await click(profileLink(), { ctrlKey: true });
    expect(stopped).toHaveBeenLastCalledWith(false);
    await openMenu(false);
    await click(profileLink());
    expect(stopped).toHaveBeenLastCalledWith(false);

    expect(request).not.toHaveBeenCalled();
    window.removeEventListener('click', listener);
});

it('a save refreshes what shows the record, and the values of a page only when it edits the same record', async () => {
    for (const [url, refreshesValues] of [
        ['/admin-era/edit/articles/3?page=2', false],
        ['/admin-era/edit/adminusers/7?page=2', true],
    ] as const) {
        inertia.url = url;
        request.mockResolvedValueOnce(profileForm()).mockResolvedValueOnce(saved());
        await openMenu();
        await click(profileLink());
        await save();

        expect(dialog()).toBeNull();
        expect(request.mock.lastCall![1]?.method).toBe('PUT');
        const { only } = inertia.reload.mock.lastCall![0] as { only: string[] };
        expect(only).toContain('adminUser');
        expect(only.includes('values')).toBe(refreshesValues);
    }
});
