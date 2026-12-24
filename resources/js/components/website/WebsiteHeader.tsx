import { Link, usePage } from '@inertiajs/react';
import FullscreenMenu from './FullscreenMenu';
import LanguageSelector from './LanguageSelector';

/** The bar of eraCms PHP `navigation/fullscreen.blade.php`. On phones the menu holds the language selector. */
export default function WebsiteHeader() {
    const {
        url,
        props: { name, homeUrl },
    } = usePage<{ name: string; homeUrl: string }>();

    return (
        <header className="fixed top-0 left-0 z-50 w-full bg-page text-surface-inverse [&_:focus-visible]:outline-2 [&_:focus-visible]:outline-offset-2 [&_:focus-visible]:outline-accent">
            <div className="mx-auto flex h-(--navbar-height-mobile) w-full max-w-[1320px] items-center justify-between gap-6 px-4 md:px-6 lg:h-(--navbar-height)">
                <Link href={homeUrl}>
                    <img
                        src="/website/images/logo.svg"
                        alt={name}
                        className="h-(--navbar-height-logo-mobile) w-auto max-w-full lg:h-(--navbar-height-logo)"
                    />
                </Link>
                <div className="flex items-center gap-2.5">
                    <div className="hidden md:flex">
                        <LanguageSelector />
                    </div>
                    {/* The layout outlives the visit: the key closes the menu on another page, as with the Back button. */}
                    <FullscreenMenu key={url} />
                </div>
            </div>
        </header>
    );
}
