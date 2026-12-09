// Port of eraCmsPhp resources/views/admin/auth/login.blade.php and its BasePassword field.
import { useForm, usePage } from '@inertiajs/react';
import { useState, type CSSProperties, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import AdminLayout from '../../layouts/AdminLayout';

// eraCmsPhp config/eraCms/admin/option.php `login-mosaic`.
const MOSAIC_ICONS = [
    'newspaper',
    'cube',
    'cart-shopping',
    'image',
    'users',
    'bullhorn',
    'tags',
    'envelope',
    'graduation-cap',
    'gift',
    'truck',
    'building',
    'question',
    'file',
    'share-nodes',
    'percent',
    'gears',
    'diagram-project',
    'credit-card',
    'envelope-open-text',
];
const TILE_SECONDS = 1.6;

export default function Login({ year, retryAfter }: { year: number; retryAfter: number | null }) {
    const { t } = useTranslation('admin');
    const { url } = usePage();
    const form = useForm({ email: '', password: '' });
    const errors = Object.values(form.errors);

    function label(error: string) {
        return error === 'login.throttle' && retryAfter !== null
            ? t('login.throttle', { count: retryAfter })
            : t(error as 'login.failed');
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(url, { onError: () => form.reset('password') });
    }

    return (
        <div className="login bg-[radial-gradient(ellipse_at_top,var(--card),var(--background)_65%,color-mix(in_srgb,var(--accent)_12%,var(--background)))]">
            <main className="flex min-h-screen flex-col bg-primary lg:grid lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
                <div className="relative h-[17rem] shrink-0 overflow-hidden px-6 pt-14 text-primary-foreground lg:h-auto lg:px-12 lg:py-11">
                    {/* White logo on the accent; in dark theme the accent is light, so the logo turns dark like `--primary-foreground`. */}
                    <img
                        className="relative z-10 h-[26px] w-auto lg:h-[30px] dark:brightness-0"
                        src="/admin/images/logo-white.svg"
                        alt={t('title')}
                    />
                    {/* Tiles light up one at a time, in a scattered order; `motion-safe:` keeps them still with reduced motion. */}
                    <div
                        className="absolute top-10 -left-8 grid -rotate-8 grid-cols-[repeat(5,76px)] gap-2.5 lg:top-[110px] lg:-right-[60px] lg:left-auto lg:grid-cols-[repeat(5,104px)] lg:gap-3.5"
                        style={{ '--mosaic-duration': `${MOSAIC_ICONS.length * TILE_SECONDS}s` } as CSSProperties}
                        aria-hidden="true"
                    >
                        {MOSAIC_ICONS.map((icon, index) => (
                            <div
                                key={icon}
                                className="grid size-[76px] place-items-center rounded-[18px] bg-primary-foreground/12 text-[20px] motion-safe:animate-mosaic-tile lg:size-[104px] lg:rounded-[22px] lg:text-[26px]"
                                style={{
                                    animationDelay: `${((index * 7) % MOSAIC_ICONS.length) * TILE_SECONDS}s`,
                                }}
                            >
                                <i className={`fa-solid fa-${icon}`} />
                            </div>
                        ))}
                    </div>
                </div>
                <div className="relative -mt-7 flex flex-1 flex-col gap-8 rounded-t-[28px] bg-card px-6 pt-7 lg:mt-0 lg:rounded-none lg:px-12 lg:pt-11">
                    <div className="mb-auto flex w-full max-w-[360px] flex-col gap-6 self-center lg:mt-auto">
                        <h1 className="m-0 text-[26px] font-semibold text-foreground lg:text-[28px]">
                            {t('login.signIn')}
                        </h1>
                        {errors.length > 0 && (
                            <div className="alert alert-danger m-0 flex items-center gap-2" role="alert">
                                <i className="fa-solid fa-times-circle shrink-0" aria-hidden="true" />
                                <div className="wrap-anywhere">
                                    {errors.map((error) => (
                                        <p key={error}>{label(error)}</p>
                                    ))}
                                </div>
                            </div>
                        )}
                        <form className="flex flex-col gap-5" method="post" onSubmit={submit}>
                            <div>
                                <label className="form-label" htmlFor="email">
                                    {t('login.email')}
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    className="form-control h-[44px]"
                                    name="email"
                                    value={form.data.email}
                                    onChange={(event) => form.setData('email', event.target.value)}
                                    autoComplete="email"
                                    aria-invalid={form.errors.email ? true : undefined}
                                    aria-describedby={form.errors.email ? 'email-error' : undefined}
                                />
                                {form.errors.email && (
                                    <p id="email-error" className="mt-1 text-destructive">
                                        {label(form.errors.email)}
                                    </p>
                                )}
                            </div>
                            <div>
                                <PasswordField
                                    label={t('login.password')}
                                    value={form.data.password}
                                    onChange={(password) => form.setData('password', password)}
                                    error={form.errors.password && label(form.errors.password)}
                                />
                            </div>
                            <button type="submit" className="btn btn-login group" disabled={form.processing}>
                                {t('login.signIn')}
                                <span className="group-disabled:hidden">
                                    <i className="fa-solid fa-arrow-right" aria-hidden="true" />
                                </span>
                                <span className="hidden group-disabled:inline">
                                    <i className="fa-solid fa-circle-notch fa-spin" aria-hidden="true" />
                                </span>
                            </button>
                        </form>
                    </div>
                    <footer className="p-[1em] text-center text-[13px] text-muted-foreground">
                        {t('footer', { year })}
                    </footer>
                </div>
            </main>
        </div>
    );
}

function PasswordField(props: { label: string; value: string; onChange: (value: string) => void; error?: string }) {
    const [visible, setVisible] = useState(false);

    return (
        <>
            <div className="form-label-wrapper flex justify-between">
                <label className="form-label" htmlFor="password">
                    {props.label}
                </label>
            </div>
            <div className="input-group">
                <input
                    id="password"
                    name="password"
                    className={`form-control h-[44px]${props.error ? ' error' : ''}`}
                    type={visible ? 'text' : 'password'}
                    value={props.value}
                    onChange={(event) => props.onChange(event.target.value)}
                    autoComplete="current-password"
                    aria-invalid={props.error ? true : false}
                    aria-describedby={props.error ? 'password-error' : undefined}
                />
                <button
                    type="button"
                    className="input-group-text"
                    aria-label={props.label}
                    aria-controls="password"
                    aria-pressed={visible}
                    onClick={() => setVisible(!visible)}
                >
                    <i className={`fa-solid ${visible ? 'fa-eye-slash' : 'fa-eye'}`} aria-hidden="true" />
                </button>
            </div>
            {props.error && (
                <div>
                    <div id="password-error" aria-live="assertive" className="text-destructive">
                        {props.error}
                    </div>
                </div>
            )}
        </>
    );
}

Login.layout = AdminLayout;
