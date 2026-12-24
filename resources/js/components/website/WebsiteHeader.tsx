import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import FullscreenMenu from './FullscreenMenu';
import LanguageSelector from './LanguageSelector';

/** The scroll of eraCms PHP `features/homeHeader.js` past which the bar turns solid. */
const SCROLL_THRESHOLD = 100;

/** The bar of eraCms PHP `navigation/fullscreen.blade.php`. On phones the menu holds the language selector. */
export default function WebsiteHeader({ overSlider = false }: { overSlider?: boolean }) {
    const {
        url,
        props: { name, homeUrl },
    } = usePage<{ name: string; homeUrl: string }>();
    const [isScrolled, setScrolled] = useState(false);
    const isTransparent = overSlider && !isScrolled;

    useEffect(() => {
        const update = () => setScrolled(window.scrollY > SCROLL_THRESHOLD);
        update();
        window.addEventListener('scroll', update, { passive: true });
        return () => window.removeEventListener('scroll', update);
    }, []);

    return (
        <header
            className={`fixed top-0 left-0 z-50 w-full transition-colors duration-200 [&_:focus-visible]:outline-2 [&_:focus-visible]:outline-offset-2 [&_:focus-visible]:outline-accent ${isTransparent ? 'bg-transparent text-surface-inverse-foreground' : 'bg-page text-surface-inverse'}`}
        >
            <div
                className={`mx-auto flex h-(--navbar-height-mobile) w-full max-w-[1320px] items-center justify-between gap-6 lg:h-(--navbar-height) ${overSlider ? 'px-9 md:px-18' : 'px-4 md:px-6'}`}
            >
                <Link href={homeUrl}>
                    <img
                        src={isTransparent ? '/website/images/logo-white.svg' : '/website/images/logo.svg'}
                        alt={name}
                        className="h-(--navbar-height-logo-mobile) w-auto max-w-full lg:h-(--navbar-height-logo)"
                    />
                </Link>
                <div className="flex items-center gap-2.5">
                    <div className="hidden md:flex">
                        <LanguageSelector look={isTransparent ? 'dark' : 'light'} />
                    </div>
                    {/* The layout outlives the visit: the key closes the menu on another page, as with the Back button. */}
                    <FullscreenMenu key={url} />
                </div>
            </div>
        </header>
    );
}
