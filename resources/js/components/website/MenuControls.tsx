import type { SocialLink } from './WebsiteFooter';

export const menuButton =
    'inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-pill bg-surface-inverse text-surface-inverse-foreground transition-colors hover:bg-accent';

/** eraCms PHP `website/navbar/social.blade.php`: the brand and its name, without the background of the footer. */
export function Socials({ socials, className }: { socials: SocialLink[]; className: string }) {
    return (
        <ul className={`flex flex-wrap font-mono text-xs uppercase ${className}`}>
            {socials.map(({ title, icon, href, opensInNewTab }) => (
                <li key={`${title} ${href}`}>
                    <a
                        href={href}
                        title={title}
                        {...(opensInNewTab && { target: '_blank', rel: 'noreferrer' })}
                        className="inline-flex min-h-11 items-center gap-2 hover:text-accent"
                    >
                        <i className={`fa-brands fa-${icon.split(',').pop()}`} aria-hidden="true" />
                        <span>{title}</span>
                    </a>
                </li>
            ))}
        </ul>
    );
}

export function Glyph({ path }: { path: string }) {
    return (
        <svg
            className="size-4"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
        >
            <path d={path} />
        </svg>
    );
}
