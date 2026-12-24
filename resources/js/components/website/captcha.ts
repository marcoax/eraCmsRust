import { useEffect } from 'react';

const CAPTCHA_SCRIPT = 'https://www.google.com/recaptcha/api.js';

type Recaptcha = {
    ready(callback: () => void): void;
    execute(key: string, options: { action: string }): PromiseLike<string>;
};

declare global {
    interface Window {
        grecaptcha?: Recaptcha;
    }
}

/** A token for this submission, or none when Google's script is not there: the server then refuses the request. */
export function captchaToken(key: string, action: string): Promise<string> {
    const recaptcha = window.grecaptcha;
    if (!recaptcha) return Promise.resolve('');
    return new Promise((resolve) => {
        recaptcha.ready(() => {
            recaptcha.execute(key, { action }).then(resolve, () => resolve(''));
        });
    });
}

/** Loads Google's script once, however many forms of the page need it; without a key there is none. */
export function useCaptchaScript(key: string | undefined, locale: string) {
    useEffect(() => {
        if (!key) return;
        const src = `${CAPTCHA_SCRIPT}?${new URLSearchParams({ hl: locale, render: key })}`;
        if (document.querySelector(`script[src="${src}"]`)) return;
        const script = document.createElement('script');
        script.src = src;
        document.head.append(script);
    }, [key, locale]);
}
