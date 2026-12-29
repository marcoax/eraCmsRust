import { useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { captchaToken, useCaptchaScript } from './captcha';
import MessageDialog, { type DialogMessage } from './MessageDialog';

/** The reCAPTCHA action the server expects from this form. */
const CAPTCHA_ACTION = 'newsletter';
/** Keeps this form's errors apart from those of another form on the page, as the server names them. */
const ERROR_BAG = 'newsletter';

interface NewsletterFormProps {
    action: string;
    captchaKey?: string;
    privacyUrl?: string;
}

/** eraCms PHP `TheNewsletter.vue`: the subscription form of the footer. */
export default function NewsletterForm({ action, captchaKey, privacyUrl }: NewsletterFormProps) {
    const page = usePage<{ websiteLocale: string }>();
    const { websiteLocale } = page.props;
    const subscribed = page.flash?.newsletterSubscribed === true;
    const { t } = useTranslation('website');
    const form = useForm({ email: '', privacy: false });
    const errors: Partial<Record<string, string>> = form.errors;
    const element = useRef<HTMLFormElement>(null);
    // The token is asked before the visit starts, so `processing` does not cover it yet.
    const [preparing, setPreparing] = useState(false);
    // The errors or the flash whose message was closed. Each visit brings new ones, so the next outcome opens again.
    const [closed, setClosed] = useState<object>();
    const outcome = errors.form ? form.errors : page.flash;
    let message: DialogMessage | undefined;
    if (errors.form) message = { kind: 'error', text: errors.form };
    else if (subscribed) message = { kind: 'success', text: t('newsletter.subscribed') };

    useCaptchaScript(captchaKey, websiteLocale);

    useEffect(() => {
        element.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [form.errors]);

    async function submit(event: FormEvent) {
        event.preventDefault();
        if (preparing || form.processing) return;
        setPreparing(true);
        const token = captchaKey ? await captchaToken(captchaKey, CAPTCHA_ACTION) : undefined;
        form.transform((data) => ({ ...data, captcha_token: token }));
        form.post(action, { preserveScroll: true, errorBag: ERROR_BAG });
        setPreparing(false);
    }

    const invalid = (name: string) => ({
        'aria-invalid': errors[name] ? true : undefined,
        'aria-describedby': errors[name] ? `newsletter-${name}-error` : undefined,
    });
    const error = (name: string) =>
        errors[name] && (
            <p id={`newsletter-${name}-error`} className="text-accent">
                {errors[name]}
            </p>
        );

    return (
        <form ref={element} className="flex w-full flex-col gap-2 md:w-80" onSubmit={submit}>
            <div className="flex items-center gap-1.5">
                <label htmlFor="newsletter-email" className="sr-only">
                    {t('newsletter.label')}
                </label>
                <input
                    id="newsletter-email"
                    className="min-w-0 flex-1 border border-ink-150 bg-white p-2"
                    name="email"
                    type="email"
                    autoComplete="email"
                    required
                    placeholder={t('newsletter.placeholder')}
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    {...invalid('email')}
                />
                <button
                    type="submit"
                    className="cursor-pointer rounded-xs bg-primary px-4 py-2 font-bold text-white uppercase hover:bg-accent disabled:opacity-60"
                    disabled={preparing || form.processing}
                >
                    {t('form.send')}
                </button>
            </div>
            {error('email')}
            <div className="flex items-start gap-2">
                <input
                    id="newsletter-privacy"
                    className="mt-1"
                    name="privacy"
                    type="checkbox"
                    required
                    checked={form.data.privacy}
                    onChange={(event) => form.setData('privacy', event.target.checked)}
                    {...invalid('privacy')}
                />
                <label htmlFor="newsletter-privacy">
                    {privacyUrl ? <a href={privacyUrl}>{t('form.privacy')}</a> : t('form.privacy')}
                </label>
            </div>
            {error('privacy')}
            {message && closed !== outcome && <MessageDialog message={message} onClose={() => setClosed(outcome)} />}
        </form>
    );
}
