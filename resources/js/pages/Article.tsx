import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import ArticleMedia, { type Slide } from '../components/website/ArticleMedia';
import ImageGrid, { type GalleryImage } from '../components/website/ImageGrid';
import { plainTitle, TITLE_LINE_BREAK } from '../components/website/plainTitle';
import Sharer from '../components/website/Sharer';

const CRUMB_SEPARATOR = '/';

/** A `<br>` typed in the title breaks the heading line, as eraCms PHP `headingTitle()`; the rest stays text. */
function headingTitle(title: string) {
    return title.split(TITLE_LINE_BREAK).flatMap((line, index) => (index === 0 ? [line] : [<br key={index} />, line]));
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
        description?: string;
        url?: string;
        video?: string;
        carousel?: Slide[];
        image?: string;
        document?: string;
        documents?: { href: string; extension: string; title: string; description: string | null }[];
        gallery?: GalleryImage[];
    };
}

export default function Article({ homeUrl, parent, article }: Props) {
    const { t } = useTranslation('website');
    const title = plainTitle(article.title);
    const hasAside = article.video || article.carousel || article.image || article.document || article.documents;

    return (
        <main className="page-generic bg-page">
            <header className="page-heading-section">
                <div className="home-container">
                    <div className="page-heading dots-inverse">
                        <nav aria-label={t('article.breadcrumb')} className="page-heading__breadcrumb">
                            <Link href={homeUrl}>{t('article.home')}</Link>
                            {parent && (
                                <>
                                    <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                                    <Link href={parent.url}>{plainTitle(parent.title)}</Link>
                                </>
                            )}
                            <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                            <span aria-current="page" className="text-surface-inverse-foreground">
                                {article.menuTitle ?? title}
                            </span>
                        </nav>
                        <div className="flex flex-col gap-3">
                            {article.subtitle && (
                                <p className="eyebrow flex items-center gap-2.5 md:text-[13px]">
                                    <span className="size-2 shrink-0 rounded-full bg-accent" aria-hidden="true" />
                                    {article.subtitle}
                                </p>
                            )}
                            <h1 className="page-title">{headingTitle(article.title)}</h1>
                        </div>
                    </div>
                </div>
            </header>

            <div className="page-section">
                <div className="home-container page-article">
                    <article className="page-article__body">
                        {article.description && (
                            // Sanitized by the ArticleTranslation create and update model hooks, so it is printed as it is: writes that skip them, such as bulk inserts, are not.
                            <div className="page-prose" dangerouslySetInnerHTML={{ __html: article.description }} />
                        )}
                    </article>
                    {hasAside && (
                        <aside className="page-article__aside">
                            <ArticleMedia
                                title={title}
                                video={article.video}
                                carousel={article.carousel}
                                image={article.image}
                            />
                            {article.document && (
                                <a
                                    href={article.document}
                                    download
                                    className="btn-pill btn-pill-outline gap-2 no-underline"
                                >
                                    <i className="fa fa-download" aria-hidden="true" />
                                    {t('news.download')}
                                </a>
                            )}
                            {article.documents && (
                                <div className="document-list">
                                    <h2 className="eyebrow pb-3 text-ink-600">{t('article.documents')}</h2>
                                    {article.documents.map((document) => (
                                        <a
                                            key={document.href}
                                            href={document.href}
                                            target="_blank"
                                            rel="noopener"
                                            className="document-list-item"
                                        >
                                            <span className="document-list-item__badge" aria-hidden="true">
                                                {document.extension}
                                            </span>
                                            <span className="flex min-w-0 flex-col gap-1">
                                                <span className="font-medium break-words">{document.title}</span>
                                                {document.description && (
                                                    <span className="text-sm text-ink-700">{document.description}</span>
                                                )}
                                            </span>
                                        </a>
                                    ))}
                                </div>
                            )}
                        </aside>
                    )}
                </div>
            </div>

            {article.gallery && <ImageGrid images={article.gallery} />}

            {article.url && (
                <div className="home-container pb-12 lg:pb-16">
                    <Sharer url={article.url} title={title} />
                </div>
            )}
        </main>
    );
}
