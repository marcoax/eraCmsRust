// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it } from 'vite-plus/test';
import { createWebsiteI18n } from '../../i18n/website';
import ArticleMedia from './ArticleMedia';

const TITLE = 'About';
const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);
const slides = [
    { src: '/one.jpg', alt: 'One' },
    { src: '/two.jpg', alt: 'Two' },
];

function render(props: Omit<Parameters<typeof ArticleMedia>[0], 'title'>) {
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createWebsiteI18n('en', 'en')}>
                <ArticleMedia title={TITLE} {...props} />
            </I18nextProvider>,
        ),
    );
}

const shown = () => [...container.querySelectorAll('img, iframe')].map((element) => element.getAttribute('src'));

it('shows one media: the video, otherwise the carousel, otherwise the image', () => {
    render({ video: 'abc', carousel: slides, image: '/own.jpg' });
    expect(shown()).toEqual(['https://www.youtube-nocookie.com/embed/abc?rel=0']);
    render({ carousel: slides, image: '/own.jpg' });
    expect(shown()).toEqual(['/one.jpg']);
    render({ image: '/own.jpg' });
    expect(shown()).toEqual(['/own.jpg']);
    render({});
    expect(container.innerHTML).toBe('');
});

it('steps through the slides with its buttons and the arrow keys, round both ends', () => {
    render({ carousel: slides });
    const click = (label: string) =>
        flushSync(() => container.querySelector<HTMLButtonElement>(`[aria-label="${label}"]`)?.click());
    const press = (key: string) =>
        flushSync(() =>
            container
                .querySelector('[role="group"]')
                ?.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true })),
        );

    click('Next image');
    expect(shown()).toEqual(['/two.jpg']);
    press('ArrowRight');
    expect(shown()).toEqual(['/one.jpg']);
    press('ArrowLeft');
    expect(shown()).toEqual(['/two.jpg']);
    click('Previous image');
    expect(shown()).toEqual(['/one.jpg']);
});
