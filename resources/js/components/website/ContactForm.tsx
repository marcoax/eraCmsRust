import { useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

/** The reCAPTCHA action the server expects from this form. */
const CAPTCHA_ACTION = 'contact';
const CAPTCHA_SCRIPT = 'https://www.google.com/recaptcha/api.js';
const REQUIRED_MARK = ' *';

type Recaptcha = {
    ready(callback: () => void): void;
    execute(key: string, options: { action: string }): PromiseLike<string>;
};

declare global {
    interface Window {
        grecaptcha?: Recaptcha;
    }
}

const FIELDS = [
    { name: 'name', label: 'contacts.name', type: 'text', required: true, autoComplete: 'given-name' },
    { name: 'surname', label: 'contacts.surname', type: 'text', required: true, autoComplete: 'family-name' },
    { name: 'email', label: 'contacts.email', type: 'email', required: true, autoComplete: 'email' },
    { name: 'phone', label: 'contacts.phone', type: 'tel', required: true, autoComplete: 'tel' },
    { name: 'company', label: 'contacts.company', type: 'text', required: false, autoComplete: 'organization' },
    { name: 'subject', label: 'contacts.subject', type: 'text', required: true, autoComplete: 'off' },
] as const;

/** A token for this submission, or none when Google's script is not there: the server then refuses the request. */
function captchaToken(key: string): Promise<string> {
    const recaptcha = window.grecaptcha;
    if (!recaptcha) return Promise.resolve('');
    return new Promise((resolve) => {
        recaptcha.ready(() => {
            recaptcha.execute(key, { action: CAPTCHA_ACTION }).then(resolve, () => resolve(''));
        });
    });
}

function useCaptchaScript(key: string | undefined, locale: string) {
    useEffect(() => {
        if (!key) return;
        const script = document.createElement('script');
        script.src = `${CAPTCHA_SCRIPT}?${new URLSearchParams({ hl: locale, render: key })}`;
        document.head.append(script);
        return () => script.remove();
    }, [key, locale]);
}

/** eraCms PHP `website/form/contact.blade.php`: the form, replaced by the confirmation once the request is stored. */
export default function ContactForm({ action, captchaKey }: { action: string; captchaKey?: string }) {
    const page = usePage<{ websiteLocale: string; footer: { privacyUrl?: string } }>();
    const { websiteLocale, footer } = page.props;
    const sent = page.flash?.contactSent === true;
    const { t } = useTranslation('website');
    const form = useForm({
        name: '',
        surname: '',
        email: '',
        phone: '',
        company: '',
        subject: '',
        message: '',
        privacy: false,
    });
    const errors: Partial<Record<string, string>> = form.errors;
    const messages = Object.values(errors).filter((message) => message !== undefined);
    const element = useRef<HTMLFormElement>(null);
    // The token is asked before the visit starts, so `processing` does not cover it yet.
    const [preparing, setPreparing] = useState(false);

    useCaptchaScript(captchaKey, websiteLocale);

    useEffect(() => {
        element.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [form.errors]);

    async function submit(event: FormEvent) {
        event.preventDefault();
        if (preparing || form.processing) return;
        setPreparing(true);
        const token = captchaKey ? await captchaToken(captchaKey) : undefined;
        form.transform((data) => ({ ...data, captcha_token: token }));
        form.post(action, { preserveScroll: true });
        setPreparing(false);
    }

    const placeholder = (field: { label: (typeof FIELDS)[number]['label'] | 'contacts.message'; required: boolean }) =>
        `${t(field.label)}${field.required ? REQUIRED_MARK : ''}`;
    const invalid = (name: string) => ({
        'aria-invalid': errors[name] ? true : undefined,
        'aria-describedby': errors[name] ? `contact-${name}-error` : undefined,
    });
    const error = (name: string) =>
        errors[name] && (
            <span id={`contact-${name}-error`} className="text-danger">
                {errors[name]}
            </span>
        );

    return (
        <div className="contact-card">
            {/* Always present: a live region added with its text may go unannounced. */}
            <div role="status">
                {sent && (
                    <div className="contact-alert contact-alert--success">
                        <i className="fa-solid fa-circle-check fa-fw" aria-hidden="true" />
                        <p>{t('contacts.sent')}</p>
                    </div>
                )}
            </div>
            {!sent && (
                <>
                    {messages.length > 0 && (
                        <div className="contact-alert contact-alert--error" role="alert">
                            <i className="fa-solid fa-circle-xmark fa-fw" aria-hidden="true" />
                            <ul>
                                {messages.map((message, index) => (
                                    <li key={index}>{message}</li>
                                ))}
                            </ul>
                        </div>
                    )}
                    <form ref={element} className="contact-form" onSubmit={submit}>
                        {FIELDS.map((field) => (
                            <div key={field.name} className="contact-form__field">
                                <label htmlFor={`contact-${field.name}`}>
                                    {t(field.label)}
                                    {field.required && REQUIRED_MARK}
                                </label>
                                <input
                                    id={`contact-${field.name}`}
                                    className="form-control"
                                    name={field.name}
                                    type={field.type}
                                    autoComplete={field.autoComplete}
                                    required={field.required}
                                    placeholder={placeholder(field)}
                                    value={form.data[field.name]}
                                    onChange={(event) => form.setData(field.name, event.target.value)}
                                    {...invalid(field.name)}
                                />
                                {error(field.name)}
                            </div>
                        ))}
                        <div className="contact-form__field contact-form__wide">
                            <label htmlFor="contact-message">
                                {t('contacts.message')}
                                {REQUIRED_MARK}
                            </label>
                            <textarea
                                id="contact-message"
                                name="message"
                                rows={6}
                                required
                                placeholder={placeholder({ label: 'contacts.message', required: true })}
                                value={form.data.message}
                                onChange={(event) => form.setData('message', event.target.value)}
                                {...invalid('message')}
                            />
                            {error('message')}
                        </div>
                        <div className="contact-form__privacy contact-form__wide">
                            <div className="form-check">
                                <input
                                    id="contact-privacy"
                                    name="privacy"
                                    type="checkbox"
                                    required
                                    checked={form.data.privacy}
                                    onChange={(event) => form.setData('privacy', event.target.checked)}
                                    {...invalid('privacy')}
                                />
                                <label htmlFor="contact-privacy">
                                    {footer.privacyUrl ? (
                                        <a href={footer.privacyUrl}>{t('contacts.privacy')}</a>
                                    ) : (
                                        t('contacts.privacy')
                                    )}
                                </label>
                            </div>
                            {error('privacy')}
                        </div>
                        <div className="contact-form__actions contact-form__wide">
                            <button
                                type="submit"
                                className="contact-form__send"
                                disabled={preparing || form.processing}
                            >
                                {t('contacts.send')}
                            </button>
                        </div>
                    </form>
                </>
            )}
        </div>
    );
}
