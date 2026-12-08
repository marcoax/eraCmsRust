import { Link, usePage } from '@inertiajs/react';
import { useEffect, type ReactNode } from 'react';

type WebsiteProps = {
    websiteLocale: string;
    websiteLocales?: { locale: string; href: string }[];
};

export default function WebsiteLayout({ children }: { children: ReactNode }) {
    const { websiteLocale, websiteLocales } = usePage<WebsiteProps>().props;

    useEffect(() => {
        document.documentElement.lang = websiteLocale;
    }, [websiteLocale]);

    return (
        <>
            {websiteLocales && (
                <header className="absolute top-0 right-0 flex gap-3 rounded-bl-lg bg-white px-6 py-3 text-sm text-ink uppercase">
                    {websiteLocales.map(({ locale, href }) =>
                        locale === websiteLocale ? (
                            <span key={locale} lang={locale} aria-current="true" className="font-bold">
                                {locale}
                            </span>
                        ) : (
                            <Link key={locale} href={href} hrefLang={locale} lang={locale} className="underline">
                                {locale}
                            </Link>
                        ),
                    )}
                </header>
            )}
            {children}
        </>
    );
}
