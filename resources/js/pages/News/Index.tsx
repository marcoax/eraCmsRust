// eraCms PHP `website/news/index.blade.php`.
import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { FeaturedCard, GridCard, type NewsCard } from '../../components/website/NewsCards';
import Pagination, { type PageLink } from '../../components/website/Pagination';

const CRUMB_SEPARATOR = '/';

interface Props {
    homeUrl: string;
    title: string;
    listUrl: string;
    tag?: string;
    tags: { title: string; slug: string; href: string }[];
    featured?: NewsCard;
    posts: NewsCard[];
    pagination?: PageLink[];
}

export default function Index({ homeUrl, title, listUrl, tag, tags, featured, posts, pagination }: Props) {
    const { t } = useTranslation('website');
    const empty = !featured && posts.length === 0;

    return (
        <main className="bg-page">
            <section className="home-container flex flex-wrap items-end justify-between gap-6 pt-7 pb-5 md:pt-14 md:pb-10">
                <div>
                    <nav aria-label={t('article.breadcrumb')} className="news-breadcrumb mb-3.5 md:mb-5">
                        <Link href={homeUrl}>{t('article.home')}</Link>
                        <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                        {tag ? (
                            <>
                                <Link href={listUrl}>{title}</Link>
                                <span aria-hidden="true">{CRUMB_SEPARATOR}</span>
                                <span className="text-primary">{tag}</span>
                            </>
                        ) : (
                            <span className="text-primary">{title}</span>
                        )}
                    </nav>
                    <h1 className="home-title-hero">{title}</h1>
                </div>
                {tags.length > 0 && (
                    <nav aria-label={t('news.tags')} className="news-tag-filter">
                        <Link href={listUrl} aria-current={tag ? undefined : 'page'} className="news-chip">
                            {t('news.all')}
                        </Link>
                        {tags.map((item) => (
                            <Link
                                key={item.slug}
                                href={item.href}
                                aria-current={item.slug === tag ? 'page' : undefined}
                                className="news-chip"
                            >
                                {item.title}
                            </Link>
                        ))}
                    </nav>
                )}
            </section>
            <section className="home-container flex flex-col gap-3 pt-0 pb-8 md:gap-4 md:pb-14">
                {empty ? (
                    <>
                        <p>{t('news.empty')}</p>
                        {tag && (
                            <Link href={listUrl} className="news-chip self-start">
                                {t('news.allNews')}
                            </Link>
                        )}
                    </>
                ) : (
                    <>
                        {featured && <FeaturedCard post={featured} />}
                        <div className="grid grid-cols-1 gap-3 md:grid-cols-2 md:gap-4 lg:grid-cols-3">
                            {posts.map((post) => (
                                <GridCard key={post.href} post={post} />
                            ))}
                        </div>
                    </>
                )}
            </section>
            {pagination && <Pagination links={pagination} />}
        </main>
    );
}
