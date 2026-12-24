// @vitest-environment jsdom
import type { ReactNode } from 'react';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeEach, expect, it, vi } from 'vite-plus/test';
import { createWebsiteI18n } from '../i18n/website';
import Home from './Home';

vi.mock('@inertiajs/react', () => ({
    Link: ({ children, ...props }: { children: ReactNode }) => <a {...props}>{children}</a>,
    usePage: () => ({ url: '/en/', props: {} }),
}));

Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

let container: HTMLDivElement;
let root: Root;
let reducedMotion = false;

beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal('matchMedia', () => ({
        matches: reducedMotion,
        addEventListener: () => {},
        removeEventListener: () => {},
    }));
    container = document.body.appendChild(document.createElement('div'));
    root = createRoot(container);
});

afterEach(() => {
    act(() => root.unmount());
    container.remove();
    reducedMotion = false;
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

const slide = (id: number) => ({
    id,
    title: `Slide ${id}`,
    description: null,
    image: `/slide-${id}.jpg`,
    button: { href: `/en/page-${id}`, label: `Open ${id}` },
});

function render(props: Partial<Parameters<typeof Home>[0]>) {
    act(() =>
        root.render(
            <I18nextProvider i18n={createWebsiteI18n('en', 'en')}>
                <Home article={{ title: 'Welcome' }} {...props} />
            </I18nextProvider>,
        ),
    );
}

const slider = (type: 'ken-burns' | 'swiper', count = 3) => ({
    type,
    slides: Array.from({ length: count }, (_, index) => slide(index + 1)),
});
const shown = () => container.querySelector('[aria-roledescription="slide"]:not([inert]) h1')?.textContent;
const button = (label: string) => container.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
const click = (label: string) => act(() => button(label)!.click());
const wait = (milliseconds: number) =>
    act(() => {
        vi.advanceTimersByTime(milliseconds);
    });
const press = (key: string) =>
    act(() => {
        button('Next slide')!.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
    });

it('draws only the introduction without the other parts', () => {
    render({});

    expect(container.querySelectorAll('section')).toHaveLength(1);
    expect(container.querySelector('h1')?.textContent).toBe('Welcome');
});

it.each(['ken-burns', 'swiper'] as const)('moves the %s slider with its buttons and the arrow keys', (type) => {
    render({ slider: slider(type) });
    expect(shown()).toBe('Slide 1');

    click('Previous slide');
    expect(shown()).toBe('Slide 3');
    click('Next slide');
    expect(shown()).toBe('Slide 1');
    press('ArrowRight');
    expect(shown()).toBe('Slide 2');
    press('ArrowLeft');
    expect(shown()).toBe('Slide 1');
});

it('advances Ken Burns until it is paused', () => {
    render({ slider: slider('ken-burns') });

    wait(7000);
    expect(shown()).toBe('Slide 2');
    click('Pause the slides');
    wait(30000);
    expect(shown()).toBe('Slide 2');
    click('Play the slides');
    wait(7000);
    expect(shown()).toBe('Slide 3');
});

it('never advances the Swiper slider by itself', () => {
    render({ slider: slider('swiper') });

    wait(30000);

    expect(shown()).toBe('Slide 1');
    expect(button('Pause the slides')).toBeNull();
});

it('neither advances nor zooms with reduced motion', () => {
    reducedMotion = true;
    render({ slider: slider('ken-burns') });

    wait(30000);

    expect(shown()).toBe('Slide 1');
    expect(container.querySelector('.ken-burns-background')).toBeNull();
    expect(button('Pause the slides')).toBeNull();
});

it.each(['ken-burns', 'swiper'] as const)('gives a single %s slide no counter or controls', (type) => {
    render({ slider: slider(type, 1) });

    expect(container.querySelectorAll('button')).toHaveLength(0);
    expect(container.textContent).not.toContain('01 — 01');
});

it('links every slide to the video when there is one', () => {
    render({ slider: { ...slider('swiper', 2), videoUrl: '/media/video/intro.mp4' } });

    const videos = container.querySelectorAll('a[href="/media/video/intro.mp4"][target="_blank"]');
    expect(videos).toHaveLength(2);
});

it('shows the final value of a metric at once with reduced motion', () => {
    reducedMotion = true;
    vi.stubGlobal('IntersectionObserver', class {});
    render({ metrics: [{ id: 1, value: 250, unit: '+', title: 'Sites' }] });

    expect(container.querySelector('.counter-number [aria-hidden]')?.textContent).toBe('250+');
});

it('labels a button without its own label with the shared one', () => {
    const feature = { title: 'About', subtitle: null, description: null, image: null };
    render({ about: { ...feature, button: { href: '/en/company', label: null } } });

    expect(container.querySelector('a[href="/en/company"]')?.textContent).toBe('Continue');
});
