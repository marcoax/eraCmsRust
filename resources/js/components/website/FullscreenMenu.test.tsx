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

const entry = (id: number, parentId: number | null, label: string, href = `/en/${label.toLowerCase()}`) => ({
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

function visit(url: string, currentArticle?: { id: number; parentId?: number }, supportLinks: object[] = []) {
    inertia.url = url;
    inertia.props = {
        name: 'My site',
        homeUrl: '/en/',
        websiteLocale: 'en',
        websitePrimaryLocale: 'en',
        websiteLocales: [
            { locale: 'en', href: '/en/' },
            { locale: 'it', href: '/it/' },
        ],
        mainMenu,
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

it('draws the footer columns that have entries', () => {
    const columns = () => [...container.querySelectorAll('footer nav')].map((nav) => nav.textContent);
    expect(columns()).toEqual(['SiteHomeAboutTeamGrandchildOrphanWorkProjectsNew docs']);

    visit('/en/', undefined, [entry(9, null, 'Help')]);
    expect(columns()[1]).toBe('SupportHelp');
});
