// Port of eraCmsPhp resources/views/admin/auth/email.blade.php.
import { useForm, usePage } from '@inertiajs/react';
import { type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import PasswordResetCard, { ErrorAlert, SubmitButton } from '../../components/admin/PasswordResetCard';
import AdminLayout from '../../layouts/AdminLayout';

export default function ForgotPassword({ year }: { year: number }) {
    const { t } = useTranslation('admin');
    const { url, props } = usePage<{ status?: string | null }>();
    const adminUrl = url.split('?')[0].replace(/\/password\/reset$/, '');
    const form = useForm({ email: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`${adminUrl}/password/email`);
    }

    return (
        <PasswordResetCard year={year} loginUrl={`${adminUrl}/login`}>
            {props.status && (
                <div className="alert alert-success flex items-center gap-2 text-center" role="status">
                    <i className="fa-solid fa-check-circle fa-2x shrink-0" aria-hidden="true" />
                    <div className="wrap-anywhere">{t(props.status as 'passwordReset.sent')}</div>
                </div>
            )}
            <ErrorAlert messages={form.errors.email ? [t(form.errors.email as 'passwordReset.emailRequired')] : []} />
            <form className="flex flex-col gap-6" method="post" onSubmit={submit}>
                <input
                    id="email"
                    type="email"
                    className="form-control h-[44px]"
                    name="email"
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    placeholder={t('passwordReset.emailPlaceholder')}
                    aria-label={t('passwordReset.emailPlaceholder')}
                    autoComplete="email"
                    required
                />
                <SubmitButton processing={form.processing}>{t('passwordReset.sendLink')}</SubmitButton>
            </form>
        </PasswordResetCard>
    );
}

ForgotPassword.layout = AdminLayout;
