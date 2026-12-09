// Port of eraCmsPhp resources/js/components/composable/useAdminSidebar.ts.
import { createContext, useContext, useState, useSyncExternalStore } from 'react';

/** `localStorage` key remembering whether the desktop sidebar is collapsed to icons. */
const SIDEBAR_COLLAPSED_KEY = 'admin-sidebar-collapsed';

/** Tailwind `lg`: from here the sidebar is a column, below it a drawer. */
const DESKTOP_QUERY = '(min-width: 1024px)';

export type AdminSidebarState = {
    isDesktop: boolean;
    isCollapsed: boolean;
    toggleCollapsed: () => void;
    isDrawerOpen: boolean;
    setDrawerOpen: (open: boolean) => void;
    /** Labels give way to tooltips only in the collapsed desktop column, never in the drawer. */
    isIconOnly: boolean;
};

export const AdminSidebarContext = createContext<AdminSidebarState | null>(null);

/** State shared by the admin sidebar, its topbar toggle and the Admin User menu. */
export function useAdminSidebar(): AdminSidebarState {
    const state = useContext(AdminSidebarContext);
    if (!state) {
        throw new Error('useAdminSidebar needs the AdminSidebarContext of AdminLayout');
    }
    return state;
}

export function useAdminSidebarState(): AdminSidebarState {
    const isDesktop = useSyncExternalStore(subscribeToDesktop, () => matchMedia(DESKTOP_QUERY).matches);
    // Read before the first paint, so a reload never shows the other state for a moment.
    const [isCollapsed, setCollapsed] = useState(() => localStorage.getItem(SIDEBAR_COLLAPSED_KEY) === 'true');
    const [isDrawerOpen, setDrawerOpen] = useState(false);
    const [wasDesktop, setWasDesktop] = useState(isDesktop);

    // Resizing the window up to desktop closes the drawer, so it never stays open behind the column.
    if (wasDesktop !== isDesktop) {
        setWasDesktop(isDesktop);
        setDrawerOpen(false);
    }

    function toggleCollapsed() {
        localStorage.setItem(SIDEBAR_COLLAPSED_KEY, String(!isCollapsed));
        setCollapsed(!isCollapsed);
    }

    return {
        isDesktop,
        isCollapsed,
        toggleCollapsed,
        isDrawerOpen,
        setDrawerOpen,
        isIconOnly: isDesktop && isCollapsed,
    };
}

function subscribeToDesktop(onChange: () => void) {
    const query = matchMedia(DESKTOP_QUERY);
    query.addEventListener('change', onChange);

    return () => query.removeEventListener('change', onChange);
}

/** Classes of a sidebar entry, link or submenu toggle alike. */
export function sidebarItemClass(isActive: boolean, isIconOnly: boolean): string {
    return [
        'flex h-[44px] w-full shrink-0 cursor-pointer items-center gap-[10px] rounded-md px-[10px] text-left whitespace-nowrap transition-colors lg:h-[36px]',
        isActive ? 'bg-accent font-medium text-primary' : 'hover:bg-muted',
        isIconOnly ? 'justify-center' : '',
    ].join(' ');
}
