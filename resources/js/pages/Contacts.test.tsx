// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, expect, it, vi } from 'vite-plus/test';
import { createWebsiteI18n } from '../i18n/website';
import Contacts from './Contacts';

const inertia = vi.hoisted(() => ({
    flash: {} as Record<string, unknown>,
    errors: {} as Record<string, string>,
    post: vi.fn(),
}));

vi.mock('@inertiajs/react', async () => {
    const { useState } = await import('react');
    return {
        usePage: () => ({ flash: inertia.flash, props: { name: 'My site', websiteLocale: 'en', footer: {} } }),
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
const TITLE = 'Contacts';

function render(props: Partial<Parameters<typeof Contacts>[0]> = {}) {
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createWebsiteI18n('en', 'en')}>
                <Contacts key={++rendered} title={TITLE} company={{}} form={{ action: '/en/contacts' }} {...props} />
            </I18nextProvider>,
        ),
    );
}

afterEach(() => {
    inertia.flash = {};
    inertia.errors = {};
    inertia.post.mockClear();
});

it('draws neither a map nor a script for one without a position', () => {
    render();

    expect(container.querySelector('#map')).toBeNull();
    expect(document.querySelector('script')).toBeNull();
    expect(container.querySelector('dl')).toBeNull();
});

it('labels every field, requires all but the company and posts to the page', async () => {
    render();

    const fields = [...container.querySelectorAll<HTMLInputElement>('input, textarea')];
    expect(fields.every((field) => container.querySelector(`label[for="${field.id}"]`))).toBe(true);
    expect(fields.filter((field) => !field.required).map((field) => field.name)).toEqual(['company']);

    container.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
    await vi.waitFor(() => expect(inertia.post).toHaveBeenCalledWith('/en/contacts', { preserveScroll: true }));
});

it('ties each error to its field and announces them all', () => {
    inertia.errors = { email: 'Bad address', form: 'Try again' };
    render();

    const email = container.querySelector<HTMLInputElement>('#contact-email')!;
    expect(email.getAttribute('aria-invalid')).toBe('true');
    expect(container.querySelector(`#${email.getAttribute('aria-describedby')}`)?.textContent).toBe('Bad address');
    expect(container.querySelector('[role="alert"]')?.textContent).toContain('Try again');
});

it('shows the confirmation in a live region in place of the form', () => {
    inertia.flash = { contactSent: true };
    render();

    expect(container.querySelector('form')).toBeNull();
    expect(container.querySelector('[role="status"]')?.textContent).toContain('Thanks for your request');
});

it('shows the text of the Article in place of the form when there is none', () => {
    render({ form: undefined, description: '<p>Write to us</p>' });

    expect(container.querySelector('form')).toBeNull();
    expect(container.querySelector('.article-body')?.textContent).toBe('Write to us');
});
