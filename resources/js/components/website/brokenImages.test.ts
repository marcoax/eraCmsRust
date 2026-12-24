// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vite-plus/test';
import { PLACEHOLDER_IMAGE, replaceBrokenImages } from './brokenImages';

afterEach(() => {
    document.body.innerHTML = '';
    vi.restoreAllMocks();
});

function image(selector = 'img') {
    return document.querySelector<HTMLImageElement>(selector)!;
}

it('shows the placeholder when an image inside a text fails to load', () => {
    const stop = replaceBrokenImages(document);
    document.body.innerHTML =
        '<article><picture><source srcset="/gone.avif"><img src="/gone.jpg" srcset="/gone-2x.jpg 2x"></picture></article>';
    image().dispatchEvent(new Event('error'));

    expect(image().getAttribute('src')).toBe(PLACEHOLDER_IMAGE);
    expect(image().hasAttribute('srcset')).toBe(false);
    expect(document.querySelector('source')).toBeNull();
    stop();
});

it('replaces the images that failed before it started, and leaves the others', () => {
    document.body.innerHTML = '<img id="broken" src="/gone.jpg"><img id="loaded" src="/there.jpg">';
    for (const [selector, width] of [
        ['#broken', 0],
        ['#loaded', 40],
    ] as const) {
        vi.spyOn(image(selector), 'complete', 'get').mockReturnValue(true);
        vi.spyOn(image(selector), 'naturalWidth', 'get').mockReturnValue(width);
    }
    replaceBrokenImages(document)();

    expect(image('#broken').getAttribute('src')).toBe(PLACEHOLDER_IMAGE);
    expect(image('#loaded').getAttribute('src')).toBe('/there.jpg');
});

it('does not ask again for a placeholder that is missing too', () => {
    const stop = replaceBrokenImages(document);
    document.body.innerHTML = `<img src="${PLACEHOLDER_IMAGE}">`;
    const src = vi.spyOn(image(), 'src', 'set');
    image().dispatchEvent(new Event('error'));

    expect(src).not.toHaveBeenCalled();
    stop();
});
