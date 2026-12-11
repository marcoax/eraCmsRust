import { createElement, type ComponentProps, type ReactElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { expect, test, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import Dashboard from '../../pages/Admin/Dashboard';
import AdminSidebar from './AdminSidebar';
import type { AdminNavigationSection } from './adminNavigation';
import { AdminSidebarContext } from './useAdminSidebar';

const page = {
    component: 'Admin/List',
    props: {
        adminDashboardUrl: '/admin-era',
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
    topBar: true,
    home: true,
    listUrl: '/admin-era/list/articles',
    createUrl: '/admin-era/create/articles',
    dashboardCreateUrl: '/admin-era/create/articles',
};

test('AdminSidebar hides the section when top-bar.show is disabled', () => {
    page.props.sections = [section];
    const shown = render(createElement(AdminSidebar));
    expect(shown).toContain(`href="${section.listUrl}"`);
    expect(shown).toContain('aria-current="page"');
    expect(shown).toContain(`href="${section.createUrl}"`);

    page.props.sections = [{ ...section, topBar: false }];
    const hidden = render(createElement(AdminSidebar));
    expect(hidden).not.toContain(section.listUrl);
    expect(hidden).not.toContain(section.createUrl);
    expect(render(createElement(Dashboard))).toContain(section.listUrl);
});

test('Dashboard hides the card when menu.home is disabled, without hiding its sidebar link', () => {
    page.props.sections = [section];
    const shown = render(createElement(Dashboard));
    expect(shown).toContain(`href="${section.listUrl}"`);
    expect(shown).toContain('>0</p>');
    expect(shown).toContain(`href="${section.dashboardCreateUrl}"`);

    page.props.sections = [{ ...section, home: false }];
    expect(render(createElement(Dashboard))).not.toContain(section.listUrl);
    expect(render(createElement(AdminSidebar))).toContain(section.listUrl);
});

test('AdminSidebar and Dashboard use independent create URLs', () => {
    page.props.sections = [{ ...section, dashboardCreateUrl: null }];
    expect(render(createElement(AdminSidebar))).toContain(`href="${section.createUrl}"`);
    expect(render(createElement(Dashboard))).not.toContain(section.dashboardCreateUrl);

    page.props.sections = [{ ...section, createUrl: null }];
    expect(render(createElement(AdminSidebar))).not.toContain(section.createUrl);
    expect(render(createElement(Dashboard))).toContain(`href="${section.dashboardCreateUrl}"`);
});
