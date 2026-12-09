import { useMemo, type ReactNode } from 'react';
import { I18nextProvider } from 'react-i18next';
import { createAdminI18n } from '../i18n/admin';

export type AdminUser = { fullName: string; initials: string };

export default function AdminLayout({ children }: { children: ReactNode }) {
    const i18n = useMemo(() => createAdminI18n(), []);

    return <I18nextProvider i18n={i18n}>{children}</I18nextProvider>;
}
