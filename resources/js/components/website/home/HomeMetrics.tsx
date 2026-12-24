// eraCms PHP `components/website/widgets/metrics.blade.php`.
import { useEffect, useRef, useState } from 'react';
import { useReducedMotion } from './useReducedMotion';

export interface Metric {
    id: number;
    value: number;
    unit: string | null;
    title: string;
}

const DURATION = 2000;

export default function HomeMetrics({ metrics }: { metrics: Metric[] }) {
    return (
        <section className="home-section">
            <div className="home-container grid grid-cols-2 gap-3 md:gap-4 lg:grid-cols-4">
                {metrics.map((metric, index) => (
                    <div
                        key={metric.id}
                        className="flex flex-col justify-between gap-6 rounded-[20px] bg-surface p-5 md:min-h-[220px] md:gap-10 md:rounded-card md:p-8"
                    >
                        <span className="font-mono text-xs text-ink-600 md:text-[13px]">
                            {String(index + 1).padStart(2, '0')}
                        </span>
                        <div className="flex flex-col gap-1.5 md:gap-2">
                            <Counter value={metric.value} unit={metric.unit ?? ''} />
                            <div className="counter-title">{metric.title}</div>
                        </div>
                    </div>
                ))}
            </div>
        </section>
    );
}

/** Counts up each time it comes into view from below, as eraCms PHP does after scrolling back above it. */
function Counter({ value, unit }: { value: number; unit: string }) {
    const reducedMotion = useReducedMotion();
    const element = useRef<HTMLDivElement>(null);
    const [counted, setCounted] = useState<number>();
    const animates = !reducedMotion && typeof IntersectionObserver !== 'undefined';

    useEffect(() => {
        if (!animates || !element.current) return;
        let frame = 0;
        let isShown = false;
        setCounted(0);

        const observer = new IntersectionObserver(([entry]) => {
            if (entry.isIntersecting && !isShown) {
                isShown = true;
                const start = performance.now();
                const step = (now: number) => {
                    const progress = Math.min(Math.max((now - start) / DURATION, 0), 1);
                    const eased = 0.5 - Math.cos(progress * Math.PI) / 2;
                    setCounted(progress < 1 ? Math.floor(value * eased) : undefined);
                    if (progress < 1) frame = requestAnimationFrame(step);
                };
                frame = requestAnimationFrame(step);
            } else if (!entry.isIntersecting && entry.boundingClientRect.top > 0 && isShown) {
                isShown = false;
                cancelAnimationFrame(frame);
                setCounted(0);
            }
        });
        observer.observe(element.current);

        return () => {
            observer.disconnect();
            cancelAnimationFrame(frame);
        };
    }, [animates, value]);

    const final = `${value}${unit}`;

    return (
        <div ref={element} className="counter-number">
            <span className="sr-only">{final}</span>
            <span aria-hidden="true">{animates && counted !== undefined ? counted : final}</span>
        </div>
    );
}
