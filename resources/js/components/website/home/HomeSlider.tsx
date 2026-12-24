// The sliders of eraCms PHP `components/website/slider/`, without Swiper and GSAP.
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import HomeButton, { type Button } from './HomeButton';
import { useReducedMotion } from './useReducedMotion';

export interface Slider {
    type: 'ken-burns' | 'swiper';
    slides: {
        id: number;
        title: string;
        description: string | null;
        image: string | null;
        button: Button | null;
    }[];
    videoUrl?: string;
}

/** Ken Burns holds a slide for 5 seconds after its 2 second transition. */
const AUTOPLAY_DELAY = 7000;
const SWIPE_DISTANCE = 50;
const TEXT_SHADE = 'absolute inset-0 bg-linear-to-t from-black/70 via-black/20 to-transparent';
/** Keeps the bar, transparent over the slider, readable. */
const BAR_SHADE = 'absolute inset-x-0 top-0 h-[140px] bg-linear-to-b from-black/40 to-transparent';

const twoDigits = (number: number) => String(number).padStart(2, '0');
const slideCounter = (index: number, count: number) => `${twoDigits(index + 1)} — ${twoDigits(count)}`;

export default function HomeSlider({ type, slides, videoUrl }: Slider) {
    const { t } = useTranslation('website');
    const reducedMotion = useReducedMotion();
    const [current, setCurrent] = useState(0);
    const [isPaused, setPaused] = useState(false);
    const [hasFocus, setFocus] = useState(false);
    const pointerStart = useRef<number>(null);

    const isKenBurns = type === 'ken-burns';
    const several = slides.length > 1;
    const active = current % slides.length;
    const autoplays = isKenBurns && several && !reducedMotion && !isPaused && !hasFocus;

    const move = (step: number) => setCurrent((active + step + slides.length) % slides.length);

    useEffect(() => {
        if (!autoplays) return;
        const timer = setTimeout(() => setCurrent((active + 1) % slides.length), AUTOPLAY_DELAY);
        return () => clearTimeout(timer);
    }, [autoplays, active, slides.length]);

    function onKeyDown(event: KeyboardEvent) {
        if (!several || (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight')) return;
        event.preventDefault();
        move(event.key === 'ArrowLeft' ? -1 : 1);
    }

    function onPointerUp(event: PointerEvent) {
        if (pointerStart.current === null || !several) return;
        const distance = event.clientX - pointerStart.current;
        pointerStart.current = null;
        if (Math.abs(distance) > SWIPE_DISTANCE) move(distance > 0 ? -1 : 1);
    }

    const video = videoUrl && (
        <a href={videoUrl} target="_blank" rel="noopener" className="btn-pill btn-pill-outline-light w-full md:w-auto">
            {t('home.watchVideo')}
        </a>
    );

    return (
        <div className="home-container pt-1 md:pt-2">
            <section
                aria-roledescription="carousel"
                aria-label={t('home.slider')}
                onKeyDown={onKeyDown}
                onPointerDown={(event) => (pointerStart.current = event.clientX)}
                onPointerUp={onPointerUp}
                className="dots-inverse relative isolate h-[560px] touch-pan-y overflow-hidden rounded-card text-white md:h-[620px] md:rounded-card-lg"
            >
                {isKenBurns && (
                    <>
                        <div
                            aria-hidden="true"
                            className={`absolute inset-0 ${reducedMotion ? '' : 'ken-burns-background'}`}
                            style={{ animationPlayState: isPaused ? 'paused' : 'running' }}
                        >
                            {slides.map(
                                (slide, index) =>
                                    slide.image && (
                                        <img
                                            key={slide.id}
                                            src={slide.image}
                                            alt={''}
                                            className={`absolute inset-0 size-full object-cover ${reducedMotion ? '' : 'transition-opacity duration-2000 ease-linear'} ${index === active ? 'opacity-100' : 'opacity-0'}`}
                                        />
                                    ),
                            )}
                        </div>
                        <div aria-hidden="true" className={TEXT_SHADE} />
                        <div aria-hidden="true" className={BAR_SHADE} />
                    </>
                )}
                <div
                    onFocus={() => setFocus(true)}
                    onBlur={() => setFocus(false)}
                    className={`absolute inset-0 ${isKenBurns || reducedMotion ? '' : 'transition-transform duration-300'}`}
                    style={isKenBurns ? undefined : { transform: `translateX(-${active * 100}%)` }}
                >
                    {slides.map((slide, index) => (
                        <div
                            key={slide.id}
                            aria-roledescription="slide"
                            inert={index !== active}
                            className="absolute inset-y-0 flex w-full flex-col justify-end p-6 md:p-12"
                            style={{ left: isKenBurns ? 0 : `${index * 100}%` }}
                        >
                            {!isKenBurns && (
                                <>
                                    {slide.image && (
                                        <img
                                            src={slide.image}
                                            alt={''}
                                            className="absolute inset-0 size-full object-cover"
                                        />
                                    )}
                                    <div aria-hidden="true" className={TEXT_SHADE} />
                                    <div aria-hidden="true" className={BAR_SHADE} />
                                </>
                            )}
                            <div
                                className={`relative flex max-w-[900px] flex-col items-start gap-2.5 md:gap-3 ${isKenBurns && !reducedMotion ? 'transition-[opacity,filter,transform] duration-2000' : ''} ${isKenBurns && index !== active ? 'scale-125 opacity-0 blur-xs' : ''}`}
                            >
                                {isKenBurns && several && (
                                    <p className="eyebrow text-ink-200">{slideCounter(index, slides.length)}</p>
                                )}
                                {slide.description && (
                                    <div className="flex items-center gap-2.5 font-mono text-xs tracking-[.08em] uppercase md:text-sm">
                                        <span className="dot-bullet" />
                                        {/* Sanitized by the HpSliderTranslation create and update model hooks. */}
                                        <div dangerouslySetInnerHTML={{ __html: slide.description }} />
                                    </div>
                                )}
                                <h1 className="home-title-hero">{slide.title}</h1>
                                {(slide.button || videoUrl) && (
                                    <div className="mt-3.5 flex w-full flex-col gap-3 md:mt-5 md:w-auto md:flex-row">
                                        {slide.button && (
                                            <HomeButton
                                                button={slide.button}
                                                className="btn-pill-light w-full md:w-auto"
                                            />
                                        )}
                                        {video}
                                    </div>
                                )}
                            </div>
                        </div>
                    ))}
                </div>
                {several && (
                    <>
                        {!isKenBurns && (
                            <p className="eyebrow pointer-events-none absolute top-20 right-6 text-ink-200 md:top-24 md:right-12">
                                {slideCounter(active, slides.length)}
                            </p>
                        )}
                        <div
                            className={
                                isKenBurns
                                    ? 'absolute top-20 right-6 flex gap-2 md:top-24 md:right-12'
                                    : // Phones swipe, as in PHP: there the arrows appear only when the keyboard reaches them.
                                      'absolute inset-x-3 top-1/2 flex -translate-y-1/2 justify-between max-md:not-focus-within:sr-only'
                            }
                        >
                            <Control label={t('home.previousSlide')} glyph="‹" onClick={() => move(-1)} />
                            {isKenBurns && !reducedMotion && (
                                <Control
                                    label={t(isPaused ? 'home.play' : 'home.pause')}
                                    glyph={isPaused ? '▶' : '❚❚'}
                                    onClick={() => setPaused(!isPaused)}
                                />
                            )}
                            <Control label={t('home.nextSlide')} glyph="›" onClick={() => move(1)} />
                        </div>
                    </>
                )}
            </section>
        </div>
    );
}

function Control({ label, glyph, onClick }: { label: string; glyph: string; onClick: () => void }) {
    return (
        <button type="button" aria-label={label} onClick={onClick} className="hero-control">
            <span aria-hidden="true">{glyph}</span>
        </button>
    );
}
