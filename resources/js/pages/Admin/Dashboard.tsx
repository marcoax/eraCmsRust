// Port of eraCmsPhp resources/views/admin/home.blade.php, resources/js/components/admin/Dashboard/*.vue
// and repository/DashboardRepository.js, with the cards of app/eraCms/Admin/DashBoardComponent.php.
import { Link, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { AdminNavigationProps } from '../../components/admin/adminNavigation';
import AdminLayout from '../../layouts/AdminLayout';

type DashboardCard = {
    title: string;
    url: string;
    iconClass: string;
    target?: string;
    /** The group the card sits in and filters by. */
    section: string;
    sectionLabel: string;
    /** Where the "+" leads, for a section whose records can be created. */
    createUrl?: string | null;
    count?: number;
};

export default function Dashboard() {
    const { t } = useTranslation('admin');
    const { props } = usePage<AdminNavigationProps & { sectionCounts: Record<string, number> }>();
    const [section, setSection] = useState('');
    const [searchText, setSearchText] = useState('');

    const cards: DashboardCard[] = [
        {
            title: t('dashboard.website'),
            url: '/',
            iconClass: 'fas fa-globe',
            target: '_new',
            section: 'website',
            sectionLabel: t('dashboard.seeWebsite'),
        },
        ...props.sections
            .filter((section) => section.home)
            .map((section) => ({
                title: t(section.title),
                url: section.listUrl,
                iconClass: section.icon,
                section: section.group,
                sectionLabel: t(section.group),
                createUrl: section.dashboardCreateUrl,
                count: props.sectionCounts[section.key],
            })),
    ];

    const sections = [...new Map(cards.map((card) => [card.section, card.sectionLabel])).entries()].map(
        ([value, label]) => ({ value, label }),
    );
    const shown = cards.filter(
        (card) =>
            card.title.toLowerCase().includes(searchText.toLowerCase()) && (section === '' || card.section === section),
    );
    const groups = sections
        .map(({ value, label }) => ({ section: value, label, cards: shown.filter((card) => card.section === value) }))
        .filter((group) => group.cards.length > 0);

    return (
        <main id="home-buttons" className="px-page pt-[18px] pb-[28px] md:pt-[28px] md:pb-[40px]">
            <h1 className="sr-only">{t('label.dashboard')}</h1>
            <div className="flex flex-col gap-[16px] md:gap-[26px]">
                <div className="flex flex-col gap-[16px] md:flex-row md:items-center md:justify-between">
                    <label className="flex h-[44px] items-center gap-[10px] rounded-[10px] border bg-card px-[14px] text-muted-foreground focus-within:outline-2 focus-within:outline-ring md:h-[38px] md:w-[340px] md:rounded-md md:bg-background md:px-[12px] any-pointer-coarse:h-[44px]">
                        <i className="fas fa-search text-[13px]" aria-hidden="true" />
                        <span className="sr-only">{t('dashboard.filterMessage')}</span>
                        <input
                            value={searchText}
                            onChange={(event) => setSearchText(event.target.value)}
                            type="search"
                            name="searchText"
                            autoComplete="off"
                            className="min-w-0 flex-1 border-0 bg-transparent text-foreground outline-none"
                            placeholder={t('dashboard.filterMessage')}
                        />
                    </label>
                    <div
                        role="group"
                        aria-label={t('dashboard.filterBySection')}
                        className="-mx-[16px] flex gap-[8px] overflow-x-auto px-[16px] [scrollbar-width:none] md:mx-0 md:gap-[4px] md:rounded-[10px] md:border md:bg-card md:p-[3px]"
                    >
                        {[{ value: '', label: t('dashboard.all') }, ...sections].map((chip) => (
                            <button
                                key={chip.value}
                                type="button"
                                className={`h-[44px] shrink-0 cursor-pointer rounded-full border px-[16px] text-[13.5px] font-medium whitespace-nowrap capitalize focus-visible:outline-2 focus-visible:outline-ring md:h-auto md:rounded-[7px] md:border-0 md:px-[14px] md:py-[6px] md:text-[13px] any-pointer-coarse:h-[44px] ${section === chip.value ? 'bg-accent text-primary' : 'bg-card text-muted-foreground hover:text-foreground'}`}
                                aria-pressed={section === chip.value}
                                onClick={() => setSection(chip.value)}
                            >
                                {chip.label}
                            </button>
                        ))}
                    </div>
                </div>
                {groups.map((group) => (
                    <section key={group.section} className="flex flex-col gap-[10px] md:gap-[12px]">
                        <h2 className="m-0 text-[11px] font-medium tracking-[.08em] text-muted-foreground uppercase">
                            {group.label}
                        </h2>
                        <div className="grid grid-cols-2 gap-[10px] md:gap-[12px] lg:grid-cols-4">
                            {group.cards.map((card) => (
                                <DashboardButton key={card.url} card={card} />
                            ))}
                        </div>
                    </section>
                ))}
                {groups.length === 0 && (
                    <p className="m-0 py-8 text-center text-muted-foreground">{t('dashboard.noMatch')}</p>
                )}
            </div>
        </main>
    );
}

function DashboardButton({ card }: { card: DashboardCard }) {
    const { t } = useTranslation('admin');
    const CardLink = card.target ? 'a' : Link;
    return (
        <div className="relative flex flex-col gap-[10px] rounded-[12px] border bg-card p-[14px] transition-colors hover:border-primary md:flex-row md:items-center md:gap-[14px] md:rounded-[10px] md:py-[14px] md:pr-[12px] md:pl-[14px]">
            <span
                className="flex size-[36px] shrink-0 items-center justify-center rounded-[9px] bg-accent text-[15px] text-primary md:size-[40px] md:text-[16px]"
                aria-hidden="true"
            >
                <i className={card.iconClass} />
            </span>
            <div className="min-w-0 flex-1">
                <h3 className="m-0 truncate text-[14px] font-medium md:text-[14.5px]">
                    <CardLink
                        className="text-foreground outline-none after:absolute after:inset-0 after:rounded-[12px] focus-visible:after:outline-2 focus-visible:after:outline-ring md:after:rounded-[10px]"
                        href={card.url}
                        target={card.target}
                    >
                        {card.title}
                    </CardLink>
                </h3>
                {card.count !== undefined && (
                    <p className="m-0 font-mono text-[12.5px] text-muted-foreground md:text-[13px]">{card.count}</p>
                )}
            </div>
            {card.createUrl && (
                <Link
                    href={card.createUrl}
                    aria-label={`${t('form.addNewItem')}: ${card.title}`}
                    title={t('form.addNewItem')}
                    className="absolute top-[4px] right-[4px] z-10 flex size-[44px] shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-primary focus-visible:outline-2 focus-visible:outline-ring md:relative md:top-auto md:right-auto md:size-[32px] any-pointer-coarse:size-[44px]"
                >
                    <i className="fas fa-plus" aria-hidden="true" />
                </Link>
            )}
        </div>
    );
}

Dashboard.layout = AdminLayout;
