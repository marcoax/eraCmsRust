import { Link, router } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { useAdminConfirm } from '../../../components/admin/AdminNotifier';
import AdminLayout from '../../../layouts/AdminLayout';

type Row = {
    id: number;
    title: string;
    slug: string | null;
    sort: number;
    active: boolean;
    editUrl: string;
    deleteUrl: string;
};
type Props = { rows: Row[]; page: number; lastPage: number; listUrl: string; createUrl: string };

export default function Index({ rows, page, lastPage, listUrl, createUrl }: Props) {
    const { t } = useTranslation('admin');
    const confirm = useAdminConfirm();
    async function remove(row: Row) {
        if (
            await confirm({
                title: t('dialog.deleteItem'),
                text: t('list.recordAction', { action: t('list.delete'), record: row.title }),
                yes: t('list.delete'),
                no: t('list.cancel'),
                destructive: true,
            })
        ) {
            router.delete(row.deleteUrl);
        }
    }
    return (
        <main className="px-page pb-8">
            <div className="action-bar flex items-center justify-between gap-3 py-[1em]">
                <h1 className="text-2xl font-semibold">{t('section.examples')}</h1>
                <Link href={createUrl} className="btn btn-primary">
                    <i className="fas fa-plus" aria-hidden="true" /> {t('list.new')}
                </Link>
            </div>
            <div className="table-container">
                <div className="table-responsive">
                    <table className="admin-table">
                        <thead>
                            <tr>
                                {(
                                    [
                                        'column.id',
                                        'column.title',
                                        'column.slug',
                                        'column.sort',
                                        'column.isActive',
                                        'list.actions',
                                    ] as const
                                ).map((key) => (
                                    <th key={key}>{t(key)}</th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => (
                                <tr key={row.id}>
                                    <td className="list-mobile-summary">
                                        <div className="min-w-0">
                                            <Link className="font-semibold" href={row.editUrl}>
                                                {row.title}
                                            </Link>
                                            <div className="truncate text-xs text-muted-foreground">{row.slug}</div>
                                        </div>
                                    </td>
                                    <td data-list-mobile="hidden">{row.id}</td>
                                    <td data-list-mobile="title">
                                        <Link href={row.editUrl}>{row.title}</Link>
                                    </td>
                                    <td data-list-mobile="meta">{row.slug}</td>
                                    <td data-list-mobile="control" data-list-label={t('column.sort')}>
                                        {row.sort}
                                    </td>
                                    <td data-list-mobile="control" data-list-label={t('column.isActive')}>
                                        {t(row.active ? 'list.yes' : 'list.no')}
                                    </td>
                                    <td>
                                        <div className="flex items-center gap-2">
                                            <Link className="btn btn-outline" href={row.editUrl}>
                                                {t('list.edit')}
                                            </Link>
                                            <button
                                                className="btn btn-outline"
                                                type="button"
                                                onClick={() => remove(row)}
                                            >
                                                {t('list.delete')}
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                            {!rows.length && (
                                <tr>
                                    <td colSpan={6}>{t('list.noItemFound')}</td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </div>
            {lastPage > 1 && (
                <nav aria-label={t('list.pagination')} className="flex justify-end gap-3 py-4">
                    {page > 1 && (
                        <Link href={listUrl} data={{ page: page - 1 }}>
                            {t('list.previous')}
                        </Link>
                    )}
                    <span>{t('list.pageOf', { page, total: lastPage })}</span>
                    {page < lastPage && (
                        <Link href={listUrl} data={{ page: page + 1 }}>
                            {t('list.next')}
                        </Link>
                    )}
                </nav>
            )}
        </main>
    );
}
Index.layout = AdminLayout;
