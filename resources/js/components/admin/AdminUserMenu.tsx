// Port of the Admin User menu in eraCmsPhp resources/views/admin/common/navbar.blade.php.
// "Profilo" and the theme toggle of the mobile menu arrive with #42.
import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminUser } from '../../layouts/AdminLayout';

const MENU_ICON_CLASS = 'w-[16px] text-center text-muted-foreground';

export default function AdminUserMenu({ adminUser, logoutUrl }: { adminUser: AdminUser; logoutUrl: string }) {
    const { t } = useTranslation('admin');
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

    function closeOnEscape(event: KeyboardEvent) {
        if (event.key === 'Escape') {
            setOpen(false);
            trigger.current?.focus();
        }
    }

    return (
        <div ref={root} className="relative" onKeyDown={closeOnEscape}>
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
