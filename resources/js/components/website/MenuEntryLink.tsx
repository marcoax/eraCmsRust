import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { plainTitle } from './plainTitle';

export interface MenuEntry {
    id: number;
    parentId: number | null;
    label: string;
    title: string;
    /** `null` for a grouping label, which leads nowhere. */
    href: string | null;
}

interface Props {
    entry: MenuEntry;
    className: string;
    isCurrent?: boolean;
    children?: ReactNode;
}

/** An Article may point to a full URL instead of its page: that one is not an Inertia visit. */
export function MenuEntryLink({ entry: { label, title, href }, className, isCurrent = false, children }: Props) {
    if (href === null) {
        return <span className={className}>{children ?? plainTitle(label)}</span>;
    }
    const Anchor = href.startsWith('/') ? Link : 'a';

    return (
        <Anchor
            href={href}
            title={plainTitle(title)}
            className={className}
            aria-current={isCurrent ? 'page' : undefined}
        >
            {children ?? plainTitle(label)}
        </Anchor>
    );
}
