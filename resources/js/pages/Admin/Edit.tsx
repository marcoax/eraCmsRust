// The create and edit page of any Admin Section, its fields drawn from the section's declaration. The Content and SEO
// tabs, and the Media tab of the sections that have one: Blocks have no fields yet.
import { Link, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';
import { flushSync } from 'react-dom';
import { useTranslation } from 'react-i18next';
import AdminForm, { type AdminFormValues, FORM_TABS, firstError } from '../../components/admin/form/AdminForm';
import type { FormField, FormTab, FormWarning } from '../../components/admin/form/types';
import type { Gallery } from '../../components/admin/media/gallery';
import GalleryTab from '../../components/admin/media/GalleryTab';
import { sameValues, useUnsavedChangesWarning } from '../../components/admin/form/useUnsavedChangesWarning';
import type { AdminSectionKey } from '../../i18n/admin';
import AdminLayout from '../../layouts/AdminLayout';

type Props = {
    /** The Admin Section, whose Label is `section.<section>`. */
    section: AdminSectionKey;
    /** The record's title; `null` while creating. */
    title: string | null;
    fields: FormField[];
    values: AdminFormValues;
    /** The Media tab of a saved record in a section that has one; `null` otherwise. */
    gallery: Gallery | null;
    method: 'post' | 'put';
    /** Where the form saves: this page's address, carrying the list's query string. */
    action: string;
    /** `null` when the Admin User may not open the list, as on their own Profile. */
    listUrl: string | null;
    createUrl: string | null;
    /** The record's website page; `null` while creating. */
    pageUrl: string | null;
    /** The Website Locales, the Primary Locale first. */
    locales: string[];
    /** Warnings about the saved record. */
    warnings: FormWarning[];
};

const TAB_TRIGGER =
    'flex h-[44px] shrink-0 cursor-pointer items-center gap-2 border-b-2 border-transparent px-3.5 font-medium whitespace-nowrap text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring lg:h-[42px] any-pointer-coarse:h-[44px] data-[state=active]:border-primary data-[state=active]:text-accent-foreground';
const SIDE_BAR_LINK =
    'flex min-h-[44px] items-center gap-2.5 rounded-md px-2.5 text-foreground hover:bg-muted lg:min-h-[38px]';
const BREADCRUMB_SEPARATOR = '/';
const SQUARE_BUTTON = 'btn btn-outline w-[38px] px-0 any-pointer-coarse:w-[44px]';
/** A tab of the fields, or the Media tab, whose actions are saved apart from the form. */
type EditTab = FormTab | 'media';

/** Each tab's trigger, and the heading of the card that holds its language selector. */
const TABS: Record<
    EditTab,
    {
        icon: string;
        label: 'form.content' | 'form.seo' | 'form.media';
        heading?: { title: 'seo.searchEngines'; description: 'seo.searchEnginesHint' };
    }
> = {
    content: { icon: 'file-alt', label: 'form.content' },
    seo: {
        icon: 'globe-africa',
        label: 'form.seo',
        heading: { title: 'seo.searchEngines', description: 'seo.searchEnginesHint' },
    },
    media: { icon: 'image', label: 'form.media' },
};

/** The tab shown and the locale shown in each tab: kept across saves, which redraw the form. */
type TabState = {
    active: EditTab;
    locales: Record<FormTab, string>;
    show: (tab: EditTab, locale?: string | null) => void;
};

function useTabState(primaryLocale: string): TabState {
    const [active, setActive] = useState<EditTab>('content');
    const [locales, setLocales] = useState<Record<FormTab, string>>({ content: primaryLocale, seo: primaryLocale });

    return {
        active,
        locales,
        show: (tab, locale) => {
            setActive(tab);
            if (locale) setLocales((current) => ({ ...current, [tab]: locale }));
        },
    };
}

export default function Edit(props: Props) {
    // The address, not `action`: a Copy and a new record save to the same one.
    return <EditRecord key={usePage().url} {...props} />;
}

function EditRecord(props: Props) {
    const [saves, setSaves] = useState(0);
    const tabState = useTabState(props.locales[0]);

    // Reload saved values (such as a regenerated slug) without resetting the tab and locale.
    return <EditForm key={saves} {...props} tabState={tabState} onSaved={() => setSaves((count) => count + 1)} />;
}

function EditForm({
    section,
    title,
    fields,
    values,
    gallery,
    method,
    action,
    listUrl,
    createUrl,
    pageUrl,
    locales,
    warnings,
    tabState,
    onSaved,
}: Props & {
    tabState: TabState;
    onSaved: () => void;
}) {
    const { t } = useTranslation('admin');
    const form = useForm<AdminFormValues>(values);
    // The Profile can save the same record from its modal: edits stay, and a form without any shows what was saved.
    const [stored, setStored] = useState(values);
    if (stored !== values) {
        setStored(values);
        if (sameValues(form.data, stored)) form.setData(values);
    }
    const formTabs = FORM_TABS.filter((tab) => fields.some((field) => field.tab === tab));
    const tabs: EditTab[] = gallery ? [...formTabs, 'media'] : formTabs;
    const recordName = title || t('form.new');
    const setSaving = useUnsavedChangesWarning(!sameValues(form.data, values), t('form.unsavedChanges'));

    function submit(event: FormEvent) {
        if (event.defaultPrevented) return;
        event.preventDefault();
        form.submit(method, action, {
            preserveScroll: true,
            onBefore: () => setSaving(true),
            onFinish: () => setSaving(false),
            onSuccess: onSaved,
            onError: (errors) => {
                const first = firstError(fields, locales, errors);
                if (!first) return;
                // The tab and the panel must be shown before the field can take the focus.
                flushSync(() => tabState.show(first.tab, first.locale));
                document.getElementById(first.id)?.focus();
            },
        });
    }

    function onTabKey(key: string, tab: EditTab) {
        const index = tabs.indexOf(tab);
        const next = { ArrowRight: index + 1, ArrowLeft: index - 1, Home: 0, End: tabs.length - 1 }[key];
        if (next === undefined) return;
        const target = tabs[(next + tabs.length) % tabs.length];
        tabState.show(target);
        document.getElementById(`tab-${target}_tab`)?.focus();
    }

    return (
        <>
            <div className="action-bar flex items-center gap-3 px-page py-4 lg:py-6">
                {listUrl && (
                    <Link href={listUrl} className={SQUARE_BUTTON} aria-label={t('form.backToList')}>
                        <i className="fa-solid fa-reply" aria-hidden="true" />
                    </Link>
                )}
                <div className="min-w-0 flex-1">
                    <nav aria-label={t('form.breadcrumb')}>
                        <ol className="flex min-w-0 items-center gap-1.5 text-[13px] text-muted-foreground">
                            <li className="min-w-0">
                                {listUrl ? (
                                    <Link href={listUrl} className="block truncate hover:text-foreground">
                                        {t(`section.${section}`)}
                                    </Link>
                                ) : (
                                    <span className="block truncate">{t(`section.${section}`)}</span>
                                )}
                            </li>
                            <li aria-hidden="true" className="shrink-0 max-md:hidden">
                                {BREADCRUMB_SEPARATOR}
                            </li>
                            <li aria-current="page" className="min-w-0 truncate max-md:hidden">
                                {recordName}
                            </li>
                        </ol>
                    </nav>
                    <h1 className="m-0 truncate text-[22px] font-semibold text-foreground lg:text-[24px]">
                        {recordName}
                    </h1>
                </div>
                <div className="actions flex items-center gap-2">
                    {pageUrl && (
                        <a href={pageUrl} target="_new" className="btn btn-outline" aria-label={t('form.viewPage')}>
                            <i className="fa-solid fa-eye" aria-hidden="true" />
                            <span className="max-md:sr-only">{t('form.preview')}</span>
                        </a>
                    )}
                    {createUrl && (
                        <Link href={createUrl} className={SQUARE_BUTTON} aria-label={t('form.create')}>
                            <i className="fa-solid fa-plus" aria-hidden="true" />
                        </Link>
                    )}
                    {/* Below 1024px the form's own Save bar is fixed to the screen. */}
                    <button
                        type="submit"
                        form="edit-form"
                        className="btn btn-primary h-[38px] gap-2 px-[18px] font-medium tracking-normal normal-case max-lg:hidden any-pointer-coarse:h-[44px]"
                        disabled={form.processing}
                    >
                        <i className="fa-solid fa-save" aria-hidden="true" /> {t('form.save')}
                    </button>
                </div>
            </div>
            <main id="edit-main" className="px-page pb-28 lg:pb-12">
                <div className="flex flex-col gap-5">
                    {warnings.length > 0 && (
                        <div role="alert" className="alert alert-warning">
                            {warnings.map((warning, index) => (
                                <p key={`${warning.key}-${index}`}>{t(warning.key, warning.params)}</p>
                            ))}
                        </div>
                    )}
                    <div
                        role="tablist"
                        className="flex items-center gap-1 overflow-x-auto shadow-[inset_0_-1px_0_var(--color-border)]"
                    >
                        {tabs.map((tab) => (
                            <button
                                key={tab}
                                type="button"
                                role="tab"
                                id={`tab-${tab}_tab`}
                                aria-selected={tab === tabState.active}
                                aria-controls={`panel-${tab}_tab`}
                                data-state={tab === tabState.active ? 'active' : 'inactive'}
                                tabIndex={tab === tabState.active ? 0 : -1}
                                className={TAB_TRIGGER}
                                onClick={() => tabState.show(tab)}
                                onKeyDown={(event) => onTabKey(event.key, tab)}
                            >
                                <i className={`fa-solid fa-${TABS[tab].icon}`} aria-hidden="true" />
                                {t(TABS[tab].label)}
                            </button>
                        ))}
                    </div>
                    <div className="grid grid-cols-1 items-start gap-5 lg:grid-cols-[minmax(0,1fr)_300px]">
                        <div className="min-w-0">
                            <form id="edit-form" className="form-wrapper" noValidate onSubmit={submit}>
                                <div className="card">
                                    {formTabs.map((tab) => (
                                        <div
                                            key={tab}
                                            role="tabpanel"
                                            id={`panel-${tab}_tab`}
                                            aria-labelledby={`tab-${tab}_tab`}
                                            data-state={tab === tabState.active ? 'active' : 'inactive'}
                                            className="data-[state=inactive]:hidden"
                                        >
                                            <AdminForm
                                                tab={tab}
                                                heading={
                                                    TABS[tab].heading && {
                                                        title: t(TABS[tab].heading.title),
                                                        description: t(TABS[tab].heading.description),
                                                    }
                                                }
                                                fields={fields.filter((field) => field.tab === tab)}
                                                values={form.data}
                                                errors={form.errors}
                                                locales={locales}
                                                active={tabState.locales[tab]}
                                                onLocaleChange={(locale) => tabState.show(tab, locale)}
                                                onChange={(name, value) => form.setData(name, value)}
                                            />
                                        </div>
                                    ))}
                                    {gallery && (
                                        <div
                                            role="tabpanel"
                                            id="panel-media_tab"
                                            aria-labelledby="tab-media_tab"
                                            data-state={tabState.active === 'media' ? 'active' : 'inactive'}
                                            className="data-[state=inactive]:hidden"
                                        >
                                            <GalleryTab gallery={gallery} />
                                        </div>
                                    )}
                                </div>
                                {/* Below 1024px a bar fixed to the bottom of the screen, so saving needs no scrolling. */}
                                <div
                                    id="edit-form-buttons"
                                    className="fixed inset-x-0 bottom-0 z-20 border-t bg-card px-4 pt-3 pb-[max(0.75rem,env(safe-area-inset-bottom))] lg:static lg:z-auto lg:mt-4 lg:flex lg:justify-end lg:border-0 lg:bg-transparent lg:p-0"
                                >
                                    <button
                                        type="submit"
                                        className="btn btn-primary h-[48px] w-full gap-2 font-medium tracking-normal normal-case lg:h-[38px] lg:w-auto lg:px-[18px]"
                                        disabled={form.processing}
                                    >
                                        <i className="fa-solid fa-save" aria-hidden="true" /> {t('form.save')}
                                    </button>
                                </div>
                            </form>
                        </div>
                        <div id="right-sidebar" className="flex min-w-0 flex-col gap-4">
                            {(createUrl || listUrl || pageUrl) && (
                                <div id="edit-sidebar" className="card">
                                    <div className="side-bar-card-title flex items-center justify-between gap-2">
                                        <h2 className="m-0 text-[15px] font-semibold text-foreground">
                                            {t('form.actions')}
                                        </h2>
                                    </div>
                                    <hr />
                                    <ul>
                                        {createUrl && (
                                            <SideBarLink href={createUrl} icon="plus">
                                                {t('form.addNewItem')}
                                            </SideBarLink>
                                        )}
                                        {listUrl && (
                                            <SideBarLink href={listUrl} icon="reply">
                                                {t('form.backToList')}
                                            </SideBarLink>
                                        )}
                                        {pageUrl && (
                                            <li>
                                                <a href={pageUrl} target="_new" className={SIDE_BAR_LINK}>
                                                    <SideBarIcon name="eye" />
                                                    {t('form.viewPage')}
                                                </a>
                                            </li>
                                        )}
                                    </ul>
                                </div>
                            )}
                        </div>
                    </div>
                </div>
            </main>
        </>
    );
}

function SideBarLink({ href, icon, children }: { href: string; icon: string; children: ReactNode }) {
    return (
        <li>
            <Link href={href} className={SIDE_BAR_LINK}>
                <SideBarIcon name={icon} />
                {children}
            </Link>
        </li>
    );
}

function SideBarIcon({ name }: { name: string }) {
    return <i className={`fa-solid fa-${name} w-4 shrink-0 text-center text-muted-foreground`} aria-hidden="true" />;
}

Edit.layout = AdminLayout;
