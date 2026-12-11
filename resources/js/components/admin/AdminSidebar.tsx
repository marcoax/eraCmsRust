// Port of eraCmsPhp resources/views/admin/common/sidebar.blade.php, resources/js/components/admin/AdminSidebar.vue,
// SideBarLink.vue, SideBarToggle.vue and ui/sheet/SheetContent.vue.
// Section groups port SideBarItems.vue: a group opens on the page of one of its sections.
import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminNavigationProps, AdminNavigationSection } from './adminNavigation';
import AdminLogo from './AdminLogo';
import { useAdminTooltip } from './AdminTooltip';
import { sidebarItemClass, useAdminSidebar } from './useAdminSidebar';

const FOCUSABLE = 'a[href], button:not([disabled]), input, select, textarea, [tabindex]:not([tabindex="-1"])';

/** Desktop column or mobile drawer: `SideBarToggle` in the topbar drives it. */
export default function AdminSidebar() {
    const { isDesktop, isCollapsed } = useAdminSidebar();

    if (isDesktop) {
        return (
            <aside
                id="admin-sidebar"
                data-collapsed={isCollapsed || undefined}
                className={`group/sidebar sticky top-0 flex h-dvh flex-col overflow-x-hidden overflow-y-auto border-r bg-card px-[14px] py-[20px] transition-[width] duration-200 ${isCollapsed ? 'w-[68px]' : 'w-[240px]'}`}
            >
                <SidebarContent />
            </aside>
        );
    }

    return <SidebarDrawer />;
}

function SidebarContent() {
    const { t } = useTranslation('admin');
    const { component, props } = usePage<
        AdminNavigationProps & { adminDashboardUrl: string; section?: string | { key: string } }
    >();
    const currentSection = typeof props.section === 'string' ? props.section : props.section?.key;
    const menuItems = new Map<string, AdminNavigationSection[]>();
    for (const section of props.sections.filter((section) => section.topBar)) {
        const key = section.groupInSidebar ? section.group : section.key;
        const items = menuItems.get(key);
        if (items) {
            items.push(section);
        } else {
            menuItems.set(key, [section]);
        }
    }

    return (
        <>
            <Link
                href={props.adminDashboardUrl}
                className="mb-[20px] flex h-[32px] shrink-0 items-center px-[10px] group-data-[collapsed]/sidebar:invisible"
            >
                <AdminLogo className="h-[28px]" />
            </Link>
            <nav>
                <ul className="flex flex-col gap-[2px]">
                    <SideBarLink href="/" icon="fas fa-globe" label={t('label.goToSite')} target="_new" />
                    <SideBarLink
                        href={props.adminDashboardUrl}
                        icon="fas fa-th"
                        label={t('label.dashboard')}
                        active={component === 'Admin/Dashboard'}
                    />
                    {[...menuItems.values()].map(([first, ...rest]) => {
                        const items = [first, ...rest];
                        const links = items.map((section) => (
                            <SideBarLink
                                key={section.key}
                                href={section.listUrl}
                                icon={section.icon}
                                label={t(section.title)}
                                active={currentSection === section.key}
                                createUrl={section.createUrl}
                            />
                        ));
                        if (!first.groupInSidebar) {
                            return links;
                        }
                        const isCurrentGroup = items.some((section) => currentSection === section.key);
                        return (
                            <SideBarGroup
                                key={`${first.group}:${isCurrentGroup}`}
                                label={t(first.group)}
                                icon={first.icon}
                                startsOpen={isCurrentGroup}
                            >
                                {links}
                            </SideBarGroup>
                        );
                    })}
                </ul>
            </nav>
            <div className="mt-auto shrink-0 px-[10px] pt-[20px] text-[12px] whitespace-nowrap text-muted-foreground group-data-[collapsed]/sidebar:hidden">
                {t('sidebar.footer')}
            </div>
        </>
    );
}

/** The 280px sheet over a dimmed backdrop; it slides out before it leaves the page. */
function SidebarDrawer() {
    const { t } = useTranslation('admin');
    const { isDrawerOpen, setDrawerOpen } = useAdminSidebar();
    const [isMounted, setMounted] = useState(isDrawerOpen);
    const content = useRef<HTMLDivElement>(null);

    if (isDrawerOpen && !isMounted) {
        setMounted(true);
    }

    useEffect(() => {
        if (!isDrawerOpen) {
            return;
        }
        const opener = document.activeElement as HTMLElement | null;
        const overflow = document.body.style.overflow;
        document.body.style.overflow = 'hidden';
        content.current?.querySelector<HTMLElement>(FOCUSABLE)?.focus();

        return () => {
            document.body.style.overflow = overflow;
            opener?.focus();
        };
    }, [isDrawerOpen]);

    if (!isMounted) {
        return null;
    }

    const state = isDrawerOpen ? 'open' : 'closed';

    /** Following a link leaves the page, so the drawer closes with it. */
    function closeOnNavigation(event: MouseEvent) {
        if ((event.target as Element).closest('a[href]')) {
            setDrawerOpen(false);
        }
    }

    function keepFocusInside(event: KeyboardEvent) {
        if (event.key === 'Escape') {
            setDrawerOpen(false);
            return;
        }
        if (event.key !== 'Tab' || !content.current) {
            return;
        }
        const focusable = [...content.current.querySelectorAll<HTMLElement>(FOCUSABLE)];
        const edge = event.shiftKey ? focusable[0] : focusable.at(-1);
        if (document.activeElement === edge) {
            event.preventDefault();
            (event.shiftKey ? focusable.at(-1) : focusable[0])?.focus();
        }
    }

    return (
        <>
            <div
                data-state={state}
                className="fixed inset-0 z-[1040] bg-overlay data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:animate-in data-[state=open]:fade-in-0"
                onClick={() => setDrawerOpen(false)}
            />
            <div
                ref={content}
                id="admin-sidebar"
                role="dialog"
                aria-modal="true"
                aria-label={t('label.menu')}
                data-state={state}
                className="group/sidebar fixed inset-y-0 left-0 z-[1041] flex h-dvh w-[280px] max-w-[calc(100vw-2rem)] flex-col overflow-y-auto bg-card px-[14px] py-[20px] text-card-foreground shadow-modal outline-none data-[state=closed]:animate-out data-[state=closed]:slide-out-to-left data-[state=open]:animate-in data-[state=open]:slide-in-from-left"
                onClick={closeOnNavigation}
                onKeyDown={keepFocusInside}
                onAnimationEnd={() => !isDrawerOpen && setMounted(false)}
            >
                <SidebarContent />
            </div>
        </>
    );
}

/** A group of sections behind a toggle, as a Dashboard Group in the PHP sidebar. */
function SideBarGroup(props: { label: string; icon: string; startsOpen: boolean; children: ReactNode }) {
    const { isIconOnly } = useAdminSidebar();
    const { triggerProps, tooltip } = useAdminTooltip(props.label, !isIconOnly);
    const [isOpen, setOpen] = useState(props.startsOpen);

    return (
        <li>
            <button
                type="button"
                className={sidebarItemClass(false, isIconOnly)}
                aria-expanded={isOpen}
                onClick={() => setOpen(!isOpen)}
                {...triggerProps}
            >
                <i className={`${props.icon} w-[16px] shrink-0 text-center text-muted-foreground`} aria-hidden="true" />
                <span className={isIconOnly ? 'sr-only' : undefined}>{props.label}</span>
                {!isIconOnly && (
                    <i
                        className={`fas fa-chevron-down ml-auto text-[10px] text-muted-foreground transition-transform ${isOpen ? 'rotate-180' : ''}`}
                        aria-hidden="true"
                    />
                )}
            </button>
            {tooltip}
            {isOpen && <ul className={`flex flex-col gap-[2px] ${isIconOnly ? '' : 'ps-[16px]'}`}>{props.children}</ul>}
        </li>
    );
}

/** One sidebar menu entry: icon plus label, the label becomes a tooltip when the desktop sidebar is collapsed. */
function SideBarLink(props: {
    href: string;
    icon: string;
    label: string;
    active?: boolean;
    target?: string;
    createUrl?: string | null;
}) {
    const { t } = useTranslation('admin');
    const { isIconOnly } = useAdminSidebar();
    const { triggerProps, tooltip } = useAdminTooltip(props.label, !isIconOnly);
    const className = sidebarItemClass(!!props.active, isIconOnly);
    const content = (
        <>
            <i
                className={`${props.icon} w-[16px] shrink-0 text-center ${props.active ? 'text-primary' : 'text-muted-foreground'}`}
                aria-hidden="true"
            />
            <span className={isIconOnly ? 'sr-only' : 'truncate'}>{props.label}</span>
        </>
    );

    return (
        <li
            className={
                props.createUrl
                    ? `grid ${isIconOnly ? 'justify-items-center' : 'grid-cols-[minmax(0,1fr)_auto] items-center'}`
                    : undefined
            }
        >
            {props.target ? (
                <a href={props.href} target={props.target} className={className} {...triggerProps}>
                    {content}
                </a>
            ) : (
                <Link
                    href={props.href}
                    className={className}
                    aria-current={props.active ? 'page' : undefined}
                    {...triggerProps}
                >
                    {content}
                </Link>
            )}
            {tooltip}
            {props.createUrl && (
                <Link
                    href={props.createUrl}
                    aria-label={`${t('form.addNewItem')}: ${props.label}`}
                    title={`${t('form.addNewItem')}: ${props.label}`}
                    className="flex size-[44px] shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-primary focus-visible:outline-2 focus-visible:outline-ring lg:size-[36px]"
                >
                    <i className="fas fa-plus" aria-hidden="true" />
                </Link>
            )}
        </li>
    );
}

/** Topbar sidebar button: collapses the sidebar on desktop, opens the drawer as a hamburger on mobile. */
export function SideBarToggle() {
    const { t } = useTranslation('admin');
    const { isDesktop, isCollapsed, toggleCollapsed, isDrawerOpen, setDrawerOpen } = useAdminSidebar();

    if (isDesktop) {
        return (
            <button
                type="button"
                className="flex size-[38px] shrink-0 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-muted"
                aria-controls="admin-sidebar"
                aria-expanded={!isCollapsed}
                aria-label={isCollapsed ? t('label.expandSidebar') : t('label.collapseSidebar')}
                onClick={toggleCollapsed}
            >
                <i className={`fas ${isCollapsed ? 'fa-angles-right' : 'fa-angles-left'}`} />
            </button>
        );
    }

    return (
        <button
            type="button"
            className="flex size-[44px] shrink-0 cursor-pointer items-center justify-center rounded-md text-lg hover:bg-muted"
            aria-controls="admin-sidebar"
            aria-expanded={isDrawerOpen}
            aria-label={t('label.menu')}
            onClick={() => setDrawerOpen(true)}
        >
            <i className="fas fa-bars" />
        </button>
    );
}
