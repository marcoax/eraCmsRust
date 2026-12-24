import { Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { FullScreenWebsiteLayout } from '../layouts/WebsiteLayout';

interface Props {
    name: string;
    year: number;
}

export default function ComingSoon({ name, year }: Props) {
    const { t } = useTranslation('website');
    const title = t('comingSoon.title');

    return (
        <main className="flex min-h-screen flex-col items-center justify-center gap-4 bg-surface-inverse px-6 text-center text-white">
            <Head title={title} />
            <img
                src="/website/images/logo.png"
                alt={name}
                className="max-h-32 w-auto max-w-[min(100%,24rem)] object-contain brightness-0 invert"
            />
            <h1 className="text-sm font-medium tracking-[0.3em] text-white/70 uppercase">{title}</h1>
            <p className="absolute inset-x-0 bottom-6 text-xs text-white/50">
                {t('comingSoon.copyright', { year, name })}
            </p>
        </main>
    );
}

ComingSoon.layout = FullScreenWebsiteLayout;
