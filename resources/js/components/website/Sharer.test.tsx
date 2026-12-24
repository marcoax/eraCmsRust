// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, expect, it, vi } from 'vite-plus/test';
import { createWebsiteI18n } from '../../i18n/website';
import Sharer from './Sharer';

const URL = 'https://example.com/news/launch';
const TITLE = 'Big launch';
const COPY = 'button[title="Copy link"]';

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);

function render(key: string) {
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createWebsiteI18n('en', 'en')}>
                <Sharer key={key} url={URL} title={TITLE} />
            </I18nextProvider>,
        ),
    );
}

const status = () => container.querySelector('[role="status"]')?.textContent;
const click = () => container.querySelector<HTMLButtonElement>(COPY)?.click();

afterEach(() => {
    vi.unstubAllGlobals();
});

it('copies the address of the page and says so', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
    render('copy');
    expect(status()).toBe('');

    click();

    expect(writeText).toHaveBeenCalledWith(URL);
    await vi.waitFor(() => expect(status()).toBe('Link copied'));
});

it('says when the browser cannot copy', async () => {
    vi.stubGlobal('navigator', {});
    render('unavailable');

    click();

    await vi.waitFor(() => expect(status()).toBe('Copying is not available in this browser'));
});
