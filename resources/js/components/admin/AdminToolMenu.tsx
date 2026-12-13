// Port of the "Strumenti" menu in eraCmsPhp resources/views/admin/common/navbar.blade.php and navbar-tools.blade.php:
// the sections whose list.php entry has `menu.tool.show`, in `menu.tool.order`. Below lg they move into the Admin User
// menu, as in PHP.
import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import type { AdminNavigationSection } from './adminNavigation';
import { useDropdownMenu } from './useDropdownMenu';

export const MENU_ICON_CLASS = 'w-[16px] text-center text-muted-foreground';

export function ToolMenuItems({ tools, itemClass = '' }: { tools: AdminNavigationSection[]; itemClass?: string }) {
    const { t } = useTranslation('admin');

    return tools.map((tool) => (
        <Link key={tool.key} href={tool.listUrl} role="menuitem" className={`dropdown-item ${itemClass}`}>
            <i className={`${tool.icon} ${MENU_ICON_CLASS}`} aria-hidden="true" />
            {t(tool.title)}
        </Link>
    ));
}

export default function AdminToolMenu({ tools }: { tools: AdminNavigationSection[] }) {
    const { t } = useTranslation('admin');
    const { open, setOpen, navigate, root, trigger, content } = useDropdownMenu();

    return (
        <div ref={root} className="relative hidden lg:block" onKeyDown={navigate}>
            <button
                ref={trigger}
                type="button"
                className="flex h-[38px] cursor-pointer items-center gap-[6px] rounded-md px-[12px] hover:bg-muted"
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => setOpen(!open)}
            >
                <i className={`fa-solid fa-screwdriver-wrench ${MENU_ICON_CLASS}`} aria-hidden="true" />
                {t('label.tools')}
                <i className="fa-solid fa-chevron-down text-[10px] text-muted-foreground" aria-hidden="true" />
            </button>
            {open && (
                <div ref={content} role="menu" className="dropdown-menu absolute top-full right-0 mt-[4px]">
                    <ToolMenuItems tools={tools} />
                </div>
            )}
        </div>
    );
}
