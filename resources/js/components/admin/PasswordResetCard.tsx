// The frame eraCmsPhp resources/views/admin/auth/{email,reset}.blade.php share: logo, card, "Back to login" and footer.
import { Link } from '@inertiajs/react';
import { type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import AdminLogo from './AdminLogo';

export default function PasswordResetCard({
    year,
    loginUrl,
    children,
}: {
    year: number;
    loginUrl: string;
    children: ReactNode;
}) {
    const { t } = useTranslation('admin');

    return (
        <div className="login bg-[radial-gradient(ellipse_at_top,var(--card),var(--background)_65%,color-mix(in_srgb,var(--accent)_12%,var(--background)))]">
            <main className="flex min-h-screen flex-col">
                <div className="mx-auto my-auto flex w-[90vw] max-w-[440px] flex-col items-center gap-6 py-12">
                    <AdminLogo className="h-[30px]" />
                    <div className="card w-full gap-6 p-6 sm:p-10">
                        {children}
                        <Link
                            className="text-primary hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                            href={loginUrl}
                        >
                            {t('passwordReset.backToLogin')}
                        </Link>
                    </div>
                </div>
                <footer className="p-[1em] text-center text-[13px] text-muted-foreground">
                    {t('footer', { year })}
                </footer>
            </main>
        </div>
    );
}

export function SubmitButton({ processing, children }: { processing: boolean; children: ReactNode }) {
    return (
        <button type="submit" className="btn btn-login group" disabled={processing}>
            {children}
            <span className="hidden group-disabled:inline">
                <i className="fa-solid fa-circle-notch fa-spin" aria-hidden="true" />
            </span>
        </button>
    );
}

export function ErrorAlert({ messages }: { messages: string[] }) {
    if (messages.length === 0) {
        return null;
    }

    return (
        <div className="alert alert-danger flex items-center gap-2 text-center" role="alert">
            <i className="fa-solid fa-times-circle fa-2x shrink-0" aria-hidden="true" />
            <div className="wrap-anywhere">
                {messages.map((message) => (
                    <p key={message}>{message}</p>
                ))}
            </div>
        </div>
    );
}
