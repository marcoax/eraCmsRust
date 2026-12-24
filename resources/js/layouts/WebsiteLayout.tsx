import { usePage } from '@inertiajs/react';
import { useEffect, useMemo, type ReactNode } from 'react';
import { I18nextProvider } from 'react-i18next';
import { replaceBrokenImages } from '../components/website/brokenImages';
import LanguageSelector from '../components/website/LanguageSelector';
import WebsiteFooter from '../components/website/WebsiteFooter';
import WebsiteHeader from '../components/website/WebsiteHeader';
import { createWebsiteI18n, type WebsiteLocale } from '../i18n/website';

/** The header and footer of eraCms PHP `website/app.blade.php` around a page. */
export default function WebsiteLayout({ children }: { children: ReactNode }) {
    // The Home slider lies under the bar, which is transparent over it.
    const hasSlider = Boolean(usePage().props.slider);

    return (
        <WebsiteDocument>
            <div className={hasSlider ? undefined : 'pt-(--navbar-height-mobile) lg:pt-(--navbar-height)'}>
                <WebsiteHeader overSlider={hasSlider} />
                {children}
                <WebsiteFooter />
            </div>
        </WebsiteDocument>
    );
}

/** Coming soon and the error pages fill the screen without header and footer, as in eraCms PHP. */
export function FullScreenWebsiteLayout({ children }: { children: ReactNode }) {
    return (
        <WebsiteDocument>
            <LanguageSelector className="absolute top-3 right-4 bg-surface md:right-6" />
            {children}
        </WebsiteDocument>
    );
}

function WebsiteDocument({ children }: { children: ReactNode }) {
    const { websiteLocale, websitePrimaryLocale } = usePage<{
        websiteLocale: WebsiteLocale;
        websitePrimaryLocale: WebsiteLocale;
    }>().props;
    const i18n = useMemo(
        () => createWebsiteI18n(websiteLocale, websitePrimaryLocale),
        [websiteLocale, websitePrimaryLocale],
    );

    useEffect(() => {
        document.documentElement.lang = websiteLocale;
    }, [websiteLocale]);

    useEffect(() => replaceBrokenImages(document), []);

    return <I18nextProvider i18n={i18n}>{children}</I18nextProvider>;
}
