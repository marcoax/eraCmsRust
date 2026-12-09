// Port of eraCmsPhp resources/views/admin/master.blade.php: an Admin User gets the sidebar and the navbar around the page,
// a guest (the login page) only the page.
import { usePage } from '@inertiajs/react';
import { useMemo, type ReactNode } from 'react';
import { I18nextProvider } from 'react-i18next';
import AdminNavbar from '../components/admin/AdminNavbar';
import AdminNotifier from '../components/admin/AdminNotifier';
import AdminSidebar from '../components/admin/AdminSidebar';
import { AdminSidebarContext, useAdminSidebarState } from '../components/admin/useAdminSidebar';
import { createAdminI18n } from '../i18n/admin';

export type AdminUser = { fullName: string; initials: string };

export default function AdminLayout({ children }: { children: ReactNode }) {
    const i18n = useMemo(() => createAdminI18n(), []);
    const { adminUser } = usePage<{ adminUser?: AdminUser }>().props;

    return <I18nextProvider i18n={i18n}>{adminUser ? <AdminShell>{children}</AdminShell> : children}</I18nextProvider>;
}

function AdminShell({ children }: { children: ReactNode }) {
    const sidebar = useAdminSidebarState();

    return (
        <AdminSidebarContext value={sidebar}>
            <AdminNotifier>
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
