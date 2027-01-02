// @vitest-environment jsdom
import type { ComponentProps } from 'react';
import { flushSync } from 'react-dom';
import { createRoot, type Root } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import type { AdminNavigationSection } from './adminNavigation';
import AdminSidebar from './AdminSidebar';
import { AdminSidebarContext } from './useAdminSidebar';

const newsletters: AdminNavigationSection = {
    key: 'newsletters',
    title: 'section.newsletters',
    icon: 'fas fa-envelope-open-text',
    group: 'group.communications',
    groupInSidebar: true,
    startClosed: true,
    submenu: [],
    topBar: true,
    tool: null,
    home: true,
    listUrl: '/admin-era/list/newsletters',
    createUrl: null,
};

/** A second member of Communications. */
const settings: AdminNavigationSection = {
    ...newsletters,
    key: 'settings',
    title: 'section.settings',
    listUrl: '/admin-era/list/settings',
};

const page = {
    component: 'Admin/List',
    props: {
        adminDashboardUrl: '/admin-era',
        adminVersions: { cms: '1.2.3', rust: '1.99.0' },
        section: { key: '' },
        sections: [newsletters, settings],
    },
};

vi.mock('@inertiajs/react', () => ({
    usePage: () => page,
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
}));

const sidebar = {
    isDesktop: true,
    isCollapsed: false,
    isIconOnly: false,
    isDrawerOpen: false,
    toggleCollapsed: () => {},
    setDrawerOpen: () => {},
};
const i18n = createAdminI18n();
const container = document.body.appendChild(document.createElement('div'));
let root: Root;

beforeEach(() => {
    root = createRoot(container);
});
afterEach(() => root.unmount());

/** An Inertia visit: the layout stays mounted and only the page props change. */
function visit(section: string) {
    page.props = { ...page.props, section: { key: section } };
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={i18n}>
                <AdminSidebarContext value={{ ...sidebar }}>
                    <AdminSidebar />
                </AdminSidebarContext>
            </I18nextProvider>,
        ),
    );
}

function reload(section: string) {
    root.unmount();
    root = createRoot(container);
    visit(section);
}

const group = () => container.querySelector<HTMLButtonElement>('button[aria-expanded]')!;
const isOpen = () => group().getAttribute('aria-expanded') === 'true';
const activeLink = () => container.querySelector('a[aria-current="page"]')?.getAttribute('href');
const toggle = () => flushSync(() => group().click());

it('starts closed on its own section, opens on a click and closes on the next', () => {
    visit('newsletters');
    expect(isOpen()).toBe(false);
    expect(activeLink()).toBeUndefined();

    toggle();
    expect(isOpen()).toBe(true);
    expect(activeLink()).toBe(newsletters.listUrl);

    toggle();
    expect(isOpen()).toBe(false);
});

it('stays open during visits within the same section', () => {
    visit('newsletters');
    toggle();
    visit('newsletters');
    expect(isOpen()).toBe(true);
});

it('closes again on another section of the group', () => {
    visit('newsletters');
    toggle();
    visit('settings');
    expect(isOpen()).toBe(false);
});

it('closes again on a reload', () => {
    visit('newsletters');
    toggle();
    reload('newsletters');
    expect(isOpen()).toBe(false);
});

it('shows the versions of eraCmsRust and Rust in the footer', () => {
    visit('newsletters');
    expect(container.textContent).toContain('eraCmsRust 1.2.3 · Rust 1.99.0');
});
