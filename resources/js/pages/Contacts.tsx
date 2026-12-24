import { usePage } from '@inertiajs/react';
import ContactForm from '../components/website/ContactForm';
import ContactMap, { type ContactMapPosition } from '../components/website/ContactMap';
import { plainTitle } from '../components/website/plainTitle';

interface Props {
    title: string;
    description?: string;
    company: {
        address?: string;
        locality?: string;
        phone?: string;
        fax?: string;
        email?: string;
    };
    map?: ContactMapPosition;
    /** Absent when the contact form capability is off. */
    form?: { action: string; captchaKey?: string };
}

/** eraCms PHP `website/contacts.blade.php`. */
export default function Contacts({ title, description, company, map, form }: Props) {
    const { name } = usePage<{ name: string }>().props;
    const { address, locality, phone, fax, email } = company;
    const lines = [address, locality].filter((line) => line !== undefined);
    const details = [
        { label: 'Tel', value: phone, href: `tel:${phone}` },
        { label: 'Fax', value: fax },
        { label: 'Email', value: email, href: `mailto:${email}` },
    ].filter((detail) => detail.value);

    return (
        <main className="contact-page">
            {map && <ContactMap position={map} name={name} lines={lines} />}
            <section className="contact-section">
                <address className="contact-address">
                    <h1 className="contact-title">{plainTitle(title)}</h1>
                    <div className="contact-address__name">
                        <strong>{name}</strong>
                        {lines.map((line) => (
                            <span key={line}>{line}</span>
                        ))}
                    </div>
                    {details.length > 0 && (
                        <dl className="contact-address__list">
                            {details.map((detail) => {
                                const pair = (
                                    <>
                                        <dt>{detail.label}</dt>
                                        <dd>{detail.value}</dd>
                                    </>
                                );
                                return detail.href ? (
                                    <a key={detail.label} href={detail.href}>
                                        {pair}
                                    </a>
                                ) : (
                                    <div key={detail.label}>{pair}</div>
                                );
                            })}
                        </dl>
                    )}
                </address>
                {form ? (
                    <ContactForm action={form.action} captchaKey={form.captchaKey} />
                ) : (
                    description && (
                        <div className="contact-body">
                            <h2>{plainTitle(title)}</h2>
                            {/* Sanitized by the ArticleTranslation model hooks, as on the Article page. */}
                            <div className="article-body" dangerouslySetInnerHTML={{ __html: description }} />
                        </div>
                    )
                )}
            </section>
        </main>
    );
}
