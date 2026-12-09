import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

const CRUMB_SEPARATOR = '/';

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
        <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-12 px-6 py-24 text-ink">
            <header className="flex flex-col gap-6">
                <nav aria-label={t('article.breadcrumb')} className="flex flex-wrap gap-2 text-sm text-ink-muted">
                    <Link href={homeUrl} className="underline underline-offset-4">
                        {t('article.home')}
                    </Link>
                    {parent && (
                        <>
                            <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                            <Link href={parent.url} className="underline underline-offset-4">
                                {parent.title}
                            </Link>
                        </>
                    )}
                    <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                    <span aria-current="page" className="text-ink">
                        {article.menuTitle ?? article.title}
                    </span>
                </nav>
                <div className="flex flex-col gap-2">
                    {article.subtitle && (
                        <p className="text-sm font-medium tracking-wide text-ink-muted uppercase">{article.subtitle}</p>
                    )}
                    <h1 className="font-serif text-5xl">{article.title}</h1>
                </div>
                {article.abstract && (
                    // Sanitized when the Article is saved, like the description...
                    <div
                        className="article-body text-lg text-ink-muted"
                        dangerouslySetInnerHTML={{ __html: article.abstract }}
                    />
                )}
            </header>

            {article.description && (
                // Sanitized when the Article is saved, so it is printed as it is...
                <article className="article-body" dangerouslySetInnerHTML={{ __html: article.description }} />
            )}
        </main>
    );
}
