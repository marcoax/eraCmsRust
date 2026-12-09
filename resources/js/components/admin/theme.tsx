// Port of eraCmsPhp resources/js/admin/theme.ts.

/** `localStorage` key holding the admin colour scheme chosen by the Admin User, read by the script in views/admin.html. */
const THEME_STORAGE_KEY = 'admin-theme';

/** Switches the admin between light and dark and remembers the choice. */
export function toggleTheme(): void {
    const isDark = document.documentElement.classList.toggle('dark');
    localStorage.setItem(THEME_STORAGE_KEY, isDark ? 'dark' : 'light');
}

/** The moon in light theme, the sun in dark: the theme lives on `<html>`, so CSS picks the icon. */
export function ThemeIcons({ className = '' }: { className?: string }) {
    return (
        <>
            <span className="dark:hidden">
                <i className={`fa-solid fa-moon ${className}`} />
            </span>
            <span className="hidden dark:inline">
                <i className={`fa-solid fa-sun ${className}`} />
            </span>
        </>
    );
}
