import { usePage } from '@inertiajs/react';
import { Fragment, type ReactNode, useId } from 'react';
import { useTranslation } from 'react-i18next';
import { type MenuEntry, MenuEntryLink } from './MenuEntryLink';
import NewsletterForm from './NewsletterForm';

const ADDRESS_SEPARATOR = ' - ';
const LEGAL_SEPARATOR = ' | ';

export interface SocialLink {
    title: string;
    icon: string;
    href: string;
    opensInNewTab: boolean;
}

interface Footer {
    year: number;
    version: string;
    company: {
        legalName?: string;
        address?: string;
        locality?: string;
        vat?: string;
        phone?: string;
        fax?: string;
        email?: string;
    };
    newsletter?: { action: string; captchaKey?: string };
    socials: SocialLink[];
    supportLinks: MenuEntry[];
    privacyUrl?: string;
    cookieUrl?: string;
    creditsUrl?: string;
    hasContactBar: boolean;
}

/** eraCms PHP `partials/footer.blade.php`: a part without content is not drawn. */
export default function WebsiteFooter() {
    const { name, footer, mainMenu } = usePage<{ name: string; footer: Footer; mainMenu: MenuEntry[] }>().props;
    const { t } = useTranslation('website');
    const columns = [
        { title: t('footer.site'), entries: mainMenu },
        { title: t('footer.support'), entries: footer.supportLinks },
    ].filter(({ entries }) => entries.length > 0);
    const { email, phone } = footer.company;
    const hasContactBar = footer.hasContactBar && Boolean(email || phone);

    return (
        <footer className="w-full border-t border-ink-150 font-mono text-sm text-primary">
            <div
                className={`mx-auto flex w-full max-w-[1320px] flex-col gap-6 px-5 py-8 md:gap-10 md:px-6 md:py-14 ${hasContactBar ? 'max-sm:pb-20' : ''}`}
            >
                {(footer.newsletter || footer.socials.length > 0) && (
                    <div className="flex flex-col gap-6 md:flex-row md:items-center md:justify-between md:gap-10">
                        {footer.newsletter && <NewsletterForm {...footer.newsletter} privacyUrl={footer.privacyUrl} />}
                        {footer.socials.length > 0 && <Socials socials={footer.socials} />}
                    </div>
                )}
                {columns.length > 0 && (
                    <div className="grid grid-cols-2 gap-6 md:flex md:gap-16">
                        {columns.map((column) => (
                            <LinkColumn key={column.title} {...column} />
                        ))}
                    </div>
                )}
                <div className="flex flex-col gap-4 border-ink-100 text-xs leading-relaxed text-ink-600 not-first:border-t not-first:pt-6 md:flex-row md:items-end md:justify-between md:gap-10">
                    <CompanyDetails name={name} footer={footer} />
                    <LegalLinks footer={footer} />
                </div>
            </div>
            {hasContactBar && <ContactBar email={email} phone={phone} />}
        </footer>
    );
}

function LinkColumn({ title, entries }: { title: string; entries: MenuEntry[] }) {
    const titleId = useId();

    return (
        <nav className="flex flex-col gap-3" aria-labelledby={titleId}>
            <p id={titleId} className="text-xs tracking-[.12em] text-ink-600 uppercase">
                {title}
            </p>
            <ul className="flex flex-col gap-2">
                {entries.map((entry) => (
                    <li key={entry.id}>
                        <MenuEntryLink entry={entry} className="hover:text-accent" />
                    </li>
                ))}
            </ul>
        </nav>
    );
}

function Socials({ socials }: { socials: SocialLink[] }) {
    const { t } = useTranslation('website');

    return (
        <div className="flex items-center gap-3 md:ml-auto">
            <span className="hidden md:inline-block">{t('footer.followUs')}</span>
            <ul className="flex items-center gap-3">
                {socials.map(({ title, icon, href, opensInNewTab }) => (
                    <li key={`${title} ${href}`}>
                        <a
                            href={href}
                            title={title}
                            aria-label={title}
                            {...(opensInNewTab && { target: '_blank', rel: 'noreferrer' })}
                        >
                            <SocialIcon icon={icon} />
                        </a>
                    </li>
                ))}
            </ul>
        </div>
    );
}

/** A brand on a circle, or on the first of two comma separated icons. */
function SocialIcon({ icon }: { icon: string }) {
    const names = icon.split(',');
    const brand = names.pop();
    const background = names[0] ?? 'circle';

    return (
        <span className="fa-stack" aria-hidden="true">
            <i className={`fa-solid fa-${background} fa-stack-2x`} />
            <i className={`fa-brands fa-${brand} fa-stack-1x fa-inverse`} />
        </span>
    );
}

function CompanyDetails({ name, footer: { year, version, company } }: { name: string; footer: Footer }) {
    const { t } = useTranslation('website');
    const place = [company.address, company.locality, company.vat && t('footer.vat', { number: company.vat })];
    const contacts = [
        company.phone && t('footer.phone', { number: company.phone }),
        company.fax && t('footer.fax', { number: company.fax }),
        company.email && (
            <a href={`mailto:${company.email}`} className="hover:text-accent">
                {company.email}
            </a>
        ),
    ];

    return (
        <div className="flex flex-col gap-3">
            <div className="font-display text-2xl font-extrabold text-primary md:text-[28px]">{name}</div>
            <div>
                <div>{t('footer.copyright', { year, name: company.legalName ?? name, version })}</div>
                <SeparatedLine parts={place} separator={ADDRESS_SEPARATOR} />
                <SeparatedLine parts={contacts} separator={ADDRESS_SEPARATOR} />
            </div>
        </div>
    );
}

function LegalLinks({ footer: { privacyUrl, cookieUrl, creditsUrl } }: { footer: Footer }) {
    const { t } = useTranslation('website');
    const links = [
        { label: t('footer.privacy'), href: privacyUrl },
        { label: t('footer.cookie'), href: cookieUrl },
        { label: t('footer.credits'), href: creditsUrl },
    ].map(
        ({ label, href }) =>
            href && (
                <a key={label} href={href} target="_blank" rel="noreferrer" className="hover:text-accent">
                    {label}
                </a>
            ),
    );

    return <SeparatedLine parts={links} separator={LEGAL_SEPARATOR} className="md:text-end" />;
}

/** The parts that have content, on one line; nothing when none has. */
function SeparatedLine({ parts, separator, className }: { parts: ReactNode[]; separator: string; className?: string }) {
    const present = parts.filter(Boolean);

    return (
        present.length > 0 && (
            <div className={className}>
                {present.map((part, index) => (
                    <Fragment key={index}>
                        {index > 0 && separator}
                        {part}
                    </Fragment>
                ))}
            </div>
        )
    );
}

/** On phones only, fixed to the bottom of the screen, as eraCms PHP `widgets/footer_contact.blade.php`. */
function ContactBar({ email, phone }: { email?: string; phone?: string }) {
    const { t } = useTranslation('website');
    const tab = 'flex items-center justify-center';

    return (
        <div className="fixed bottom-0 left-0 z-50 grid h-(--footer-contact-height) w-full auto-cols-fr grid-flow-col text-2xl sm:hidden">
            {email && (
                <a
                    href={`mailto:${email}`}
                    aria-label={t('footer.contactEmail')}
                    className={`${tab} bg-contact text-accent hover:bg-contact-hover hover:text-zinc-50`}
                >
                    <i className="fa-solid fa-envelope" aria-hidden="true" />
                </a>
            )}
            {phone && (
                <a
                    href={`tel:${phone.replaceAll(' ', '')}`}
                    aria-label={t('footer.contactPhone')}
                    className={`${tab} bg-black text-white hover:bg-contact-hover`}
                >
                    <i className="fa-solid fa-phone" aria-hidden="true" />
                </a>
            )}
        </div>
    );
}
