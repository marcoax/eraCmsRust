import { useId, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import LanguageSelector from './LanguageSelector';
import { Glyph, menuButton } from './MenuControls';
import MenuItems from './MenuItems';

const ARROW = '→';

export default function DefaultMenu() {
    const { t } = useTranslation('website');
    const [open, setOpen] = useState(false);
    const id = useId();
    const button = useRef<HTMLButtonElement>(null);

    function close() {
        if (!open) return;
        setOpen(false);
        button.current?.focus();
    }

    return (
        <>
            <button
                ref={button}
                type="button"
                className={`${menuButton} md:hidden`}
                aria-label={t('menu.title')}
                aria-controls={id}
                aria-expanded={open}
                onClick={() => setOpen(!open)}
            >
                <Glyph path={open ? 'M6 6l12 12M18 6L6 18' : 'M4 9h16M4 15h16'} />
            </button>
            <div
                id={id}
                className={`absolute inset-x-3 top-full max-h-[calc(100dvh-80px)] overflow-y-auto rounded-card bg-surface px-5 pt-2 pb-5 shadow-menu-sm md:static md:flex md:max-h-none md:overflow-visible md:rounded-none md:bg-transparent md:p-0 md:shadow-none ${open ? '' : 'hidden'}`}
                onClick={(event) => {
                    if ((event.target as Element).closest('a')) setOpen(false);
                }}
            >
                <nav aria-label={t('menu.title')}>
                    <MenuItems
                        onEscape={close}
                        layout={{
                            list: 'flex flex-col md:flex-row md:items-center md:gap-1.5',
                            link: 'flex min-h-11 w-full items-center gap-2 border-b border-ink-100 py-4 font-mono text-sm tracking-[.06em] uppercase hover:text-accent md:w-auto md:rounded-pill md:border-0 md:px-4 md:py-3 md:text-[13px] md:aria-expanded:bg-surface-inverse md:aria-expanded:text-surface-inverse-foreground',
                            child: 'flex min-h-11 items-center justify-between py-2.5 text-[15px] text-ink-750 hover:text-accent aria-[current=page]:text-accent md:border-b md:border-ink-100 md:py-3 md:text-[17px] md:font-medium md:text-surface-inverse',
                            arrow: (
                                <span className="hidden text-ink-300 md:inline" aria-hidden="true">
                                    {ARROW}
                                </span>
                            ),
                            seeAll: 'inline-flex min-h-11 items-center font-mono text-xs uppercase hover:text-accent md:mt-3',
                            panel: (label, links, seeAll) => (
                                <div className="border-b border-ink-100 py-1.5 pl-3 md:absolute md:top-full md:left-1/2 md:mt-1 md:w-[min(900px,calc(100vw-48px))] md:-translate-x-1/2 md:rounded-card md:border-0 md:bg-surface md:p-8 md:pb-6 md:shadow-menu">
                                    <p className="mb-4 hidden font-mono text-[11px] tracking-[.12em] text-ink-600 uppercase md:block">
                                        {label}
                                    </p>
                                    <ul className="flex flex-col md:grid md:grid-cols-2 md:gap-x-6 md:gap-y-1">
                                        {links}
                                    </ul>
                                    {seeAll}
                                </div>
                            ),
                        }}
                    />
                </nav>
                <div className="mt-5 flex md:hidden">
                    <LanguageSelector />
                </div>
            </div>
        </>
    );
}
