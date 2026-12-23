// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { expect, it, vi } from 'vite-plus/test';
import type { ReactNode } from 'react';
import { createAdminI18n } from '../../i18n/admin';
import Login from './Login';

const posted = vi.hoisted(() => vi.fn());

vi.mock('@inertiajs/react', async () => {
    const { useState } = await import('react');
    return {
        useForm: (initial: Record<string, unknown>) => {
            const [data, setData] = useState(initial);
            return {
                data,
                errors: {},
                processing: false,
                setData: (key: string, value: unknown) => setData((current) => ({ ...current, [key]: value })),
                post: () => posted(data),
                reset: vi.fn(),
            };
        },
        usePage: () => ({ url: '/admin-era/login' }),
        Link: ({ children }: { children?: ReactNode }) => children,
    };
});

vi.mock('../../layouts/AdminLayout', () => ({ default: () => null }));

it('submits "Remember me" unchecked by default and checked on request', () => {
    const container = document.createElement('div');
    document.body.append(container);
    const root = createRoot(container);
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createAdminI18n('en')}>
                <Login year={2026} retryAfter={null} />
            </I18nextProvider>,
        ),
    );
    const form = container.querySelector('form')!;
    const submit = () => flushSync(() => form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));

    submit();
    expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ remember: false }));

    flushSync(() => container.querySelector<HTMLInputElement>('#remember')!.click());
    submit();
    expect(posted).toHaveBeenLastCalledWith(expect.objectContaining({ remember: true }));

    flushSync(() => root.unmount());
    container.remove();
});
