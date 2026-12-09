// Port of eraCmsPhp resources/views/components/admin/ui/logo.blade.php.
import { useTranslation } from 'react-i18next';

/** The logo on light, the white one on dark; `className` sizes both images (e.g. `h-[28px]`). */
export default function AdminLogo({ className }: { className: string }) {
    const { t } = useTranslation('admin');

    return (
        <>
            <img src="/admin/images/logo.svg" alt={t('title')} className={`${className} w-auto dark:hidden`} />
            <img
                src="/admin/images/logo-white.svg"
                alt={t('title')}
                className={`${className} hidden w-auto dark:block`}
            />
        </>
    );
}
