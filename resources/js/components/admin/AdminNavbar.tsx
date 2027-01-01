import { Link, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';
import { toolSections, type AdminNavigationProps } from './adminNavigation';
import AdminLogo from './AdminLogo';
import { SideBarToggle } from './AdminSidebar';
import AdminToolMenu from './AdminToolMenu';
import AdminUserMenu from './AdminUserMenu';
import { ThemeIcons, toggleTheme } from './theme';

export default function AdminNavbar() {
    const { t } = useTranslation('admin');
    const { props, url } = usePage<
        AdminNavigationProps & {
            adminUser: AdminUser;
            adminDashboardUrl: string;
            /** `null` when the Admin Users section has no form. */
            adminProfileUrl: string | null;
            adminProfileOpensModal: boolean;
            adminLogoutUrl: string;
        }
    >();
    const tools = toolSections(props.sections ?? []);

    return (
        <header className="sticky top-0 z-10 flex h-[56px] shrink-0 items-center gap-[10px] border-b bg-card px-[8px] lg:h-[64px] lg:pr-[28px] lg:pl-[16px]">
            <SideBarToggle />

            <Link href={props.adminDashboardUrl} className="absolute left-1/2 -translate-x-1/2 lg:hidden">
                <AdminLogo className="h-[24px]" />
            </Link>

            <div className="ml-auto flex items-center gap-[4px]">
                {tools.length > 0 && <AdminToolMenu tools={tools} />}

                <button
                    type="button"
                    className="hidden size-[38px] shrink-0 cursor-pointer items-center justify-center rounded-md text-muted-foreground hover:bg-muted lg:flex"
                    aria-label={t('label.toggleTheme')}
                    onClick={toggleTheme}
                >
                    <ThemeIcons />
                </button>

                {/* Another page starts with the menu and the Profile closed. */}
                <AdminUserMenu
                    key={url}
                    adminUser={props.adminUser}
                    profileUrl={props.adminProfileUrl}
                    profileOpensModal={props.adminProfileOpensModal}
                    logoutUrl={props.adminLogoutUrl}
                    tools={tools}
                />
            </div>
        </header>
    );
}
