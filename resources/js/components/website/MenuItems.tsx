import { usePage } from '@inertiajs/react';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { type MenuEntry, MenuEntryLink } from './MenuEntryLink';
import { plainTitle } from './plainTitle';

type Props = {
    mainMenu: MenuEntry[];
    currentArticle?: { id: number; parentId?: number };
};

interface Layout {
    list: string;
    link: string;
    panel: (label: string, links: ReactNode, seeAll: ReactNode) => ReactNode;
    child: string;
    seeAll: string;
    arrow?: ReactNode;
}

export default function MenuItems({ layout, onEscape }: { layout: Layout; onEscape?: () => void }) {
    const { mainMenu, currentArticle } = usePage<Props>().props;
    const { t } = useTranslation('website');
    const prefix = useId();
    const [expanded, setExpanded] = useState<number>();
    const toggle = useRef<HTMLButtonElement>(null);

    useEffect(() => {
        function escape(event: KeyboardEvent) {
            if (event.key !== 'Escape') return;
            if (expanded === undefined) {
                onEscape?.();
                return;
            }
            event.preventDefault();
            setExpanded(undefined);
            toggle.current?.focus();
        }
        function outside(event: MouseEvent) {
            if (!toggle.current?.parentElement?.contains(event.target as Node)) setExpanded(undefined);
        }
        document.addEventListener('keydown', escape);
        document.addEventListener('click', outside, true);
        return () => {
            document.removeEventListener('keydown', escape);
            document.removeEventListener('click', outside, true);
        };
    }, [expanded, onEscape]);

    return (
        <ul
            className={layout.list}
            onClick={(event) => {
                // A link to the current page does not remount the menu.
                if ((event.target as Element).closest('a')) setExpanded(undefined);
            }}
        >
            {mainMenu
                .filter((entry) => entry.parentId === null)
                .map((entry) => {
                    const children = mainMenu.filter((child) => child.parentId === entry.id);
                    const current = entry.id === currentArticle?.id;
                    const active = current || entry.id === currentArticle?.parentId;
                    const link = layout.link + (active ? ' text-accent' : '');
                    if (!children.length)
                        return (
                            <li key={entry.id}>
                                <MenuEntryLink entry={entry} className={link} isCurrent={current} />
                            </li>
                        );
                    const label = plainTitle(entry.label);
                    const open = expanded === entry.id;
                    const id = prefix + entry.id;
                    return (
                        <li key={entry.id}>
                            <button
                                type="button"
                                ref={open ? toggle : null}
                                aria-expanded={open}
                                aria-controls={id}
                                className={`group cursor-pointer justify-between ${link}`}
                                onClick={() => setExpanded(open ? undefined : entry.id)}
                            >
                                {label}
                                <span
                                    aria-hidden="true"
                                    className="font-mono font-normal text-ink-400 group-aria-expanded:text-current"
                                >
                                    {open ? '−' : '+'}
                                </span>
                            </button>
                            <div id={id} hidden={!open}>
                                {layout.panel(
                                    label,
                                    children.map((child) => (
                                        <li key={child.id}>
                                            <MenuEntryLink
                                                entry={child}
                                                className={layout.child}
                                                isCurrent={child.id === currentArticle?.id}
                                            >
                                                {plainTitle(child.label)}
                                                {layout.arrow}
                                            </MenuEntryLink>
                                        </li>
                                    )),
                                    entry.href !== null && (
                                        <MenuEntryLink entry={entry} className={layout.seeAll} isCurrent={current}>
                                            {t('menu.seeAll') + ' →'}
                                        </MenuEntryLink>
                                    ),
                                )}
                            </div>
                        </li>
                    );
                })}
        </ul>
    );
}
