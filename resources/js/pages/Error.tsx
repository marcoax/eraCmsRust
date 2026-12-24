import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminLocale } from '../i18n/admin';
import AdminLayout from '../layouts/AdminLayout';
import { FullScreenWebsiteLayout } from '../layouts/WebsiteLayout';

interface Props {
    error: { status: number };
    adminLocale?: AdminLocale;
}

function errorLabel(status: number) {
    switch (status) {
        case 403:
            return 'error.forbidden';
        case 404:
            return 'error.notFound';
        case 405:
            return 'error.methodNotAllowed';
        case 429:
            return 'error.tooManyRequests';
        case 503:
            return 'error.serviceUnavailable';
        default:
            return 'error.unexpected';
    }
}

export default function Error({ error, adminLocale }: Props) {
    const { t } = useTranslation(adminLocale ? 'admin' : 'website');
    const label = t(errorLabel(error.status));

    return (
        <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
            <Head title={label} />
            <main className="flex items-center gap-4 text-[#706f6c]">
                <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
                    {error.status}
                </span>
                <p className="text-sm">{label}</p>
            </main>
        </div>
    );
}

Error.layout = function ErrorLayout({ children }: { children: ReactNode }) {
    const { adminLocale } = usePage<Pick<Props, 'adminLocale'>>().props;
    const Layout = adminLocale ? AdminLayout : FullScreenWebsiteLayout;
    return <Layout>{children}</Layout>;
};
