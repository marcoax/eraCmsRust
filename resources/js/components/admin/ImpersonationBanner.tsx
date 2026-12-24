// Port of eraCmsPhp resources/views/components/impersonation-banner.blade.php.
import { router, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

type Impersonation = { name: string; stopUrl: string };

/** Names the impersonated Admin User and offers the way back. Renders nothing outside an impersonation. */
export default function ImpersonationBanner() {
    const { impersonation } = usePage<{ impersonation?: Impersonation }>().props;
    const { t } = useTranslation('admin');
    if (!impersonation) return null;

    return (
        <div
            className="alert alert-warning mb-0 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 rounded-none border-x-0 border-t-0 py-2"
            role="alert"
        >
            <span className="font-semibold">{t('impersonation.banner', { name: impersonation.name })}</span>
            <button type="button" className="btn btn-sm btn-primary" onClick={() => router.post(impersonation.stopUrl)}>
                {t('impersonation.stop')}
            </button>
        </div>
    );
}
