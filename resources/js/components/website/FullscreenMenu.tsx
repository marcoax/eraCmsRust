import { Glyph, Socials, menuButton } from './MenuControls';
import { Link, usePage } from '@inertiajs/react';
import { type MouseEvent, useId, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import LanguageSelector from './LanguageSelector';
import { type MenuEntry, MenuEntryLink } from './MenuEntryLink';
import { plainTitle } from './plainTitle';
import type { SocialLink } from './WebsiteFooter';

const EYEBROW_SEPARATOR = ' · ';
const ARROW = ' →';
const CIRCLE =
    'inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-pill text-surface-inverse-foreground transition-colors';
const GHOST_CIRCLE = `${CIRCLE} border border-white/40 hover:border-white`;

interface Props {
    name: string;
    homeUrl: string;
    mainMenu: MenuEntry[];
    footer: { socials: SocialLink[] };
    /** The Article the page shows, when it shows one. */
    currentArticle?: { id: number; parentId?: number };
}

/**
 * The Fullscreen Menu, and the button of the bar that opens it.
 *
 * A native modal dialog: the browser makes the page behind it inert, closes it on Escape and returns the focus.
 */
export default function FullscreenMenu() {
    const { name, homeUrl, mainMenu, footer, currentArticle } = usePage<Props & Record<string, unknown>>().props;
    const { t } = useTranslation('website');
    const dialogId = useId();
    const dialog = useRef<HTMLDialogElement>(null);
    const closeButton = useRef<HTMLButtonElement>(null);

    const topEntries = mainMenu.filter(({ parentId }) => parentId === null);
    const isActive = ({ id }: MenuEntry) => id === currentArticle?.id || id === currentArticle?.parentId;
    const [openId, setOpenId] = useState(() => topEntries.find(isActive)?.id);

    function open() {
        dialog.current?.showModal();
        closeButton.current?.focus();
    }

    /** An Inertia visit does not reload the page, and a link to the current page changes nothing else. */
    function closeOnLink(event: MouseEvent) {
        if ((event.target as Element).closest('a')) dialog.current?.close();
    }

    return (
        <>
            <button
                type="button"
                aria-haspopup="dialog"
                aria-controls={dialogId}
                aria-label={t('menu.title')}
                onClick={open}
                className={menuButton}
            >
                <Glyph path="M4 9h16M4 15h16" />
            </button>
            <dialog
                ref={dialog}
                id={dialogId}
                aria-label={t('menu.title')}
                onClick={closeOnLink}
                className="fullscreen-menu size-full max-h-none max-w-none flex-col overflow-y-auto px-5 pt-3 pb-6 text-surface-inverse-foreground open:flex md:px-[60px] md:pt-5 md:pb-10"
            >
                <div className="flex items-center justify-between gap-6">
                    <Link href={homeUrl}>
                        <img
                            src="/website/images/logo-white.svg"
                            alt={name}
                            className="h-(--navbar-height-logo-mobile) w-auto max-w-full lg:h-(--navbar-height-logo)"
                        />
                    </Link>
                    <div className="flex items-center gap-2.5">
                        <div className="hidden md:flex">
                            <LanguageSelector look="darkPills" />
                        </div>
                        <button
                            ref={closeButton}
                            type="button"
                            aria-label={t('menu.close')}
                            onClick={() => dialog.current?.close()}
                            className={GHOST_CIRCLE}
                        >
                            <Glyph path="M6 6l12 12M18 6L6 18" />
                        </button>
                    </div>
                </div>
                <nav className="relative mt-6 flex flex-1 items-center py-6" aria-label={t('menu.title')}>
                    <ul className="flex w-full flex-col gap-0.5 md:gap-1 md:pr-[380px]">
                        {topEntries.map((entry, index) => (
                            <TopEntry
                                key={entry.id}
                                entry={entry}
                                number={String(index + 1).padStart(2, '0')}
                                childEntries={mainMenu.filter(({ parentId }) => parentId === entry.id)}
                                currentId={currentArticle?.id}
                                isActive={isActive(entry)}
                                isOpen={entry.id === openId}
                                onToggle={() => setOpenId(entry.id === openId ? undefined : entry.id)}
                            />
                        ))}
                    </ul>
                </nav>
                <div className="flex flex-col gap-3.5 border-t border-ink-850 pt-5 md:flex-row md:items-center md:justify-end md:pt-6">
                    <div className="flex md:hidden">
                        <LanguageSelector look="dark" />
                    </div>
                    {footer.socials.length > 0 && (
                        <Socials socials={footer.socials} className="gap-x-5 text-ink-350 md:gap-x-6 md:text-[13px]" />
                    )}
                </div>
            </dialog>
        </>
    );
}

interface TopEntryProps {
    entry: MenuEntry;
    number: string;
    childEntries: MenuEntry[];
    currentId?: number;
    isActive: boolean;
    isOpen: boolean;
    onToggle: () => void;
}

/** A top entry of the menu: a link, or a toggle for an entry with children. */
function TopEntry({ entry, number, childEntries, currentId, isActive, isOpen, onToggle }: TopEntryProps) {
    const { t } = useTranslation('website');
    const childrenId = useId();
    const label = plainTitle(entry.label);
    const childLink = 'flex min-h-11 items-center text-sm md:text-lg';
    const idleChildLink = `${childLink} text-ink-200 hover:text-surface-inverse-foreground md:text-ink-150`;

    return (
        <li className={`flex items-baseline gap-x-4 md:gap-x-7 ${childEntries.length > 0 ? 'flex-wrap' : ''}`}>
            <span aria-hidden="true" className="w-[22px] shrink-0 font-mono text-xs text-ink-500 md:w-7 md:text-sm">
                {number}
            </span>
            <MenuEntryLink
                entry={entry}
                isCurrent={entry.id === currentId}
                className={`py-2 font-display text-[52px] leading-none font-extrabold hover:text-surface-inverse-foreground md:py-1.5 md:text-[min(96px,10vh)] ${isActive ? 'text-surface-inverse-foreground' : 'text-ink-500 md:text-ink-550'}`}
            >
                {label}
                {isActive && (
                    <span className="ml-4 inline-block size-2.5 rounded-pill bg-accent align-middle md:ml-7 md:size-3.5" />
                )}
            </MenuEntryLink>
            {childEntries.length > 0 && (
                <>
                    <button
                        type="button"
                        aria-controls={childrenId}
                        aria-expanded={isOpen}
                        aria-label={label}
                        onClick={onToggle}
                        className={`${GHOST_CIRCLE} self-center font-mono text-lg`}
                    >
                        <span aria-hidden="true">{isOpen ? '−' : '+'}</span>
                    </button>
                    <ul
                        id={childrenId}
                        hidden={!isOpen}
                        className="basis-full pl-[38px] md:absolute md:top-1/2 md:right-0 md:w-[300px] md:-translate-y-1/2 md:border-l md:border-ink-850 md:pl-10"
                    >
                        <li
                            aria-hidden="true"
                            className="mb-2 hidden font-mono text-xs tracking-[.12em] text-ink-500 uppercase md:block"
                        >
                            {[number, label].join(EYEBROW_SEPARATOR)}
                        </li>
                        {childEntries.map((child) => (
                            <li key={child.id}>
                                <MenuEntryLink
                                    entry={child}
                                    isCurrent={child.id === currentId}
                                    className={child.id === currentId ? `${childLink} text-accent` : idleChildLink}
                                />
                            </li>
                        ))}
                        {entry.href !== null && (
                            <li>
                                <MenuEntryLink entry={entry} className={idleChildLink}>
                                    {t('menu.seeAll') + ARROW}
                                </MenuEntryLink>
                            </li>
                        )}
                    </ul>
                </>
            )}
        </li>
    );
}
