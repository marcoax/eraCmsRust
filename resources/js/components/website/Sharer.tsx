// The share links of eraCms PHP `components/website/widgets/sharer.blade.php`, in the order of its `share` option.
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

export default function Sharer({ url, title }: { url: string; title: string }) {
    const { t } = useTranslation('website');
    const [status, setStatus] = useState('');
    const encoded = encodeURIComponent(url);
    const links = [
        {
            label: 'LinkedIn',
            icon: 'fa-brands fa-linkedin-in',
            href: `https://www.linkedin.com/sharing/share-offsite/?url=${encoded}`,
        },
        {
            label: 'Facebook',
            icon: 'fa-brands fa-facebook-f',
            href: `https://www.facebook.com/sharer.php?u=${encoded}`,
        },
        {
            label: t('share.email'),
            icon: 'fa-solid fa-envelope',
            href: `mailto:?subject=${encodeURIComponent(title)}&body=${encoded}`,
        },
    ];

    async function copy() {
        try {
            await navigator.clipboard.writeText(url);
            setStatus(t('share.linkCopied'));
        } catch {
            setStatus(t('share.copyUnavailable'));
        }
    }

    return (
        <div className="page-share">
            <span className="page-share__label">{t('news.shareOn')}</span>
            {links.map((link) => (
                <a key={link.label} href={link.href} title={link.label} target="_blank" rel="noopener">
                    <i className={link.icon} aria-hidden="true" />
                    <span className="sr-only">{link.label}</span>
                </a>
            ))}
            <button type="button" title={t('share.copyLink')} onClick={copy}>
                <i className="fa-solid fa-link" aria-hidden="true" />
                <span className="sr-only">{t('share.copyLink')}</span>
            </button>
            <span className="page-share__status" role="status" aria-live="polite">
                {status}
            </span>
        </div>
    );
}
