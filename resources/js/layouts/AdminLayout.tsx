// Port of eraCmsPhp resources/views/admin/master.blade.php: an Admin User gets the sidebar and the navbar around the page,
// a guest (the login page) only the page.
import { usePage } from '@inertiajs/react';
import { useEffect, useMemo, type ReactNode } from 'react';
import { I18nextProvider } from 'react-i18next';
import AdminNavbar from '../components/admin/AdminNavbar';
import AdminNotifier from '../components/admin/AdminNotifier';
import AdminSidebar from '../components/admin/AdminSidebar';
import ImpersonationBanner from '../components/admin/ImpersonationBanner';
import { AdminSidebarContext, useAdminSidebarState } from '../components/admin/useAdminSidebar';
import { createAdminI18n, type AdminLocale } from '../i18n/admin';

export type AdminUser = { fullName: string; initials: string };

export default function AdminLayout({ children }: { children: ReactNode }) {
    const { adminUser, adminLocale } = usePage<{ adminUser?: AdminUser; adminLocale?: AdminLocale }>().props;
    const i18n = useMemo(() => createAdminI18n(adminLocale), [adminLocale]);

    // The root view sets it on a full load only: login, logout and a changed locale arrive as Inertia visits.
    useEffect(() => {
        document.documentElement.lang = i18n.language;
    }, [i18n]);

    return <I18nextProvider i18n={i18n}>{adminUser ? <AdminShell>{children}</AdminShell> : children}</I18nextProvider>;
}

function AdminShell({ children }: { children: ReactNode }) {
    const sidebar = useAdminSidebarState();

    return (
        <AdminSidebarContext value={sidebar}>
            <AdminNotifier>
                <ImpersonationBanner />
                <div className="lg:grid lg:grid-cols-[auto_minmax(0,1fr)]">
                    <AdminSidebar />
                    <div className="flex min-w-0 flex-col">
                        <AdminNavbar />
                        {children}
                    </div>
                </div>
            </AdminNotifier>
        </AdminSidebarContext>
    );
}
