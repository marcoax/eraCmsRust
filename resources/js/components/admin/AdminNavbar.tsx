// Port of eraCmsPhp resources/views/admin/common/navbar.blade.php.
// The "Strumenti" menu is left out: the PHP admin hides it with no entries, and none is built yet.
import { Link, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';
import AdminLogo from './AdminLogo';
import { SideBarToggle } from './AdminSidebar';
import AdminUserMenu from './AdminUserMenu';
import { ThemeIcons, toggleTheme } from './theme';

export default function AdminNavbar() {
    const { t } = useTranslation('admin');
    const { props } = usePage<{ adminUser: AdminUser; adminDashboardUrl: string; adminLogoutUrl: string }>();

    return (
        <header className="sticky top-0 z-10 flex h-[56px] shrink-0 items-center gap-[10px] border-b bg-card px-[8px] lg:h-[64px] lg:pr-[28px] lg:pl-[16px]">
            <SideBarToggle />

            <Link href={props.adminDashboardUrl} className="absolute left-1/2 -translate-x-1/2 lg:hidden">
                <AdminLogo className="h-[24px]" />
            </Link>

            <div className="ml-auto flex items-center gap-[4px]">
                <button
                    type="button"
                    className="hidden size-[38px] shrink-0 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-muted lg:flex"
                    aria-label={t('label.toggleTheme')}
                    onClick={toggleTheme}
                >
                    <ThemeIcons />
                </button>

                <AdminUserMenu adminUser={props.adminUser} logoutUrl={props.adminLogoutUrl} />
            </div>
        </header>
    );
}
