import { expect, test } from 'vitest';
import { createAdminI18n } from './admin';

test('a missing regional Label goes directly to English', () => {
    const i18n = createAdminI18n('xx-CA');
    i18n.addResourceBundle('xx', 'admin', { label: { dashboard: 'Tableau' } });
    i18n.addResourceBundle('xx-CA', 'admin', {});
    expect(i18n.t('label.dashboard', { ns: 'admin' })).toBe('Dashboard');
});
