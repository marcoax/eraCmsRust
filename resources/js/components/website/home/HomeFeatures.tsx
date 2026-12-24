// eraCms PHP `components/website/home/about.blade.php` and `partials/call-to-action-banner.blade.php`.
import HomeButton, { type Button } from './HomeButton';

export interface Feature {
    title: string;
    subtitle: string | null;
    description: string | null;
    image: string | null;
    button: Button | null;
}

// The descriptions are sanitized by the ArticleTranslation create and update model hooks.

export function HomeAbout({ about }: { about: Feature }) {
    return (
        <section className="home-section">
            <div className="home-container grid gap-3 md:grid-cols-2 md:gap-4">
                {about.image ? (
                    <img
                        src={about.image}
                        alt={about.title}
                        loading="lazy"
                        className="dots h-[260px] w-full rounded-card object-cover md:h-full md:min-h-[480px] md:rounded-card-lg lg:aspect-4/3 lg:h-auto lg:min-h-0"
                    />
                ) : (
                    <span
                        aria-hidden="true"
                        className="dots block min-h-[260px] rounded-card md:min-h-[480px] md:rounded-card-lg"
                    />
                )}
                <div className="flex flex-col gap-4 rounded-card bg-surface-inverse px-5 py-7 text-surface-inverse-foreground md:gap-8 md:rounded-card-lg md:p-14">
                    {about.subtitle && <p className="eyebrow text-ink-300">{about.subtitle}</p>}
                    <div className="flex flex-col gap-4 md:gap-5">
                        <h2 className="home-title-sans">{about.title}</h2>
                        {about.description && (
                            <div
                                className="line-clamp-4 text-[15px] leading-relaxed text-ink-200 md:line-clamp-5 md:text-[17px]"
                                dangerouslySetInnerHTML={{ __html: about.description }}
                            />
                        )}
                    </div>
                    {about.button && (
                        <HomeButton button={about.button} className="btn-pill-light w-full md:w-auto md:self-start" />
                    )}
                </div>
            </div>
        </section>
    );
}

export function HomeBanner({ banner }: { banner: Feature }) {
    return (
        <section className="home-section">
            <div className="home-container">
                <div
                    className="dots-inverse relative overflow-hidden rounded-card bg-cover bg-center px-6 py-14 text-center text-white md:rounded-card-lg md:px-12 md:py-24"
                    style={banner.image ? { backgroundImage: `url(${JSON.stringify(banner.image)})` } : undefined}
                >
                    <div aria-hidden="true" className="absolute inset-0 bg-[#1b1b1b]/70" />
                    <div className="relative flex flex-col items-center gap-4 md:gap-5">
                        <div className="flex items-center gap-2.5">
                            <span className="dot-bullet size-2.5 md:size-3" />
                            {banner.subtitle && <span className="eyebrow text-ink-200">{banner.subtitle}</span>}
                        </div>
                        <h2 className="home-title-display-lg max-w-[820px]">{banner.title}</h2>
                        {banner.description && (
                            <div
                                className="max-w-[560px] text-[15px] text-ink-200 md:text-lg"
                                dangerouslySetInnerHTML={{ __html: banner.description }}
                            />
                        )}
                        {banner.button && (
                            <HomeButton
                                button={banner.button}
                                className="btn-pill-accent mt-3 w-full md:mt-4 md:w-auto"
                            />
                        )}
                    </div>
                </div>
            </div>
        </section>
    );
}
