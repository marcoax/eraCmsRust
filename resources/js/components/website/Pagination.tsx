// The pages of eraCms PHP `website/partials/pagination.blade.php`.
import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

export interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

const ARROW = 'pagination-pill pagination-pill-arrow';

/** The first and last links of the framework paginator are the previous and next page. */
export default function Pagination({ links }: { links: PageLink[] }) {
    const { t } = useTranslation('website');
    const [previous, next] = [links[0], links[links.length - 1]];

    const arrow = (link: PageLink, rel: 'prev' | 'next', glyph: string, label: string) =>
        link.url ? (
            <Link href={link.url} rel={rel} className={ARROW} aria-label={label}>
                {glyph}
            </Link>
        ) : (
            <span className={`${ARROW} opacity-40`} aria-disabled="true" aria-label={label}>
                {glyph}
            </span>
        );

    return (
        <nav aria-label={t('paginator.label')} className="pagination-pills">
            {arrow(previous, 'prev', '←', t('paginator.previous'))}
            {links.slice(1, -1).map((link, index) => {
                if (link.active) {
                    return (
                        <span
                            key={index}
                            className="pagination-pill bg-surface-inverse text-surface-inverse-foreground"
                            aria-current="page"
                        >
                            {link.label}
                        </span>
                    );
                }
                return link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        className="pagination-pill"
                        aria-label={t('paginator.goTo', { page: link.label })}
                    >
                        {link.label}
                    </Link>
                ) : (
                    <span key={index} className="pagination-pill" aria-disabled="true">
                        {link.label}
                    </span>
                );
            })}
            {arrow(next, 'next', '→', t('paginator.next'))}
        </nav>
    );
}
