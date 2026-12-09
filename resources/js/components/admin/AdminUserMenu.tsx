// Port of the Admin User menu in eraCmsPhp resources/views/admin/common/navbar.blade.php.
// "Profilo" is left out until the profile modal is built.
import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';
import { ThemeIcons, toggleTheme } from './theme';
import { useAdminSidebar } from './useAdminSidebar';

const MENU_ICON_CLASS = 'w-[16px] text-center text-muted-foreground';

export default function AdminUserMenu({ adminUser, logoutUrl }: { adminUser: AdminUser; logoutUrl: string }) {
    const { t } = useTranslation('admin');
    const { isDesktop } = useAdminSidebar();
    const [open, setOpen] = useState(false);
    const root = useRef<HTMLDivElement>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const content = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) {
            return;
        }
        content.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();

        function closeOutside(event: PointerEvent) {
            if (!root.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        }
        document.addEventListener('pointerdown', closeOutside);

        return () => document.removeEventListener('pointerdown', closeOutside);
    }, [open]);

    function close() {
        setOpen(false);
        trigger.current?.focus();
    }

    function navigate(event: KeyboardEvent) {
        if (event.key === 'Escape') {
            close();
            return;
        }
        if (event.key === 'Tab') {
            setOpen(false);
            return;
        }
        const items = [...(content.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
        const current = items.indexOf(document.activeElement as HTMLElement);
        const next = {
            ArrowDown: (current + 1) % items.length,
            ArrowUp: (current - 1 + items.length) % items.length,
            Home: 0,
            End: items.length - 1,
        }[event.key];
        if (open && next !== undefined) {
            event.preventDefault();
            items[next]?.focus();
        }
    }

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
                    {/* Below lg the topbar has no room for the theme toggle: it moves into this menu. */}
                    {!isDesktop && (
                        <>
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
