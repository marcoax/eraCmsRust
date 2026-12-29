import { usePage } from '@inertiajs/react';
import { type KeyboardEvent, useId, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import LanguageSelector from './LanguageSelector';
import { Glyph, menuButton, Socials } from './MenuControls';
import MenuItems from './MenuItems';
import type { SocialLink } from './WebsiteFooter';

const subLink =
    'flex min-h-11 items-center text-base text-ink-750 hover:text-accent aria-[current=page]:text-accent md:text-[17px]';

function keepTabInside(event: KeyboardEvent<HTMLDialogElement>) {
    if (event.key !== 'Tab') return;
    const controls = [...event.currentTarget.querySelectorAll<HTMLElement>('button, a[href]')].filter(
        (control) => !control.closest('[hidden]'),
    );
    const first = controls[0];
    const last = controls.at(-1);
    if (event.target === (event.shiftKey ? first : last)) {
        event.preventDefault();
        (event.shiftKey ? last : first)?.focus();
    }
}

export default function SlideMenu() {
    const { t } = useTranslation('website');
    const {
        footer: { socials },
    } = usePage<{ footer: { socials: SocialLink[] } }>().props;
    const id = useId();
    const dialog = useRef<HTMLDialogElement>(null);
    const [open, setOpen] = useState(false);

    function close() {
        dialog.current?.close();
        setOpen(false);
    }

    return (
        <>
            <button
                type="button"
                className={menuButton}
                aria-label={t('menu.title')}
                aria-haspopup="dialog"
                aria-controls={id}
                aria-expanded={open}
                onClick={() => {
                    dialog.current?.showModal();
                    setOpen(true);
                }}
            >
                <Glyph path="M4 9h16M4 15h16" />
            </button>
            <dialog
                ref={dialog}
                id={id}
                aria-label={t('menu.title')}
                onKeyDown={keepTabInside}
                onClose={() => setOpen(false)}
                onClick={(event) => {
                    if (event.target === event.currentTarget || (event.target as Element).closest('a')) close();
                }}
                className="slide-menu fixed inset-0 m-0 size-full max-h-none max-w-none overflow-hidden bg-transparent text-surface-foreground backdrop:bg-[#111]/45"
            >
                <div className="absolute inset-y-2 right-2 left-10 flex flex-col overflow-y-auto rounded-card bg-surface px-6 pt-4 pb-6 md:inset-y-3 md:right-3 md:left-auto md:w-[480px] md:px-8 md:pt-6 md:pb-7">
                    <div className="flex items-center justify-between">
                        <span className="font-mono text-[11px] tracking-[.12em] text-ink-600 uppercase md:text-xs">
                            {t('menu.title')}
                        </span>
                        <button type="button" className={menuButton} aria-label={t('menu.close')} onClick={close}>
                            <Glyph path="M6 6l12 12M18 6L6 18" />
                        </button>
                    </div>
                    <nav aria-label={t('menu.title')}>
                        {/* The key collapses the submenus on close, while the entries stay in the drawer as it slides out. */}
                        <MenuItems
                            key={String(open)}
                            layout={{
                                list: 'mt-4 flex flex-col md:mt-7',
                                link: 'flex min-h-11 w-full items-center border-b border-ink-100 py-3.5 text-left text-[26px] font-semibold tracking-[-.02em] hover:text-accent md:py-4 md:text-[30px] [&>span]:text-xl md:[&>span]:text-[22px]',
                                child: subLink,
                                seeAll: subLink,
                                panel: (_, links, seeAll) => (
                                    <ul className="border-b border-ink-100 pt-1.5 pb-2.5 md:pt-2 md:pb-3 md:pl-1">
                                        {links}
                                        <li>{seeAll}</li>
                                    </ul>
                                ),
                            }}
                        />
                    </nav>
                    <div className="mt-auto flex flex-wrap items-center justify-between gap-x-4 pt-8">
                        <LanguageSelector look="lightPills" />
                        {socials.length > 0 && <Socials socials={socials} className="gap-x-4" />}
                    </div>
                </div>
            </dialog>
        </>
    );
}
