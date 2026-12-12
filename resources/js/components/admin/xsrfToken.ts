const XSRF_COOKIE = 'XSRF-TOKEN';

/** The CSRF token the server leaves in its cookie, sent back in `X-XSRF-TOKEN` as the Inertia client does. */
export function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith(`${XSRF_COOKIE}=`));
    return cookie ? decodeURIComponent(cookie.slice(XSRF_COOKIE.length + 1)) : '';
}
