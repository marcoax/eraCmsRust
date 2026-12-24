// The cards of eraCms PHP `components/website/news/item.blade.php`.
import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

export interface NewsCard {
    href: string;
    title: string;
    date: string | null;
    tag: string | null;
    excerpt: string;
    image: string | null;
}

const META_SEPARATOR = ' · ';
const LAZY = 'lazy';
const DECORATIVE = '';

export const metaLine = (...parts: (string | null | undefined)[]) => parts.filter(Boolean).join(META_SEPARATOR);

export function CardImage({ src, className, lazy = false }: { src: string | null; className: string; lazy?: boolean }) {
    return src ? (
        <img className={className} loading={lazy ? LAZY : undefined} src={src} alt={DECORATIVE} />
    ) : (
        <span className={`${className} dots`} aria-hidden="true" />
    );
}

export function FeaturedCard({ post }: { post: NewsCard }) {
    const { t } = useTranslation('website');

    return (
        <Link href={post.href} className="news-card news-card-featured group">
            <CardImage src={post.image} className="news-card-featured__image" />
            <div className="flex flex-col gap-2.5 px-2 pb-2 md:gap-4 md:py-4 md:pr-6 md:pl-0">
                <span className="eyebrow tracking-[.1em] text-accent">{metaLine(t('news.featured'), post.date)}</span>
                <h2 className="news-card-featured__title">{post.title}</h2>
                <span className="news-card-featured__excerpt">{post.excerpt}</span>
                <span className="mt-2 hidden self-start md:block">
                    <span className="btn-pill btn-pill-outline">{t('news.readMore')}</span>
                </span>
            </div>
        </Link>
    );
}

export function GridCard({ post }: { post: NewsCard }) {
    return (
        <Link href={post.href} className="news-card group">
            <CardImage src={post.image} className="news-card__image" lazy />
            <div className="flex min-w-0 flex-col gap-2 md:gap-2.5 md:px-2 md:pb-2">
                <span className="news-meta">{metaLine(post.date, post.tag)}</span>
                <h2 className="news-card__title">{post.title}</h2>
                <span className="news-card__excerpt">{post.excerpt}</span>
            </div>
        </Link>
    );
}
