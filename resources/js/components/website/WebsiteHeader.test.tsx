// @vitest-environment jsdom
import type { ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { beforeAll, beforeEach, expect, it, vi } from 'vite-plus/test';
import WebsiteLayout from '../../layouts/WebsiteLayout';

const inertia = vi.hoisted(() => ({ url: '', props: {} as Record<string, unknown> }));

vi.mock('@inertiajs/react', () => ({
    Link: ({ children, ...props }: { children: ReactNode }) => (
        <a data-inertia {...props}>
            {children}
        </a>
    ),
    usePage: () => inertia,
}));

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);

// jsdom has <dialog> without its modal methods. Escape and the focus are the browser's own.
beforeAll(() => {
    HTMLDialogElement.prototype.showModal = function () {
        this.open = true;
    };
    HTMLDialogElement.prototype.close = function () {
        this.open = false;
    };
    container.addEventListener('click', (event) => event.preventDefault());
});

const entry = (
    id: number,
    parentId: number | null,
    label: string,
    href: string | null = `/en/${label.toLowerCase()}`,
) => ({
    id,
    parentId,
    label,
    title: `${label} title`,
    href,
});
const mainMenu = [
    entry(1, null, 'Home', '/en/'),
    entry(2, null, 'About'),
    entry(3, 2, 'Team'),
    entry(4, 3, 'Grandchild'),
    entry(5, 99, 'Orphan'),
    entry(6, null, 'Work'),
    entry(7, 6, 'Projects'),
    entry(8, null, 'New<br>docs', 'https://example.test/docs'),
];

function visit(
    url: string,
    currentArticle?: { id: number; parentId?: number },
    supportLinks: object[] = [],
    menuType = 'fullscreen',
    menu = mainMenu,
) {
    inertia.url = url;
    inertia.props = {
        name: 'My site',
        homeUrl: '/en/',
        websiteLocale: 'en',
        websiteLocales: [
            { locale: 'en', name: 'English', href: '/en/' },
            { locale: 'it', name: 'italiano', href: '/it/' },
        ],
        mainMenu: menu,
        menuType,
        currentArticle,
        footer: { year: 2026, version: '1', company: {}, socials: [], supportLinks, hasContactBar: false },
    };
    flushSync(() => root.render(<WebsiteLayout>{null}</WebsiteLayout>));
}

const dialog = () => container.querySelector('dialog')!;
const click = (selector: string, scope: Element = container) =>
    flushSync(() => scope.querySelector<HTMLElement>(selector)!.click());
const openMenu = () => click('[aria-haspopup="dialog"]');
const toggle = (label: string) => dialog().querySelector<HTMLElement>(`button[aria-label="${label}"]`)!;
const expanded = () =>
    [...dialog().querySelectorAll('[aria-expanded="true"]')].map((button) => button.getAttribute('aria-label'));

beforeEach(() => visit('/en/'));

it('puts the children under their parent and leaves out deeper levels and orphans', () => {
    const links = [...dialog().querySelectorAll('nav[aria-label="Menu"] a')].map((link) => link.textContent);

    expect(links).toEqual(['Home', 'About', 'Team', 'View All →', 'Work', 'Projects', 'View All →', 'New docs']);
    expect(dialog().querySelector('[href="https://example.test/docs"]')?.hasAttribute('data-inertia')).toBe(false);
    expect(dialog().querySelector('[href="/en/team"]')?.hasAttribute('data-inertia')).toBe(true);
});

it('opens from the bar, and closes with its button, on a link and on another page', () => {
    expect(dialog().open).toBe(false);
    openMenu();
    expect(dialog().open).toBe(true);
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Close');

    click('[aria-label="Close"]', dialog());
    expect(dialog().open).toBe(false);

    openMenu();
    click('[href="/en/"]', dialog());
    expect(dialog().open).toBe(false);

    openMenu();
    visit('/en/work');
    expect(dialog().open).toBe(false);
});

it('opens the children of one entry at a time and stays open', () => {
    openMenu();
    expect(expanded()).toEqual([]);

    flushSync(() => toggle('About').click());
    expect(expanded()).toEqual(['About']);
    expect(document.getElementById(toggle('About').getAttribute('aria-controls')!)!.hidden).toBe(false);

    flushSync(() => toggle('Work').click());
    expect(expanded()).toEqual(['Work']);
    expect(document.getElementById(toggle('About').getAttribute('aria-controls')!)!.hidden).toBe(true);

    flushSync(() => toggle('Work').click());
    expect(expanded()).toEqual([]);
    expect(dialog().open).toBe(true);
});

it('starts with the current section open and marks the current entry', () => {
    visit('/en/team', { id: 3, parentId: 2 });

    expect(expanded()).toEqual(['About']);
    const current = [...dialog().querySelectorAll('[aria-current="page"]')].map((link) => link.textContent);
    expect(current).toEqual(['Team']);
});

it.each(['default', 'slide', 'fullscreen'])('draws a grouping label without a link in the %s menu', (menuType) => {
    const menu = [entry(1, null, 'Untitled #1', null), entry(2, 1, 'Team'), entry(3, null, 'Untitled #3', null)];
    visit('/en/other', undefined, [], menuType, menu);

    const nav = container.querySelector('nav[aria-label="Menu"]')!;
    const links = [...nav.querySelectorAll('a')].map((link) => link.textContent);
    expect(links).toHaveLength(1);
    expect(links[0]).toContain('Team');
    expect(nav.textContent).toContain('Untitled #1');
    expect(nav.textContent).toContain('Untitled #3');
});

it('draws the footer columns that have entries', () => {
    const columns = () => [...container.querySelectorAll('footer nav')].map((nav) => nav.textContent);
    expect(columns()).toEqual(['SiteHomeAboutTeamGrandchildOrphanWorkProjectsNew docs']);

    visit('/en/', undefined, [entry(9, null, 'Help')]);
    expect(columns()[1]).toBe('SupportHelp');
});

const escape = () =>
    flushSync(() => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true })));

it.each(['default', 'slide'])('opens one section at a time in %s and restores focus on Escape', (menuType) => {
    visit('/en/team', { id: 3, parentId: 2 }, [], menuType);
    const menu = container.querySelector<HTMLButtonElement>('header button[aria-label="Menu"]')!;
    flushSync(() => menu.click());
    const [about, work] = container.querySelectorAll<HTMLButtonElement>('header nav button');
    const panel = document.getElementById(about.getAttribute('aria-controls')!)!;
    expect(panel.hidden).toBe(true);
    flushSync(() => about.click());
    expect(panel.hidden).toBe(false);
    expect(panel.querySelector('[aria-current="page"]')?.getAttribute('href')).toBe('/en/team');
    expect(panel.querySelector('a[href="/en/about"]')?.textContent).toBe('View All →');
    flushSync(() => work.click());
    expect(panel.hidden).toBe(true);
    expect(work.getAttribute('aria-expanded')).toBe('true');
    escape();
    expect(document.activeElement).toBe(work);
    expect(work.getAttribute('aria-expanded')).toBe('false');
    expect(menu.getAttribute('aria-expanded')).toBe('true');
});

it('closes the default phone list on Escape and returns to its button', () => {
    visit('/en/', undefined, [], 'default');
    expect(dialog()).toBeNull();
    click('header button');
    escape();
    const button = container.querySelector('header button')!;
    expect(document.activeElement).toBe(button);
    expect(button.getAttribute('aria-expanded')).toBe('false');
});

it('closes the default submenu on a link to the current page', () => {
    visit('/en/team', { id: 3, parentId: 2 }, [], 'default');
    click('header nav button');
    expect(container.querySelector('header nav button')!.getAttribute('aria-expanded')).toBe('true');
    click('header nav [href="/en/team"]');
    expect(container.querySelector('header nav button')!.getAttribute('aria-expanded')).toBe('false');
});

it('keeps the slide entries while the drawer closes, with the submenus collapsed', () => {
    visit('/en/', undefined, [], 'slide');
    openMenu();
    click('nav button', dialog());
    // The browser can close the dialog without a key or a click, as with the Back gesture on Android.
    dialog().close();
    flushSync(() => dialog().dispatchEvent(new Event('close')));
    expect(dialog().querySelector('nav [href="/en/about"]')).not.toBeNull();
    expect(dialog().querySelector('nav button')!.getAttribute('aria-expanded')).toBe('false');
});

it('keeps slide entries inside the drawer and resets the submenu on a same-page link', () => {
    visit('/en/', undefined, [], 'slide');
    openMenu();
    expect(dialog().open).toBe(true);
    click('nav button', dialog());
    click('[href="/en/"]', dialog());
    expect(dialog().open).toBe(false);
    openMenu();
    expect(expanded()).toEqual([]);
});

it('wraps Tab in both directions inside the slide drawer', () => {
    visit('/en/', undefined, [], 'slide');
    openMenu();
    const close = dialog().querySelector<HTMLButtonElement>('button[aria-label="Close"]')!;
    const language = dialog().querySelector<HTMLAnchorElement>('a[lang="it"]')!;
    close.focus();
    close.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }));
    expect(document.activeElement).toBe(language);
    language.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }));
    expect(document.activeElement).toBe(close);
});
