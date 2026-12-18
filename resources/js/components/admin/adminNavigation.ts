import type admin from '../../i18n/en/admin.json';

type SubmenuLink = {
    key: string;
    title: `section.${keyof typeof admin.section}`;
    icon: string;
    listUrl: string;
};

export type AdminNavigationSection = SubmenuLink & {
    submenu: SubmenuLink[];
    group: `group.${keyof typeof admin.group}`;
    home: boolean;
    topBar: boolean;
    /** The section's place in the Tool Menu, as PHP `menu.tool.order`; `null` when it is not there. */
    tool: number | null;
    groupInSidebar: boolean;
    startClosed?: boolean;
    createUrl: string | null;
};

export type AdminNavigationProps = {
    sections: AdminNavigationSection[];
};

/** The Tool Menu's sections in their order, as PHP `AdminToolComponent`. */
export function toolSections(sections: AdminNavigationSection[]): AdminNavigationSection[] {
    return sections
        .filter((section) => section.tool !== null && section.tool !== undefined)
        .toSorted((a, b) => (a.tool ?? 0) - (b.tool ?? 0));
}
