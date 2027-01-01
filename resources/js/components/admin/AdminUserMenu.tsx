// "Profile" edits the own record in a modal over any page; its link still leads to the edit page in a new tab.
import { Form, Link, router, usePage } from '@inertiajs/react';
import { type MouseEvent, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';
import type { AdminNavigationSection } from './adminNavigation';
import { type AdminNotice, notifyAdmin } from './AdminNotifier';
import { MENU_ICON_CLASS, ToolMenuItems } from './AdminToolMenu';
import ModalForm, { type ModalFormData } from './form/ModalForm';
import { useModalFormLoader } from './form/useModalFormLoader';
import { isOrdinaryClick } from './isOrdinaryClick';
import { leaveIfSessionEnded } from './leaveIfSessionEnded';
import { ThemeIcons, toggleTheme } from './theme';
import { useAdminSidebar } from './useAdminSidebar';
import { useDropdownMenu } from './useDropdownMenu';

/** What a saved Profile changes around the page and in the list of Admin Users. */
const PROFILE_PROPS = ['adminUser', 'adminLocale', 'impersonation', 'sections', 'rows'];
/** What it also changes on the edit page of the same record. */
const OWN_PAGE_PROPS = ['title', 'values'];

export default function AdminUserMenu({
    adminUser,
    profileUrl,
    profileOpensModal,
    logoutUrl,
    tools,
}: {
    adminUser: AdminUser;
    profileUrl: string | null;
    profileOpensModal: boolean;
    logoutUrl: string;
    tools: AdminNavigationSection[];
}) {
    const { t } = useTranslation('admin');
    const { isDesktop } = useAdminSidebar();
    const { open, setOpen, close, navigate, root, trigger, content } = useDropdownMenu();
    const page = usePage();
    const [profile, setProfile] = useState<ModalFormData | null>(null);
    const loadForm = useModalFormLoader(t('list.requestFailed'));

    async function openProfile(event: MouseEvent<Element>) {
        if (!profileUrl || !profileOpensModal || !isOrdinaryClick(event)) {
            setOpen(false);
            return;
        }
        event.preventDefault();
        // The menu goes away: its button takes the focus, and gets it back from the modal.
        close();
        setProfile(await loadForm(profileUrl));
    }

    /** Refreshes what shows the record and nothing else, so the page keeps its unsaved edits. */
    function saved(notice: AdminNotice) {
        setProfile(null);
        notifyAdmin(String(t(notice.label, notice.params)), notice.kind);
        const isOwnPage = profileUrl && new URL(profileUrl).pathname === page.url.split('?')[0];
        router.reload({
            only: isOwnPage ? [...PROFILE_PROPS, ...OWN_PAGE_PROPS] : PROFILE_PROPS,
            // The record is saved: a failed refresh leaves the page as it was.
            onHttpException: (response) => {
                leaveIfSessionEnded(response.status);
                return false;
            },
            onNetworkError: () => false,
        });
    }

    return (
        <>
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
                                aria-haspopup={profileOpensModal ? 'dialog' : undefined}
                                onClick={(event) => void openProfile(event)}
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
            {/* Outside the menu, which would take its keys. */}
            {profile && profileUrl && (
                <ModalForm<AdminNotice>
                    form={profile}
                    url={profileUrl}
                    model={t('label.profile')}
                    recordTitle={adminUser.fullName}
                    onSaved={saved}
                    onClose={() => setProfile(null)}
                />
            )}
        </>
    );
}
