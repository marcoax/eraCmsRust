// eraCms PHP `components/website/news/single.blade.php` and `sidebar.blade.php`.
import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { CardImage, metaLine, type NewsCard } from '../../components/website/NewsCards';
import Sharer from '../../components/website/Sharer';

const CRUMB_SEPARATOR = '/';
const BACK = '←';
const HASH = '#';

interface Props {
    homeUrl: string;
    listTitle: string;
    listUrl: string;
    news: {
        title: string;
        url: string;
        date?: string;
        subtitle?: string;
        description?: string;
        video?: string;
        image?: string;
        document?: string;
        tags: { title: string; slug: string; href: string }[];
    };
    latest: NewsCard[];
}

export default function Show({ homeUrl, listTitle, listUrl, news, latest }: Props) {
    const { t } = useTranslation('website');
    const meta = metaLine(news.date, news.tags[0]?.title);

    return (
        <main className="bg-page">
            <header className="mx-auto max-w-[1320px] px-5 pt-6 pb-6 md:px-6 md:pt-14 md:pb-10">
                <nav aria-label={t('article.breadcrumb')} className="news-breadcrumb mb-5 md:mb-7">
                    <Link href={listUrl} className="py-1 md:hidden">
                        {BACK} {listTitle}
                    </Link>
                    <Link href={homeUrl} className="hidden md:inline">
                        {t('article.home')}
                    </Link>
                    <span aria-hidden="true" className="hidden md:inline">
                        {CRUMB_SEPARATOR}
                    </span>
                    <Link href={listUrl} className="hidden md:inline">
                        {listTitle}
                    </Link>
                    <span aria-hidden="true" className="hidden md:inline">
                        {CRUMB_SEPARATOR}
                    </span>
                    <span aria-current="page" className="hidden truncate text-primary md:inline">
                        {news.title}
                    </span>
                </nav>
                {meta && <p className="eyebrow mb-3 tracking-[.1em] text-accent md:mb-4 md:text-[13px]">{meta}</p>}
                <h1 className="news-title">{news.title}</h1>
                {news.subtitle && (
                    <p className="mt-4 mb-0 text-[17px] leading-[1.55] text-ink-750 md:mt-6 md:text-[21px]">
                        {news.subtitle}
                    </p>
                )}
            </header>
            <div className="home-container pb-6 md:pb-10">
                {news.video ? (
                    // An embedded video cannot be cropped to the 21:9 hero: it keeps 16:9 within the header's column.
                    <div className="mx-auto max-w-[1320px]">
                        <iframe
                            className="aspect-video w-full rounded-[20px] md:rounded-card-lg"
                            src={`https://www.youtube-nocookie.com/embed/${encodeURIComponent(news.video)}?rel=0`}
                            title={news.title}
                            allowFullScreen
                        />
                    </div>
                ) : news.image ? (
                    <img src={news.image} alt={news.title} className="news-hero" />
                ) : (
                    <div className="news-hero dots" />
                )}
            </div>
            <section className="home-container flex flex-col gap-8 pt-0 pb-8 md:pb-14 lg:flex-row lg:items-start lg:gap-14">
                <article className="news-single min-w-0 flex-1 px-2 md:px-0 lg:ml-auto">
                    {news.description && (
                        // Sanitized by the NewsTranslation create and update model hooks.
                        <div className="news-body" dangerouslySetInnerHTML={{ __html: news.description }} />
                    )}
                    {news.document && (
                        <a href={news.document} download className="news-chip mt-4 gap-2">
                            <i className="fa fa-download" aria-hidden="true" />
                            {t('news.download')}
                        </a>
                    )}
                    <div className="mt-6 flex flex-col gap-4 border-t border-ink-150 p-2 md:mt-8 md:flex-row md:flex-wrap md:items-center md:justify-between">
                        {news.tags.length > 0 && (
                            <div className="flex flex-wrap gap-2">
                                {news.tags.map((tag) => (
                                    <Link key={tag.slug} href={tag.href} className="news-chip text-xs">
                                        {HASH}
                                        {tag.title}
                                    </Link>
                                ))}
                            </div>
                        )}
                        <Sharer url={news.url} title={news.title} />
                    </div>
                </article>
                <aside className="news-latest">
                    <p className="eyebrow mb-1 tracking-[.1em] text-ink-600 md:mb-2">{t('news.latest')}</p>
                    {latest.map((post) => (
                        <Link key={post.href} href={post.href} className="news-latest__item group">
                            <CardImage src={post.image} className="news-latest__image" lazy />
                            <span className="flex flex-col gap-1.5">
                                <span className="news-meta">{post.date}</span>
                                <span className="text-[15px] leading-[1.3] font-semibold group-hover:text-accent">
                                    {post.title}
                                </span>
                            </span>
                        </Link>
                    ))}
                    <Link href={listUrl} className="btn-pill btn-pill-outline mt-2 w-full md:mt-3">
                        {t('news.allNews')}
                    </Link>
                </aside>
            </section>
        </main>
    );
}
