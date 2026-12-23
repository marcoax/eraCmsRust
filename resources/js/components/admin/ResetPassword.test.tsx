// @vitest-environment jsdom
import { renderToStaticMarkup } from 'react-dom/server';
import { I18nextProvider } from 'react-i18next';
import { expect, it, vi } from 'vite-plus/test';
import { createAdminI18n } from '../../i18n/admin';
import ResetPassword from '../../pages/Admin/ResetPassword';

vi.mock('@inertiajs/react', () => ({
    Link: 'a',
    usePage: () => ({ url: '/admin-era/password/reset/example' }),
    useForm: (data: unknown) => ({ data, errors: {} }),
}));

it('requires both password fields before submitting the Italian reset form', () => {
    const page = document.createElement('div');
    page.innerHTML = renderToStaticMarkup(
        <I18nextProvider i18n={createAdminI18n('it')}>
            <ResetPassword token="example" email="ada@example.com" passwordMinLength={10} year={2026} />
        </I18nextProvider>,
    );
    expect(page.querySelector('a')?.textContent).toBe('Torna al login');
    for (const name of ['password', 'password_confirmation']) {
        const input = page.querySelector<HTMLInputElement>(`input[name="${name}"]`)!;
        expect(input.validity.valueMissing).toBe(true);
        input.value = 'An0ther!Passw0rd';
    }
    expect(page.querySelector('form')?.checkValidity()).toBe(true);
});
