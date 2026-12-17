// Port of the Admin User menu in eraCmsPhp resources/views/admin/common/navbar.blade.php.
// "Profile" opens the edit page of the own record; PHP opens it in a modal, which waits for #59.
import { Form, Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';
import type { AdminNavigationSection } from './adminNavigation';
import { MENU_ICON_CLASS, ToolMenuItems } from './AdminToolMenu';
import { ThemeIcons, toggleTheme } from './theme';
import { useAdminSidebar } from './useAdminSidebar';
import { useDropdownMenu } from './useDropdownMenu';

export default function AdminUserMenu({
    adminUser,
    profileUrl,
    logoutUrl,
    tools,
}: {
    adminUser: AdminUser;
    profileUrl: string | null;
    logoutUrl: string;
    tools: AdminNavigationSection[];
}) {
    const { t } = useTranslation('admin');
    const { isDesktop } = useAdminSidebar();
    const { open, setOpen, close, navigate, root, trigger, content } = useDropdownMenu();

    return (
        <div ref={root} className="relative" onKeyDown={navigate}>
            <button
                ref={trigger}
                type="button"
                className="flex min-h-[44px] min-w-[44px] cursor-pointer items-center justify-center gap-[10px] rounded-md hover:bg-muted lg:min-h-[38px] lg:px-[8px]"
                aria-label={adminUser.fullName}
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => setOpen(!open)}
            >
                <span
                    className="flex size-[32px] shrink-0 items-center justify-center rounded-full bg-accent text-[12px] font-semibold text-primary"
                    aria-hidden="true"
                >
                    {adminUser.initials}
                </span>
                <span className="hidden font-medium lg:inline">{adminUser.fullName}</span>
            </button>
            {open && (
                <div ref={content} role="menu" className="dropdown-menu absolute top-full right-0 mt-[4px]">
                    {/* Below lg the topbar has no room for Tools and the theme toggle: they move into this menu. */}
                    {!isDesktop && (
                        <>
                            <ToolMenuItems tools={tools} itemClass="min-h-[44px]" />
                            <button
                                type="button"
                                role="menuitem"
                                className="dropdown-item min-h-[44px]"
                                onClick={() => {
                                    toggleTheme();
                                    close();
                                }}
                            >
                                <ThemeIcons className={MENU_ICON_CLASS} />
                                {t('label.toggleTheme')}
                            </button>
                            <div role="separator" className="my-1 border-t" />
                        </>
                    )}
                    {profileUrl && (
                        <Link
                            href={profileUrl}
                            role="menuitem"
                            className="dropdown-item max-lg:min-h-[44px]"
                            onClick={() => setOpen(false)}
                        >
                            <i className={`fa-solid fa-user ${MENU_ICON_CLASS}`} aria-hidden="true" />
                            {t('label.profile')}
                        </Link>
                    )}
                    <Form action={logoutUrl} method="post">
                        <button type="submit" role="menuitem" className="dropdown-item max-lg:min-h-[44px]">
                            <i className={`fa-solid fa-sign-out-alt ${MENU_ICON_CLASS}`} aria-hidden="true" />
                            {t('label.logout')}
                        </button>
                    </Form>
                </div>
            )}
        </div>
    );
}
