import type admin from '../../i18n/en/admin.json';

export type AdminNavigationSection = {
    key: string;
    title: `section.${keyof typeof admin.section}`;
    icon: string;
    group: `group.${keyof typeof admin.group}`;
    home: boolean;
    topBar: boolean;
    groupInSidebar: boolean;
    listUrl: string;
    createUrl: string | null;
    dashboardCreateUrl: string | null;
};

export type AdminNavigationProps = {
    sections: AdminNavigationSection[];
};
