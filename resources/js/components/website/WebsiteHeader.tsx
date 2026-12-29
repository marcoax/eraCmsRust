import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import DefaultMenu from './DefaultMenu';
import SlideMenu from './SlideMenu';
import FullscreenMenu from './FullscreenMenu';
import LanguageSelector from './LanguageSelector';

/** The scroll of eraCms PHP `features/homeHeader.js` past which the bar turns solid. */
const SCROLL_THRESHOLD = 100;

export type MenuType = 'default' | 'slide' | 'fullscreen';
export default function WebsiteHeader({ menuType, overSlider }: { menuType: MenuType; overSlider: boolean }) {
    const {
        url,
        props: { name, homeUrl },
    } = usePage<{ name: string; homeUrl: string }>();
    const [isScrolled, setScrolled] = useState(false);
    const isDefault = menuType === 'default';
    const isTransparent = overSlider && !isScrolled;

    useEffect(() => {
        if (!overSlider) return;
        const update = () => setScrolled(window.scrollY > SCROLL_THRESHOLD);
        update();
        window.addEventListener('scroll', update, { passive: true });
        return () => window.removeEventListener('scroll', update);
    }, [overSlider]);

    return (
        <header
            className={`fixed top-0 left-0 z-50 w-full transition-colors duration-200 [&_:focus-visible]:outline-2 [&_:focus-visible]:outline-offset-2 [&_:focus-visible]:outline-accent ${isTransparent ? 'bg-transparent text-surface-inverse-foreground' : 'bg-page text-surface-inverse'}`}
        >
            <div
                className={`relative mx-auto flex w-full max-w-[1320px] items-center justify-between gap-6 ${isDefault ? 'h-16 md:h-20' : 'h-(--navbar-height-mobile) lg:h-(--navbar-height)'} ${overSlider ? 'px-9 md:px-18' : 'px-4 md:px-6'}`}
            >
                <Link href={homeUrl}>
                    <img
                        src={isTransparent ? '/website/images/logo-white.svg' : '/website/images/logo.svg'}
                        alt={name}
                        className={
                            isDefault
                                ? 'w-36 max-w-full md:w-[200px]'
                                : 'h-(--navbar-height-logo-mobile) w-auto max-w-full lg:h-(--navbar-height-logo)'
                        }
                    />
                </Link>
                {isDefault && <DefaultMenu key={url} />}
                <div className={isDefault ? 'hidden md:flex' : 'flex items-center gap-2.5'}>
                    <div className="hidden md:flex">
                        <LanguageSelector look={isTransparent ? 'dark' : 'light'} />
                    </div>
                    {/* The layout outlives the visit: the key closes the menu on another page, as with the Back button. */}
                    {menuType === 'slide' ? <SlideMenu key={url} /> : !isDefault && <FullscreenMenu key={url} />}
                </div>
            </div>
        </header>
    );
}
