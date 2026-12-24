// @vitest-environment jsdom
import { flushSync } from 'react-dom';
import { createRoot } from 'react-dom/client';
import { I18nextProvider } from 'react-i18next';
import { afterEach, expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import ImpersonationBanner from './ImpersonationBanner';

const inertia = vi.hoisted(() => ({ post: vi.fn(), props: {} as Record<string, unknown> }));

vi.mock('@inertiajs/react', () => ({
    router: { post: inertia.post },
    usePage: () => ({ props: inertia.props }),
}));

const container = document.body.appendChild(document.createElement('div'));
const root = createRoot(container);

afterEach(() => inertia.post.mockReset());

function render() {
    flushSync(() =>
        root.render(
            <I18nextProvider i18n={createAdminI18n('it')}>
                <ImpersonationBanner />
            </I18nextProvider>,
        ),
    );
}

it('renders nothing outside an impersonation', () => {
    inertia.props = {};
    render();
    expect(container.textContent).toBe('');
});

it('names the impersonated Admin User and stops with a submission', () => {
    inertia.props = { impersonation: { name: 'Grace Hopper', stopUrl: '/admin-era/impersonate/stop' } };
    render();

    expect(container.textContent).toContain('Stai navigando come Grace Hopper');
    const button = container.querySelector('button')!;
    expect(button.textContent).toBe('Torna alla tua identità');
    flushSync(() => button.click());
    expect(inertia.post).toHaveBeenCalledWith('/admin-era/impersonate/stop');
});
