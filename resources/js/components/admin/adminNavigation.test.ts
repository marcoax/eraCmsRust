import { createElement, type ComponentProps, type ReactElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { expect, test, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import Dashboard from '../../pages/Admin/Dashboard';
import AdminSidebar from './AdminSidebar';
import AdminNavbar from './AdminNavbar';
import { toolSections, type AdminNavigationSection } from './adminNavigation';
import { AdminSidebarContext } from './useAdminSidebar';

const page = {
    component: 'Admin/List',
    props: {
        adminDashboardUrl: '/admin-era',
        adminLogoutUrl: '/admin-era/logout',
        adminUser: { fullName: 'Ada Lovelace', initials: 'AL' },
        section: { key: 'articles' },
        sections: [] as AdminNavigationSection[],
        sectionCounts: { articles: 0 },
    },
};

vi.mock('@inertiajs/react', () => ({
    usePage: () => page,
    Link: (props: ComponentProps<'a'>) => createElement('a', props),
}));

function render(component: ReactElement) {
    return renderToStaticMarkup(
        createElement(
            I18nextProvider,
            { i18n: createAdminI18n() },
            createElement(
                AdminSidebarContext,
                {
                    value: {
                        isDesktop: true,
                        isCollapsed: false,
                        isIconOnly: false,
                        isDrawerOpen: false,
                        toggleCollapsed: () => {},
                        setDrawerOpen: () => {},
                    },
                },
                component,
            ),
        ),
    );
}

const section: AdminNavigationSection = {
    key: 'articles',
    title: 'section.articles',
    icon: 'fas fa-newspaper',
    group: 'group.cms',
    groupInSidebar: true,
    submenu: [],
    topBar: true,
    tool: null,
    home: true,
    listUrl: '/admin-era/list/articles',
    createUrl: '/admin-era/create/articles',
};

const socials = {
    key: 'socials',
    title: 'section.socials',
    icon: 'fas fa-share-alt',
    listUrl: '/admin-era/list/socials',
} as const;

const metrics = {
    key: 'metrics',
    title: 'section.metrics',
    icon: 'fas fa-sort-numeric-up',
    listUrl: '/admin-era/list/metrics',
} as const;

test('Cms lists each parent followed by its own links, without adding dashboard cards', () => {
    page.props.sections = [
        { ...section, submenu: [socials, metrics] },
        { ...section, key: 'examples', title: 'section.examples', listUrl: '/admin-era/list/examples' },
    ];
    const sidebar = render(createElement(AdminSidebar));
    expect(sidebar.match(/href="\/admin-era\/list\/\w+"/g)).toEqual([
        'href="/admin-era/list/articles"',
        'href="/admin-era/list/socials"',
        'href="/admin-era/list/metrics"',
        'href="/admin-era/list/examples"',
    ]);
    expect(sidebar).toContain(socials.icon);
    expect(sidebar).toContain(metrics.icon);
    expect(render(createElement(Dashboard))).not.toContain(metrics.listUrl);
});

test('an ungrouped parent stays a link until it has visible children', () => {
    const parent = { ...section, groupInSidebar: false };
    page.props.sections = [parent];
    const standalone = render(createElement(AdminSidebar));
    expect(standalone).toContain(parent.listUrl);
    expect(standalone).not.toContain('aria-expanded');

    page.props.sections = [{ ...parent, submenu: [socials] }];
    const expanded = render(createElement(AdminSidebar));
    expect(expanded).toContain('aria-expanded="true"');
    expect(expanded.match(/>Pages</g)).toHaveLength(2);
    expect(expanded).toContain(parent.listUrl);
    expect(expanded).toContain(socials.listUrl);
});

test('a group configured to start closed waits for a click even on its current section', () => {
    page.props.sections = [{ ...section, startClosed: true, submenu: [socials] }];
    const sidebar = render(createElement(AdminSidebar));
    expect(sidebar).toContain('aria-expanded="false"');
    expect(sidebar).not.toContain(section.listUrl);
});

test('a shared active link opens and highlights every containing menu', () => {
    page.props.sections = [
        { ...section, submenu: [socials] },
        {
            ...section,
            key: 'examples',
            title: 'section.examples',
            listUrl: '/admin-era/list/examples',
            groupInSidebar: false,
            submenu: [socials],
        },
    ];
    page.props.section.key = 'socials';
    try {
        const sidebar = render(createElement(AdminSidebar));
        expect(sidebar.match(/aria-expanded="true"/g)).toHaveLength(2);
        expect(sidebar.match(/href="\/admin-era\/list\/socials"[^>]*aria-current="page"/g)).toHaveLength(2);
    } finally {
        page.props.section.key = 'articles';
    }
});

test('AdminSidebar hides the section when top-bar.show is disabled', () => {
    page.props.sections = [section];
    const shown = render(createElement(AdminSidebar));
    expect(shown).toContain(`href="${section.listUrl}"`);
    expect(shown).toContain('aria-current="page"');

    page.props.sections = [{ ...section, topBar: false }];
    const hidden = render(createElement(AdminSidebar));
    expect(hidden).not.toContain(section.listUrl);
    expect(render(createElement(Dashboard))).toContain(section.listUrl);
});

test('Dashboard hides the card when menu.home is disabled, without hiding its sidebar link', () => {
    page.props.sections = [section];
    const shown = render(createElement(Dashboard));
    expect(shown).toContain(`href="${section.listUrl}"`);
    expect(shown).toContain('>0</p>');
    expect(shown).toContain(`href="${section.createUrl}"`);

    page.props.sections = [{ ...section, home: false }];
    expect(render(createElement(Dashboard))).not.toContain(section.listUrl);
    expect(render(createElement(AdminSidebar))).toContain(section.listUrl);
});

test('Dashboard offers the create link and AdminSidebar does not, as in PHP', () => {
    page.props.sections = [section];
    expect(render(createElement(AdminSidebar))).not.toContain(section.createUrl);
    expect(render(createElement(Dashboard))).toContain(`href="${section.createUrl}"`);

    page.props.sections = [{ ...section, createUrl: null }];
    expect(render(createElement(Dashboard))).not.toContain('/admin-era/create/');
});

const domains: AdminNavigationSection = {
    ...section,
    key: 'domains',
    title: 'section.domains',
    icon: 'fas fa-folder',
    group: 'group.admincms',
    topBar: false,
    home: false,
    tool: 3,
    listUrl: '/admin-era/list/domains',
    createUrl: null,
};

test('toolSections keeps the sections with a tool order, in that order', () => {
    const first = { ...domains, key: 'first', tool: 1 };

    expect(toolSections([section, domains, first]).map((tool) => tool.key)).toEqual(['first', 'domains']);
});

test('AdminNavbar shows the Tool Menu only when a section is in it', () => {
    page.props.sections = [section, domains];
    expect(render(createElement(AdminNavbar))).toContain('fa-screwdriver-wrench');

    page.props.sections = [section];
    expect(render(createElement(AdminNavbar))).not.toContain('fa-screwdriver-wrench');
});
