// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, beforeAll, expect, it, vi } from 'vite-plus/test';
import { createWebsiteI18n } from '../../i18n/website';
import NewsletterForm from './NewsletterForm';

const inertia = vi.hoisted(() => ({
    flash: {} as Record<string, unknown>,
    errors: {} as Record<string, string>,
    post: vi.fn(),
}));

vi.mock('@inertiajs/react', async () => {
    const { useState } = await import('react');
    return {
        usePage: () => ({ flash: inertia.flash, props: { websiteLocale: 'en' } }),
        useForm: (initial: Record<string, unknown>) => {
            const [data, setAll] = useState(initial);
            return {
                data,
                errors: inertia.errors,
                processing: false,
                setData: (key: string, value: unknown) => setAll((current) => ({ ...current, [key]: value })),
                transform: () => {},
                post: inertia.post,
            };
        },
    };
});

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);
let rendered = 0;

function render(privacyUrl?: string) {
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createWebsiteI18n('en', 'en')}>
                <NewsletterForm key={++rendered} action="/en/api/newsletter" privacyUrl={privacyUrl} />
            </I18nextProvider>,
        ),
    );
}

// jsdom has <dialog> without its modal methods.
beforeAll(() => {
    HTMLDialogElement.prototype.showModal = function () {
        this.open = true;
    };
    HTMLDialogElement.prototype.close = function () {
        this.open = false;
        this.dispatchEvent(new Event('close'));
    };
});

afterEach(() => {
    inertia.flash = {};
    inertia.errors = {};
    inertia.post.mockClear();
});

it('labels and requires both fields, and posts into its own error bag without a captcha script', async () => {
    render();

    const fields = [...container.querySelectorAll('input')];
    expect(fields.every((field) => field.required && container.querySelector(`label[for="${field.id}"]`))).toBe(true);
    expect(container.querySelector('a')).toBeNull();
    expect(document.querySelector('script')).toBeNull();

    container.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
    await vi.waitFor(() =>
        expect(inertia.post).toHaveBeenCalledWith('/en/api/newsletter', {
            preserveScroll: true,
            errorBag: 'newsletter',
        }),
    );
});

it('links the privacy page when it has an address', () => {
    render('/en/privacy');

    expect(container.querySelector('label a')?.getAttribute('href')).toBe('/en/privacy');
});

it('ties a field error to its field and opens the form error in a dialog', () => {
    inertia.errors = { email: 'Taken', form: 'Try again' };
    render();

    const email = container.querySelector<HTMLInputElement>('#newsletter-email')!;
    expect(container.querySelector(`#${email.getAttribute('aria-describedby')}`)?.textContent).toBe('Taken');
    expect(container.querySelector('dialog[open] p')?.textContent).toBe('Try again');
});

it('confirms a subscription in a dialog that closes', () => {
    render();
    expect(container.querySelector('dialog')).toBeNull();

    inertia.flash = { newsletterSubscribed: true };
    render();
    expect(container.querySelector('dialog[open] p')?.textContent).toContain('thanks for signing up');

    flushSync(() => container.querySelector<HTMLButtonElement>('dialog button')!.click());
    expect(container.querySelector('dialog')).toBeNull();
});
