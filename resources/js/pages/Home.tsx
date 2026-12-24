// eraCms PHP `website/home.blade.php`, with the latest News in place of its content blocks and product carousel.
import { useTranslation } from 'react-i18next';
import { HomeAbout, HomeBanner, type Feature } from '../components/website/home/HomeFeatures';
import HomeMetrics, { type Metric } from '../components/website/home/HomeMetrics';
import HomeSlider, { type Slider } from '../components/website/home/HomeSlider';
import { GridCard, type NewsCard } from '../components/website/NewsCards';

interface Props {
    article: {
        title: string;
        subtitle?: string;
        description?: string;
    };
    slider?: Slider;
    metrics?: Metric[];
    about?: Feature;
    news?: NewsCard[];
    banner?: Feature;
}

const bracketed = (text: string) => `[ ${text} ]`;

export default function Home({ article, slider, metrics, about, news, banner }: Props) {
    const { t } = useTranslation('website');
    const Title = slider ? 'h2' : 'h1';

    return (
        <main aria-label={t('home.landmark')} className="bg-page">
            {slider && <HomeSlider {...slider} />}
            <section className="home-section mx-auto max-w-[880px] px-6 py-16 text-center lg:pt-22 lg:pb-18">
                <div className="flex flex-col items-center gap-3.5 md:gap-5">
                    {article.subtitle && (
                        <p className="eyebrow text-accent md:text-[13px]">{bracketed(article.subtitle)}</p>
                    )}
                    <Title className="home-title-display">{article.title}</Title>
                    {article.description && (
                        // Sanitized by the ArticleTranslation create and update model hooks, so it is printed as it is: writes that skip them, such as bulk inserts, are not.
                        <div
                            className="article-body max-w-[680px] text-base leading-relaxed text-ink-750 md:text-[19px]"
                            dangerouslySetInnerHTML={{ __html: article.description }}
                        />
                    )}
                </div>
            </section>
            {metrics && <HomeMetrics metrics={metrics} />}
            {about && <HomeAbout about={about} />}
            {news && (
                <section className="home-section">
                    <div className="home-container grid grid-cols-1 gap-3 md:grid-cols-2 md:gap-4 lg:grid-cols-3">
                        {news.map((post) => (
                            <GridCard key={post.href} post={post} />
                        ))}
                    </div>
                </section>
            )}
            {banner && <HomeBanner banner={banner} />}
        </main>
    );
}
