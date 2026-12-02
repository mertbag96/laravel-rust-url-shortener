import { Link } from '@inertiajs/react';
import { routes } from '@/lib/routes';
import type { PaginatedLinks } from '@/types';

const linkClass =
    'rounded-md border border-stone-200 px-3 py-1.5 hover:bg-stone-100 dark:border-stone-700 dark:hover:bg-stone-800';
const disabledClass =
    'rounded-md border border-stone-200 px-3 py-1.5 text-stone-400 dark:border-stone-800 dark:text-stone-600';

export default function Pagination({ links }: { links: PaginatedLinks }) {
    if (links.last_page <= 1) {
        return null;
    }

    const page = links.current_page;

    return (
        <nav className="flex items-center justify-between text-sm">
            {page > 1 ? (
                <Link href={routes.index(page - 1)} className={linkClass}>
                    ← Previous
                </Link>
            ) : (
                <span className={disabledClass}>← Previous</span>
            )}

            <span className="text-stone-500">
                Page {page} of {links.last_page}
            </span>

            {page < links.last_page ? (
                <Link href={routes.index(page + 1)} className={linkClass}>
                    Next →
                </Link>
            ) : (
                <span className={disabledClass}>Next →</span>
            )}
        </nav>
    );
}
