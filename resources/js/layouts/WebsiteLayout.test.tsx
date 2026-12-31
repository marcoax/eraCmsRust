// @vitest-environment jsdom
import type { ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { expect, it, vi } from 'vite-plus/test';
import WebsiteLayout, { FullScreenWebsiteLayout } from './WebsiteLayout';

const inertia = vi.hoisted(() => ({ props: {} as Record<string, unknown> }));

vi.mock('@inertiajs/react', () => ({
    Link: ({ children, ...props }: { children: ReactNode }) => <a {...props}>{children}</a>,
    usePage: () => ({ url: '/it/', props: inertia.props }),
}));

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);

const site = {
    name: 'My site',
    homeUrl: '/it/',
    websiteLocale: 'it',
    mainMenu: [],
    websiteLocales: [
        { locale: 'en', name: 'English', href: '/en/' },
        { locale: 'it', name: 'italiano', href: '/it/' },
    ],
};
const PAGE = 'Page';
const emptyFooter = { year: 2026, version: '1.2.3', company: {}, socials: [], supportLinks: [], hasContactBar: false };

function render(layout: ReactNode, footer: object = emptyFooter) {
    inertia.props = { ...site, footer };
    flushSync(() => root.render(layout));
}

const links = (scope: string) =>
    [...container.querySelectorAll<HTMLAnchorElement>(`${scope} a`)].map((link) => link.getAttribute('href'));

it('puts the logo and the language selector above the page', () => {
    render(<WebsiteLayout>{PAGE}</WebsiteLayout>);

    expect(links('header').slice(0, 2)).toEqual(['/it/', '/en/']);
    expect(container.querySelector('header [aria-current]')?.textContent).toBe('it');
    expect(container.textContent).toContain('Page');
});

it('draws no element for the footer parts without content', () => {
    render(<WebsiteLayout>{PAGE}</WebsiteLayout>);

    const footer = container.querySelector('footer')!;
    expect(footer.textContent).toBe('My site© 2026 My site - Ver. 1.2.3');
    expect(footer.querySelectorAll('ul, a, i')).toHaveLength(0);
});

it('draws the company, the socials and the legal links', () => {
    render(<WebsiteLayout>{PAGE}</WebsiteLayout>, {
        ...emptyFooter,
        company: { legalName: 'My site Srl', locality: 'Milano', vat: '123', email: 'info@example.test' },
        socials: [
            { title: 'GitHub', icon: 'github', href: 'https://example.test/github', opensInNewTab: true },
            { title: 'Email', icon: 'square,envelope', href: 'mailto:hi@example.test', opensInNewTab: false },
        ],
        privacyUrl: '/it/privacy',
        creditsUrl: 'https://example.test/credits',
    });

    const footer = container.querySelector('footer')!;
    expect(footer.textContent).toContain('© 2026 My site Srl - Ver. 1.2.3Milano - P.IVA 123info@example.test');
    expect(footer.textContent).toContain('Privacy Policy | Credits');
    expect(footer.querySelectorAll('.fa-circle + .fa-github, .fa-square + .fa-envelope')).toHaveLength(2);
    expect(footer.querySelector('[title="GitHub"]')?.getAttribute('target')).toBe('_blank');
    expect(footer.querySelector('[title="Email"]')?.hasAttribute('target')).toBe(false);
});

it('draws the contact bar only for the contacts there are', () => {
    render(<WebsiteLayout>{PAGE}</WebsiteLayout>, {
        ...emptyFooter,
        company: { phone: '+39 02 123' },
        hasContactBar: true,
    });
    expect(links('footer')).toEqual(['tel:+3902123']);

    render(<WebsiteLayout>{PAGE}</WebsiteLayout>, { ...emptyFooter, hasContactBar: true });
    expect(links('footer')).toEqual([]);
});

it('keeps only the language selector around a full screen page', () => {
    render(<FullScreenWebsiteLayout>{PAGE}</FullScreenWebsiteLayout>);

    expect(container.querySelector('header, footer')).toBeNull();
    expect(links('nav')).toEqual(['/en/']);
});

it('links every language including the current one on a missing page', () => {
    inertia.props = { ...site, error: { status: 404 } };
    flushSync(() => root.render(<FullScreenWebsiteLayout>{PAGE}</FullScreenWebsiteLayout>));

    expect(links('nav')).toEqual(['/en/', '/it/']);
    expect(container.querySelector('nav [aria-current]')?.textContent).toBe('it');
    expect(container.querySelector('nav [hreflang]')).toBeNull();
});
