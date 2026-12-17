import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../../i18n/admin';
import PlaceholderContentDialog from './PlaceholderContentDialog';
import { generateItems } from './placeholderContent';

vi.mock('../xsrfToken', () => ({ xsrfToken: () => 'token' }));

afterEach(() => {
    vi.unstubAllGlobals();
});

test('each item waits for the preceding save and a failure stops the batch at the last success', async () => {
    let finish!: (response: Response) => void;
    const first = new Promise<Response>((resolve) => {
        finish = resolve;
    });
    const post = vi
        .fn()
        .mockReturnValueOnce(first)
        .mockResolvedValueOnce(Response.json({}, { status: 422 }));
    vi.stubGlobal('fetch', post);
    const progress = vi.fn();
    const batch = generateItems('/items', 'medium', 5, progress);
    expect(post).toHaveBeenCalledTimes(1);
    expect(progress).not.toHaveBeenCalled();
    finish(Response.json(42));
    expect(await batch).toBe('failed');
    expect(progress.mock.calls).toEqual([[1]]);
    expect(post).toHaveBeenCalledTimes(2);
});

test('an ended session stops the batch and reloads the page towards the login', async () => {
    const post = vi.fn().mockResolvedValue(Response.json({}, { status: 401 }));
    const reload = vi.fn();
    vi.stubGlobal('fetch', post);
    vi.stubGlobal('window', { addEventListener: vi.fn(), location: { reload } });
    const progress = vi.fn();
    await generateItems('/items', 'medium', 5, progress);
    expect(reload).toHaveBeenCalledTimes(1);
    expect(post).toHaveBeenCalledTimes(1);
    expect(progress).not.toHaveBeenCalled();
});

test('a successful batch reports each completed save and sends the selected size', async () => {
    const post = vi.fn().mockResolvedValue(Response.json(1));
    vi.stubGlobal('fetch', post);
    const progress = vi.fn();
    expect(await generateItems('/items', 'large', 5, progress)).toBeNull();
    expect(progress.mock.calls).toEqual([[1], [2], [3], [4], [5]]);
    expect(post.mock.calls[0][1].body.get('size')).toBe('large');
});

test('the Italian dialog offers the PHP labels and defaults to five medium items', () => {
    const i18n = createAdminI18n('it');
    const dialog = createElement(PlaceholderContentDialog, {
        url: '/items',
        icon: 'fa-paragraph',
        label: i18n.t('admin:placeholderContent.open'),
        disabled: false,
        onGenerated: vi.fn(),
    });
    const markup = renderToStaticMarkup(createElement(I18nextProvider, { i18n }, dialog));
    expect(markup).toContain('Genera dummy item');
    expect(markup).toContain('Lunghezza del testo');
    expect(markup).toMatch(/<option[^>]*selected[^>]*>5<\/option>/);
    expect(markup).toMatch(/<option[^>]*selected[^>]*>Media<\/option>/);
    expect(i18n.t('admin:placeholderContent.progress', { done: 2, total: 5 })).toBe('Generati 2 di 5');
});
