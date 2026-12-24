import { Link } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { plainTitle } from '../plainTitle';

export interface Button {
    href: string;
    label: string | null;
}

/** An address of the website is visited by Inertia, a full URL by the browser. */
export default function HomeButton({ button, className }: { button: Button; className: string }) {
    const { t } = useTranslation('website');
    const label = button.label ? plainTitle(button.label) : t('home.readMore');
    const classes = `btn-pill ${className}`;

    return button.href.startsWith('/') ? (
        <Link href={button.href} className={classes}>
            {label}
        </Link>
    ) : (
        <a href={button.href} className={classes}>
            {label}
        </a>
    );
}
