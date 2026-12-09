// Port of eraCmsPhp resources/views/admin/master.blade.php, common/navbar.blade.php and home.blade.php.
// The sidebar, the theme toggle and the dashboard cards arrive with #42, and with the
// sidebar the master's `lg:grid lg:grid-cols-[auto_minmax(0,1fr)]` wrapper: alone, the content would fill only its auto column.
import { usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import AdminUserMenu from '../../components/admin/AdminUserMenu';
import AdminLayout, { type AdminUser } from '../../layouts/AdminLayout';

export default function Dashboard() {
    const { t } = useTranslation('admin');
    const { url, props } = usePage<{ adminUser: AdminUser; adminLogoutUrl: string }>();
    const { adminUser, adminLogoutUrl } = props;

    return (
        <div className="flex min-w-0 flex-col">
            <header className="sticky top-0 z-10 flex h-[56px] shrink-0 items-center gap-[10px] border-b bg-card px-[8px] lg:h-[64px] lg:pr-[28px] lg:pl-[16px]">
                <a href={url} className="absolute left-1/2 -translate-x-1/2 lg:hidden">
                    <img src="/admin/images/logo.svg" alt={t('title')} className="h-[24px] w-auto dark:hidden" />
                    <img
                        src="/admin/images/logo-white.svg"
                        alt={t('title')}
                        className="hidden h-[24px] w-auto dark:block"
                    />
                </a>

                <div className="ml-auto flex items-center gap-[4px]">
                    <AdminUserMenu adminUser={adminUser} logoutUrl={adminLogoutUrl} />
                </div>
            </header>
            <main id="home-buttons" className="px-page pt-[18px] pb-[28px] md:pt-[28px] md:pb-[40px]">
                <h1 className="sr-only">{t('dashboard.title')}</h1>
            </main>
        </div>
    );
}

Dashboard.layout = AdminLayout;
