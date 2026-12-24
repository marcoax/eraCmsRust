import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

const CRUMB_SEPARATOR = '/';
const TITLE_LINE_BREAK = /<br\s*\/?>/i;

/** A `<br>` typed in the title breaks the heading line, as eraCms PHP `headingTitle()`; the rest stays text. */
function headingTitle(title: string) {
    return title.split(TITLE_LINE_BREAK).flatMap((line, index) => (index === 0 ? [line] : [<br key={index} />, line]));
}

/** The title on one line, for the breadcrumb, as eraCms PHP `plainTitle()` turns a `<br>` into a space. */
function plainTitle(title: string) {
    return title.split(TITLE_LINE_BREAK).join(' ');
}

interface Props {
    homeUrl: string;
    parent?: {
        title: string;
        url: string;
    };
    article: {
        title: string;
        menuTitle?: string;
        subtitle?: string;
        abstract?: string;
        description?: string;
    };
}

export default function Article({ homeUrl, parent, article }: Props) {
    const { t } = useTranslation('website');

    return (
        <main className="mx-auto mb-5 flex max-w-3xl flex-col gap-12 px-5 py-5 lg:px-0 lg:py-10">
            <header className="flex flex-col gap-6">
                <nav aria-label={t('article.breadcrumb')} className="flex flex-wrap gap-2 text-sm text-ink-600">
                    <Link href={homeUrl} className="underline underline-offset-4">
                        {t('article.home')}
                    </Link>
                    {parent && (
                        <>
                            <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                            <Link href={parent.url} className="underline underline-offset-4">
                                {plainTitle(parent.title)}
                            </Link>
                        </>
                    )}
                    <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                    <span aria-current="page" className="text-primary">
                        {article.menuTitle ?? plainTitle(article.title)}
                    </span>
                </nav>
                <div className="flex flex-col gap-2">
                    {article.subtitle && (
                        <p className="text-sm font-medium tracking-wide text-ink-600 uppercase">{article.subtitle}</p>
                    )}
                    <h1 className="font-display text-3xl font-bold md:text-4xl">{headingTitle(article.title)}</h1>
                </div>
                {article.abstract && (
                    // Sanitized like the description, by the ArticleTranslation model hooks.
                    <div
                        className="article-body text-lg text-ink-600"
                        dangerouslySetInnerHTML={{ __html: article.abstract }}
                    />
                )}
            </header>

            {article.description && (
                // Sanitized by the ArticleTranslation create and update model hooks, so it is printed as it is: writes that skip them, such as bulk inserts, are not.
                <article className="article-body" dangerouslySetInnerHTML={{ __html: article.description }} />
            )}
        </main>
    );
}
