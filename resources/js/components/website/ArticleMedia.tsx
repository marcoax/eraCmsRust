// eraCms PHP `components/website/partials/page-media-block.blade.php` and `media/carousel.blade.php`.
import { useState, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';

export interface Slide {
    src: string;
    alt: string;
}

/** Steps through `length` items, round both ends, with buttons or the arrow keys. */
export function useSlides(length: number, start = 0) {
    const [index, setIndex] = useState(start);
    const step = (by: number) => setIndex((current) => (current + by + length) % length);
    const onKeyDown = (event: KeyboardEvent) => {
        const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
        if (by) {
            event.preventDefault();
            step(by);
        }
    };

    return { index: index % length, setIndex, step, onKeyDown };
}

export function SlideButtons({ step }: { step: (by: number) => void }) {
    const { t } = useTranslation('website');

    return (
        <>
            <button
                type="button"
                className="slide-button left-3"
                aria-label={t('article.previous')}
                onClick={() => step(-1)}
            >
                <i className="fa-solid fa-chevron-left" aria-hidden="true" />
            </button>
            <button
                type="button"
                className="slide-button right-3"
                aria-label={t('article.next')}
                onClick={() => step(1)}
            >
                <i className="fa-solid fa-chevron-right" aria-hidden="true" />
            </button>
        </>
    );
}

function Carousel({ slides }: { slides: Slide[] }) {
    const { t } = useTranslation('website');
    const { index, step, onKeyDown } = useSlides(slides.length);
    const slide = slides[index];

    return (
        <div className="relative" role="group" aria-roledescription="carousel" tabIndex={0} onKeyDown={onKeyDown}>
            <img src={slide.src} alt={slide.alt} />
            {slides.length > 1 && (
                <>
                    <SlideButtons step={step} />
                    <p className="sr-only" aria-live="polite">
                        {t('article.slide', { number: index + 1, total: slides.length })}
                    </p>
                </>
            )}
        </div>
    );
}

interface Props {
    title: string;
    video?: string;
    carousel?: Slide[];
    image?: string;
}

/** One media alone: the video, otherwise the carousel, otherwise the image. */
export default function ArticleMedia({ title, video, carousel, image }: Props) {
    const { t } = useTranslation('website');

    if (!video && !carousel && !image) {
        return null;
    }

    return (
        <div className="page-article__media">
            {video ? (
                <iframe
                    className="aspect-video w-full"
                    src={`https://www.youtube-nocookie.com/embed/${encodeURIComponent(video)}?rel=0`}
                    title={`${t('article.video')}: ${title}`}
                    allowFullScreen
                />
            ) : carousel ? (
                <Carousel slides={carousel} />
            ) : (
                <img src={image} alt={title} />
            )}
        </div>
    );
}
