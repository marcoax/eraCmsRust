// Port of eraCmsPhp resources/views/admin/auth/reset.blade.php.
import { useForm, usePage } from '@inertiajs/react';
import { type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import PasswordField from '../../components/admin/PasswordField';
import PasswordResetCard, { ErrorAlert, SubmitButton } from '../../components/admin/PasswordResetCard';
import AdminLayout from '../../layouts/AdminLayout';

type ResetPasswordProps = { token: string; email: string; passwordMinLength: number; year: number };

export default function ResetPassword({ token, email, passwordMinLength, year }: ResetPasswordProps) {
    const { t, i18n } = useTranslation('admin');
    const { url } = usePage();
    const adminUrl = url.split('?')[0].replace(/\/password\/reset\/[^/]*$/, '');
    const form = useForm({ token, email, password: '', password_confirmation: '' });
    // Our own messages are Label keys, the Password Policy's come written by the framework.
    const label = (error: string) => (i18n.exists(error) ? t(error as 'passwordReset.token') : error);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${adminUrl}/password/reset`, { onError: () => form.reset('password', 'password_confirmation') });
    }

    return (
        <PasswordResetCard year={year} loginUrl={`${adminUrl}/login`}>
            <ErrorAlert messages={Object.values(form.errors).map(label)} />
            <form className="flex flex-col gap-6" method="post" onSubmit={submit}>
                <input
                    id="email"
                    type="email"
                    className="form-control h-[44px]"
                    name="email"
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    autoComplete="email"
                    placeholder={t('passwordReset.emailPlaceholder')}
                    aria-label={t('passwordReset.emailPlaceholder')}
                    required
                    autoFocus
                />
                <div>
                    <PasswordField
                        id="password"
                        placeholder={t('passwordReset.password')}
                        autoComplete="new-password"
                        required
                        value={form.data.password}
                        onChange={(password) => form.setData('password', password)}
                        error={form.errors.password && label(form.errors.password)}
                    />
                </div>
                <div>
                    <PasswordField
                        id="password-confirm"
                        name="password_confirmation"
                        placeholder={t('field.passwordConfirmation')}
                        autoComplete="new-password"
                        required
                        value={form.data.password_confirmation}
                        onChange={(confirmation) => form.setData('password_confirmation', confirmation)}
                        error={form.errors.password_confirmation && label(form.errors.password_confirmation)}
                    />
                    <p className="mt-3">{t('form.passwordPolicy', { min: passwordMinLength })}</p>
                </div>
                <SubmitButton processing={form.processing}>{t('passwordReset.submit')}</SubmitButton>
            </form>
        </PasswordResetCard>
    );
}

ResetPassword.layout = AdminLayout;
