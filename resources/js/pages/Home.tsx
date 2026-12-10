import { useTranslation } from 'react-i18next';

interface Props {
    article: {
        title: string;
        subtitle?: string;
        description?: string;
    };
}

export default function Home({ article }: Props) {
    const { t } = useTranslation('website');

    return (
        <main
            aria-label={t('home.landmark')}
            className="mx-auto flex min-h-screen max-w-3xl flex-col gap-6 px-6 py-24 text-ink"
        >
            <header className="flex flex-col gap-2">
                {article.subtitle && (
                    <p className="text-sm font-medium tracking-wide text-ink-muted uppercase">{article.subtitle}</p>
                )}
                <h1 className="font-serif text-5xl">{article.title}</h1>
            </header>

            {article.description && (
                // Sanitized by the ArticleTranslation create and update model hooks, so it is printed as it is: writes that skip them, such as bulk inserts, are not.
                <div className="article-body" dangerouslySetInnerHTML={{ __html: article.description }} />
            )}
        </main>
    );
}
